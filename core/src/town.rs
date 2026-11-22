//! Builds one 80 m map cell of the town: a North East coastal town of terraces, council semis,
//! tower blocks, shop parades, works and a seafront.
use crate::meshgen::{pal_uv, v3, Parts, PropModel, V3};
use crate::tex::*;
use crate::plan::{plan, Kind, Use};
use crate::world::*;
use nalgebra::{Matrix4, UnitQuaternion, Vector3};
use std::f32::consts::{PI, TAU};

/// Local frame for a building: x runs along its front, z into its depth; the front faces local -z.
#[derive(Clone, Copy)]
struct F {
    ox: f32,
    oz: f32,
    /// 0..3: one of the four ways round a lattice block; 4: any angle, local +x along (`ex`, `ez`).
    rot: u8,
    ex: f32,
    ez: f32,
}

const WORLD: F = F { ox: 0.0, oz: 0.0, rot: 0, ex: 1.0, ez: 0.0 };

mod far;
mod graph;
mod lanes;
mod places;
mod dress;
mod rail;
mod signs;
mod water;
pub use far::{far_cell, FarCell};
pub use graph::{district_graph, district_name_graph, far_ground_graph, map_json, surface_y_graph};
pub use lanes::inner_lines;
pub use signs::{fingerpost_arms, fingerpost_at, miles, plates_at, town_signs};
pub use water::{beck_trees, outfall_at, stepping_stones};

impl F {
    /// rot 0 faces north (-z), 1 south (+z), 2 west (-x), 3 east (+x).
    fn new(ox: f32, oz: f32, rot: u8) -> Self {
        Self { ox, oz, rot, ex: 1.0, ez: 0.0 }
    }
    /// A frame at any angle: local +x runs along the unit vector (`ex`, `ez`), local +z (into
    /// the depth of the building) a quarter turn clockwise from it on the map.
    fn free(ox: f32, oz: f32, ex: f32, ez: f32) -> Self {
        Self { ox, oz, rot: 4, ex, ez }
    }
    fn is_free(&self) -> bool {
        self.rot == 4
    }
    /// The same origin facing the other way.
    fn turned(&self) -> F {
        if self.is_free() {
            F::free(self.ox, self.oz, -self.ex, -self.ez)
        } else {
            F::new(self.ox, self.oz, [1u8, 0, 3, 2][self.rot as usize])
        }
    }
    /// A frame whose front looks along the unit vector `f` (on the map), origin at `o`.
    fn facing(ox: f32, oz: f32, f: [f32; 2]) -> F {
        F::free(ox, oz, -f[1], f[0])
    }
    fn p(&self, x: f32, z: f32) -> (f32, f32) {
        match self.rot {
            0 => (self.ox + x, self.oz + z),
            1 => (self.ox - x, self.oz - z),
            2 => (self.ox + z, self.oz - x),
            3 => (self.ox - z, self.oz + x),
            _ => (self.ox + x * self.ex - z * self.ez, self.oz + x * self.ez + z * self.ex),
        }
    }
    fn v(&self, x: f32, y: f32, z: f32) -> V3 {
        let (a, b) = self.p(x, z);
        v3(a, y, b)
    }
    /// Heading of something facing out of the front.
    fn heading(&self) -> f32 {
        if self.is_free() {
            return self.ez.atan2(-self.ex);
        }
        [PI, 0.0, -PI / 2.0, PI / 2.0][self.rot as usize]
    }
    /// The matrix that puts a box written in local coordinates (centre `x`, `y`, `z`) in the world.
    fn mat(&self, x: f32, y: f32, z: f32) -> Matrix4<f32> {
        let (wx, wz) = self.p(x, z);
        let (ax, az) = (self.p(1.0, 0.0).0 - self.ox, self.p(1.0, 0.0).1 - self.oz);
        tr(wx, y, wz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), (-az).atan2(ax)).to_homogeneous()
    }
    fn aabb(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> (f32, f32, f32, f32) {
        let (a, b) = self.p(x0, z0);
        let (c, d) = self.p(x1, z1);
        (a.min(c), b.min(d), a.max(c), b.max(d))
    }
}

struct Gen {
    p: Parts,
    c: Cell,
    rng: Rng,
    ci: i32,
    cj: i32,
    /// Absolute height that y = 0 of the geometry being emitted will end up at (see `lifted`).
    lift: f32,
    /// Where this cell's trees stand, so animals are not put inside one.
    trees: Vec<(f32, f32)>,
}

/// Trees and standing horses keep at least this far apart (metres, trunk to horse's middle).
const TREE_CLEAR: f32 = 2.6;

fn tr(x: f32, y: f32, z: f32) -> Matrix4<f32> {
    Matrix4::new_translation(&v3(x, y, z))
}

impl Gen {
    // ----- primitives -----

    /// Terrain height under a local point.
    fn gy(&self, f: &F, x: f32, z: f32) -> f32 {
        let (a, b) = f.p(x, z);
        ground_y(a, b)
    }

    /// Highest ground under a local rectangle: the floor level for a building standing there.
    fn level(&self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32) -> f32 {
        let mut h = f32::MIN;
        for i in 0..=4 {
            for j in 0..=4 {
                h = h.max(self.gy(f, x0 + (x1 - x0) * i as f32 / 4.0, z0 + (z1 - z0) * j as f32 / 4.0));
            }
        }
        h
    }

    /// Runs `f`, then raises everything it emitted so that its y = 0 sits at absolute height `gy`.
    /// Building parts are written relative to their own floor; terrain-following parts (`top`,
    /// `flat`, `gwall`, `boundary`, `railing`) compensate so they still land on the ground.
    fn lifted(&mut self, gy: f32, f: impl FnOnce(&mut Gen)) {
        let (delta, old) = (gy - self.lift, self.lift);
        self.lift = gy;
        let n = (self.p.solid.v.len(), self.p.glow.v.len(), self.p.gloss.v.len(), self.p.lamp.v.len());
        let nt: Vec<(usize, usize)> = self.p.tex.iter().map(|t| (t.0, t.1.v.len())).collect();
        let (nc, no) = (self.c.colliders.len(), self.c.obbs.len());
        let (nl, ntr) = (self.p.lights.len(), [0, 1, 2].map(|k| self.p.trees[k].v.len()));
        f(self);
        self.lift = old;
        if delta == 0.0 {
            return;
        }
        for l in &mut self.p.lights[nl..] {
            l.pos.y += delta;
        }
        for k in 0..3 {
            for v in &mut self.p.trees[k].v[ntr[k]..] {
                v.position.y += delta;
            }
        }
        for v in &mut self.p.solid.v[n.0..] {
            v.position.y += delta;
        }
        for v in &mut self.p.glow.v[n.1..] {
            v.position.y += delta;
        }
        for v in &mut self.p.gloss.v[n.2..] {
            v.position.y += delta;
        }
        for v in &mut self.p.lamp.v[n.3..] {
            v.position.y += delta;
        }
        for (id, g) in self.p.tex.iter_mut() {
            let start = nt.iter().find(|t| t.0 == *id).map_or(0, |t| t.1);
            for v in &mut g.v[start..] {
                v.position.y += delta;
            }
        }
        for c in &mut self.c.colliders[nc..] {
            c.h += delta;
        }
        for c in &mut self.c.obbs[no..] {
            c.h += delta;
        }
    }

    /// Painted marking lying on the ground (world coordinates).
    fn flat(&mut self, hex: u32, x: f32, z: f32, sx: f32, sz: f32, y: f32) {
        let l = self.lift;
        let h = |x: f32, z: f32| ground_y(x, z) + y - l;
        self.p.col(hex).quad([v3(x - sx, h(x - sx, z + sz), z + sz), v3(x + sx, h(x + sx, z + sz), z + sz), v3(x + sx, h(x + sx, z - sz), z - sz), v3(x - sx, h(x - sx, z - sz), z - sz)], [(0.0, 0.0); 4]);
    }

    /// Tiled wall from a to b (local); visible from the side where a is on the left.
    fn wall(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) {
        let (tu, tv) = tile_m(t);
        let (u1, v1) = ((b.0 - a.0).hypot(b.1 - a.1) / tu, (y1 - y0) / tv);
        self.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, y1, b.1), f.v(a.0, y1, a.1)], [(0.0, v1), (u1, v1), (u1, 0.0), (0.0, 0.0)]);
        self.plinth(f, a, b, y0);
    }

    /// Foundation under a ground-level wall, so buildings on a slope do not hang in the air.
    fn plinth(&mut self, f: &F, a: (f32, f32), b: (f32, f32), y0: f32) {
        if y0 > 0.11 {
            return;
        }
        let (tu, tv) = tile_m(T_BRICK);
        let (u1, d) = ((b.0 - a.0).hypot(b.1 - a.1) / tu, 5.0);
        self.p.tex(T_BRICK).quad([f.v(a.0, y0 - d, a.1), f.v(b.0, y0 - d, b.1), f.v(b.0, y0, b.1), f.v(a.0, y0, a.1)], [(0.0, d / tv), (u1, d / tv), (u1, 0.0), (0.0, 0.0)]);
    }

    /// One facade bay from the atlas.
    fn fac(&mut self, f: &F, slot: usize, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32, flip: bool) {
        let (t, u0, v0, u1, v1) = slot_uv(slot);
        let (ua, ub) = if flip { (u1, u0) } else { (u0, u1) };
        self.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, y1, b.1), f.v(a.0, y1, a.1)], [(ua, v1), (ub, v1), (ub, v0), (ua, v0)]);
        dress::front_light(&mut self.p, slot, f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), y1 - y0);
        self.plinth(f, a, b, y0);
    }

    /// Wall whose foot follows the ground from a to b, standing from `h0` to `h1` above it.
    fn gwall(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h0: f32, h1: f32) {
        let (tu, tv) = tile_m(t);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let n = (len / 8.0).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (pa, pb) = ((a.0 + (b.0 - a.0) * s0, a.1 + (b.1 - a.1) * s0), (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1));
            let (ya, yb) = (self.gy(f, pa.0, pa.1) - l, self.gy(f, pb.0, pb.1) - l);
            let (ua, ub, v1) = (len * s0 / tu, len * s1 / tu, (h1 - h0) / tv);
            self.p.tex(t).quad([f.v(pa.0, ya + h0, pa.1), f.v(pb.0, yb + h0, pb.1), f.v(pb.0, yb + h1, pb.1), f.v(pa.0, ya + h1, pa.1)], [(ua, v1), (ub, v1), (ub, 0.0), (ua, 0.0)]);
        }
    }

    /// Four tiled walls round a rectangle.
    fn boxw(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        self.wall(f, t, (x1, z0), (x0, z0), y0, y1);
        self.wall(f, t, (x0, z0), (x0, z1), y0, y1);
        self.wall(f, t, (x0, z1), (x1, z1), y0, y1);
        self.wall(f, t, (x1, z1), (x1, z0), y0, y1);
    }

    /// Ground surface draped over the terrain, `y` above it, with world-space UVs so it tiles
    /// across cells. Split on a fixed 8 m lattice so stacked layers never cut through each other.
    fn top(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        if f.is_free() {
            // at an angle: a grid of its own, a few metres to the square
            let (nx, nz) = ((((x1 - x0).abs() / 6.0).ceil() as usize).max(1), (((z1 - z0).abs() / 6.0).ceil() as usize).max(1));
            let at = |i: usize, j: usize| {
                let (wx, wz) = f.p(x0 + (x1 - x0) * i as f32 / nx as f32, z0 + (z1 - z0) * j as f32 / nz as f32);
                (v3(wx, ground_y(wx, wz) + y - l, wz), (wx / tu, wz / tv))
            };
            let flip = (x1 - x0) * (z1 - z0) < 0.0;
            let g = self.p.tex(t);
            for i in 0..nx {
                for j in 0..nz {
                    let q = [at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j)];
                    let q = if flip { [q[3], q[2], q[1], q[0]] } else { q };
                    g.quad(q.map(|k| k.0), q.map(|k| k.1));
                }
            }
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        const G: f32 = 8.0;
        let cuts = |lo: f32, hi: f32| {
            let mut v = vec![lo];
            let mut k = (lo / G).floor() * G + G;
            while k < hi - 1e-3 {
                if k > lo + 1e-3 {
                    v.push(k);
                }
                k += G;
            }
            v.push(hi);
            v
        };
        let (xs, zs) = (cuts(a, c), cuts(b, d));
        let h = |x: f32, z: f32| ground_y(x, z) + y - l;
        let g = self.p.tex(t);
        for i in 0..xs.len() - 1 {
            for j in 0..zs.len() - 1 {
                let (xa, xb, za, zb) = (xs[i], xs[i + 1], zs[j], zs[j + 1]);
                g.quad([v3(xa, h(xa, zb), zb), v3(xb, h(xb, zb), zb), v3(xb, h(xb, za), za), v3(xa, h(xa, za), za)], [(xa / tu, zb / tv), (xb / tu, zb / tv), (xb / tu, za / tv), (xa / tu, za / tv)]);
            }
        }
    }

    /// Level textured surface at a building's own height (flat roofs).
    fn slab(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32) {
        let (tu, tv) = tile_m(t);
        if f.is_free() {
            let (xa, xb, za, zb) = (x0.min(x1), x0.max(x1), z0.min(z1), z0.max(z1));
            let q = [(xa, zb), (xb, zb), (xb, za), (xa, za)].map(|k| f.p(k.0, k.1));
            self.p.tex(t).quad(q.map(|k| v3(k.0, y, k.1)), q.map(|k| (k.0 / tu, k.1 / tv)));
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.tex(t).quad([v3(a, y, d), v3(c, y, d), v3(c, y, b), v3(a, y, b)], [(a / tu, d / tv), (c / tu, d / tv), (c / tu, b / tv), (a / tu, b / tv)]);
    }

    /// Collider whose top is `h` above the ground at its middle.
    fn gcoll(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32, los: bool) {
        let top = self.gy(f, (x0 + x1) / 2.0, (z0 + z1) / 2.0) + h - self.lift;
        self.coll(f, x0, z0, x1, z1, top, los);
    }

    fn cbox(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        if f.is_free() {
            let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
            self.p.col(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.col(hex).cuboid(v3((a + c) / 2.0, (y0 + y1) / 2.0, (b + d) / 2.0), v3(c - a, y1 - y0, d - b));
    }

    fn gbox(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        if f.is_free() {
            let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
            self.p.glow(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.glow(hex).cuboid(v3((a + c) / 2.0, (y0 + y1) / 2.0, (b + d) / 2.0), v3(c - a, y1 - y0, d - b));
    }

    fn coll(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32, los: bool) {
        if f.is_free() {
            let (cx, cz) = f.p((x0 + x1) / 2.0, (z0 + z1) / 2.0);
            self.c.obbs.push(Obb { cx, cz, ax: f.ex, az: f.ez, hx: (x1 - x0).abs() / 2.0, hz: (z1 - z0).abs() / 2.0, h, los });
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.c.colliders.push(Collider { min_x: a, max_x: c, min_z: b, max_z: d, h, los });
    }

    /// Pitched roof with the ridge along local x; `gt` textures the two gable triangles.
    fn gable_roof(&mut self, f: &F, t: usize, gt: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, rise: f32, over: f32) {
        let (zc, half) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
        let sl = rise / half;
        let (ye, yr) = (y - over * sl, y + rise);
        let (xa, xb) = (x0 - over * 0.6, x1 + over * 0.6);
        let (tu, tv) = tile_m(t);
        let (u0, u1, vl) = (xa / tu, xb / tu, (half + over).hypot(rise + over * sl) / tv);
        let g = self.p.tex(t);
        g.quad([f.v(xa, yr, zc), f.v(xb, yr, zc), f.v(xb, ye, z0 - over), f.v(xa, ye, z0 - over)], [(u0, 0.0), (u1, 0.0), (u1, vl), (u0, vl)]);
        g.quad([f.v(xa, ye, z1 + over), f.v(xb, ye, z1 + over), f.v(xb, yr, zc), f.v(xa, yr, zc)], [(u0, vl), (u1, vl), (u1, 0.0), (u0, 0.0)]);
        let (gu, gv) = tile_m(gt);
        let (d, rv) = ((z1 - z0) / gu, rise / gv);
        let g = self.p.tex(gt);
        g.quad([f.v(x0, y, z0), f.v(x0, y, z1), f.v(x0, yr, zc), f.v(x0, yr, zc)], [(0.0, rv), (d, rv), (d / 2.0, 0.0), (d / 2.0, 0.0)]);
        g.quad([f.v(x1, y, z1), f.v(x1, y, z0), f.v(x1, yr, zc), f.v(x1, yr, zc)], [(0.0, rv), (d, rv), (d / 2.0, 0.0), (d / 2.0, 0.0)]);
        self.cbox(f, 0x34363a, xa, zc - 0.12, xb, zc + 0.12, yr - 0.03, yr + 0.09);
    }

    fn hip_roof(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, rise: f32, over: f32) {
        let (x0, z0, x1, z1, y) = (x0 - over, z0 - over, x1 + over, z1 + over, y - over * 0.4);
        let (zc, d) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
        let yr = y + rise;
        let (tu, tv) = tile_m(t);
        let vl = d.hypot(rise) / tv;
        let g = self.p.tex(t);
        g.quad([f.v(x0 + d, yr, zc), f.v(x1 - d, yr, zc), f.v(x1, y, z0), f.v(x0, y, z0)], [((x0 + d) / tu, 0.0), ((x1 - d) / tu, 0.0), (x1 / tu, vl), (x0 / tu, vl)]);
        g.quad([f.v(x0, y, z1), f.v(x1, y, z1), f.v(x1 - d, yr, zc), f.v(x0 + d, yr, zc)], [(x0 / tu, vl), (x1 / tu, vl), ((x1 - d) / tu, 0.0), ((x0 + d) / tu, 0.0)]);
        let r0 = f.v(x0 + d, yr, zc);
        let r1 = f.v(x1 - d, yr, zc);
        g.quad([f.v(x0, y, z1), r0, r0, f.v(x0, y, z0)], [(z1 / tu, vl), (zc / tu, 0.0), (zc / tu, 0.0), (z0 / tu, vl)]);
        g.quad([r1, f.v(x1, y, z1), f.v(x1, y, z0), r1], [(zc / tu, 0.0), (z1 / tu, vl), (z0 / tu, vl), (zc / tu, 0.0)]);
        self.cbox(f, 0x6a3a2a, x0 + d, zc - 0.1, x1 - d, zc + 0.1, yr - 0.03, yr + 0.08);
    }

    /// Single-pitch roof falling from `yh` at z0 to `yl` at z1.
    fn lean_roof(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, yh: f32, yl: f32) {
        let (tu, tv) = tile_m(t);
        let vl = (z1 - z0).hypot(yh - yl) / tv;
        self.p.tex(t).quad([f.v(x0, yl, z1), f.v(x1, yl, z1), f.v(x1, yh, z0), f.v(x0, yh, z0)], [(x0 / tu, vl), (x1 / tu, vl), (x1 / tu, 0.0), (x0 / tu, 0.0)]);
    }

    fn chimney(&mut self, f: &F, x: f32, z: f32, y0: f32, y1: f32, t: usize) {
        self.boxw(f, t, x - 0.5, z - 0.32, x + 0.5, z + 0.32, y0, y1);
        self.cbox(f, 0x5d5a54, x - 0.56, z - 0.38, x + 0.56, z + 0.38, y1, y1 + 0.1);
        for s in [-0.24f32, 0.24] {
            let (wx, wz) = f.p(x + s, z);
            self.p.col(0xb5653a).prism(&tr(wx, y1 + 0.1, wz), 0.13, 0.1, 0.42, 6, false);
        }
    }

    fn dish(&mut self, f: &F, x: f32, y: f32, z: f32) {
        let (wx, wz) = f.p(x, z - 0.28);
        let q = UnitQuaternion::from_euler_angles(1.0, f.heading() + 0.6, 0.0);
        self.p.col(0x8f9499).prism(&(tr(wx, y, wz) * q.to_homogeneous()), 0.05, 0.36, 0.14, 8, true);
        self.cbox(f, 0x55585c, x - 0.03, z - 0.25, x + 0.03, z, y - 0.03, y + 0.03);
    }

    fn prop(&mut self, kind: PropKind, x: f32, z: f32, yaw: f32, color: u32) {
        self.c.props.push(PropSpawn { kind, x, z, yaw, color });
    }

    // ----- vegetation and street furniture -----

    /// A tree of roughly height `h`: one of the Blender-built models (see assets/trees.py).
    fn tree(&mut self, x: f32, z: f32, h: f32) {
        let kind = if h < 5.0 { 2 } else if self.rng.chance(0.55) { 0 } else { 1 };
        self.tree_kind(x, z, h, kind);
    }

    /// kind: 0 oak, 1 ash, 2 thorn, 3 pine.
    fn tree_kind(&mut self, x: f32, z: f32, h: f32, kind: usize) {
        let models = crate::meshgen::tree_models();
        let i = (kind * 2 + self.rng.idx(2)).min(models.len() - 1);
        let m = &models[i];
        let s = h / m.height;
        let gy = ground_y(x, z) - self.lift;
        let yaw = self.rng.range(0.0, TAU);
        let mat = tr(x, gy - 0.1, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous() * Matrix4::new_nonuniform_scaling(&v3(s * self.rng.range(0.9, 1.1), s, s * self.rng.range(0.9, 1.1)));
        // never grow a tree through a horse that is already standing here
        if self.c.horses.iter().any(|s| (s.x - x).hypot(s.z - z) < TREE_CLEAR) {
            return;
        }
        self.trees.push((x, z));
        dress::tree_lods(&mut self.p, i, &mat);
        self.c.colliders.push(Collider { min_x: x - 0.3, max_x: x + 0.3, min_z: z - 0.3, max_z: z + 0.3, h: gy + h, los: false });
    }

    /// Sodium street light on a steel column.
    fn lamp(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.lamp0(x, z));
    }
    fn lamp0(&mut self, x: f32, z: f32) {
        self.p.col(0x5a5f63).prism(&tr(x, 0.0, z), 0.12, 0.07, 8.0, 6, false);
        self.p.col(0x4a4f53).cuboid(v3(x, 8.02, z), v3(0.9, 0.12, 0.3));
        self.p.lamp(0xffb45a).cuboid(v3(x, 7.93, z), v3(0.7, 0.08, 0.24));
        self.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(x, 7.8, z), dir: v3(0.0, -1.0, 0.0), color: 0xffa040, power: 1.0 });
        self.c.colliders.push(Collider { min_x: x - 0.18, max_x: x + 0.18, min_z: z - 0.18, max_z: z + 0.18, h: 8.0, los: false });
    }

    fn belisha(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.belisha0(x, z));
    }
    fn belisha0(&mut self, x: f32, z: f32) {
        for k in 0..6 {
            let c = if k % 2 == 0 { 0x15161a } else { 0xf0f0ec };
            self.p.col(c).prism(&tr(x, 0.1 + k as f32 * 0.42, z), 0.06, 0.06, 0.42, 6, false);
        }
        self.p.glow.ball(v3(x, 2.82, z), v3(0.2, 0.2, 0.2), 8, 5, pal_uv(0xffa21e));
        self.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: 3.0, los: false });
    }

    fn phone_box(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.phone_box0(x, z));
    }
    fn phone_box0(&mut self, x: f32, z: f32) {
        self.model0(PropModel::PhoneBox, x, z, 0.0);
        self.c.colliders.push(Collider { min_x: x - 0.5, max_x: x + 0.5, min_z: z - 0.5, max_z: z + 0.5, h: 2.5, los: false });
    }

    /// One of the Blender-built props (assets/props.py) as fixed scenery, in the lifted frame
    /// (see `lifted`): its origin on the ground at (x, z), its front turned by `yaw` from +z.
    fn model0(&mut self, m: PropModel, x: f32, z: f32, yaw: f32) {
        let mat = tr(x, 0.0, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        for part in crate::meshgen::prop_models(m) {
            self.p.tex(crate::meshgen::prop_tex(m)).append(&part.geo, &(mat * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
        }
    }

    fn bus_shelter(&mut self, f: &F, x: f32, z: f32) {
        let base = self.gy(f, x, z);
        self.lifted(base, |g| g.bus_shelter0(f, x, z));
    }
    fn bus_shelter0(&mut self, f: &F, x: f32, z: f32) {
        self.cbox(f, 0x3a4046, x - 2.0, z - 0.05, x + 2.0, z + 0.05, 0.1, 0.25);
        for s in [-1.95f32, 0.0, 1.95] {
            self.cbox(f, 0x3a4046, x + s - 0.04, z - 0.04, x + s + 0.04, z + 0.04, 0.1, 2.5);
        }
        self.cbox(f, 0x3a4046, x - 2.1, z - 1.3, x + 2.1, z + 0.1, 2.5, 2.58);
        let (a, b, c, d) = f.aabb(x - 1.9, z - 0.02, x - 0.05, z + 0.02);
        self.p.gloss(0x2c3a44).cuboid(v3((a + c) / 2.0, 1.45, (b + d) / 2.0), v3((c - a).max(0.04), 1.9, (d - b).max(0.04)));
        self.fac(f, F_BILLBOARD, (x + 1.9, z - 0.06), (x + 0.05, z - 0.06), 0.5, 2.4, false);
        self.fac(f, F_BILLBOARD, (x + 0.05, z + 0.06), (x + 1.9, z + 0.06), 0.5, 2.4, false);
        self.coll(f, x - 2.0, z - 0.1, x + 2.0, z + 0.1, 2.6, false);
    }

    /// Boundary that follows the ground: 0 low brick wall, 1 hedge, 2 low fence, 3 tall fence,
    /// 4 field hedge, 5 dry-stone wall.
    fn boundary(&mut self, f: &F, kind: usize, x0: f32, z0: f32, x1: f32, z1: f32, solid: bool) {
        let (t, h, w, cap) = match kind {
            0 => (T_BRICK, 0.95, 0.11, 0x6f6a61),
            1 => (T_HEDGE, 1.35, 0.3, 0x2c4420),
            2 => (T_FENCE, 1.1, 0.04, 0x6b5236),
            3 => (T_FENCE, 1.9, 0.04, 0x6b5236),
            4 => (T_HEDGE, 1.9, 0.6, 0x2a4020),
            _ => (T_STONE, 1.25, 0.28, 0x6e6a60),
        };
        let along_x = (x1 - x0).abs() > (z1 - z0).abs();
        // the two faces, wound to look outwards
        let (a, b, c, d) = if along_x { ((x1, z0 - w), (x0, z0 - w), (x0, z0 + w), (x1, z0 + w)) } else { ((x0 - w, z0), (x0 - w, z1), (x0 + w, z1), (x0 + w, z0)) };
        self.gwall(f, t, a, b, 0.0, h);
        self.gwall(f, t, c, d, 0.0, h);
        // capping strip
        let len = if along_x { (x1 - x0).abs() } else { (z1 - z0).abs() };
        let n = (len / 8.0).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let q = if along_x {
                let (xa, xb) = (x0.min(x1) + len * s0, x0.min(x1) + len * s1);
                [(xa, z0 + w), (xb, z0 + w), (xb, z0 - w), (xa, z0 - w)]
            } else {
                let (za, zb) = (z0.min(z1) + len * s0, z0.min(z1) + len * s1);
                [(x0 - w, zb), (x0 + w, zb), (x0 + w, za), (x0 - w, za)]
            };
            let p = q.map(|p| f.v(p.0, self.gy(f, p.0, p.1) + h - l, p.1));
            self.p.col(cap).quad(p, [(0.0, 0.0); 4]);
        }
        if t == T_HEDGE {
            if along_x { self.hedge_fringe(f, x0, z0, x1, z0, w, h) } else { self.hedge_fringe(f, x0, z0, x0, z1, w, h) }
        }
        if solid {
            let (ax, az, bx, bz) = if along_x { (x0.min(x1), z0 - w, x0.max(x1), z0 + w) } else { (x0 - w, z0.min(z1), x0 + w, z0.max(z1)) };
            self.gcoll(f, ax, az, bx, bz, h, h > 1.5);
        }
    }

    /// Washing on a line between two points, `y` above the ground at each end.
    fn washing(&mut self, f: &F, a: (f32, f32), b: (f32, f32), y: f32) {
        let cols = [0xf2f2ee, 0xd8322e, 0x2f5fa8, 0xf2d23c, 0x1a1a1c, 0xe88ab0, 0xf2f2ee, 0x3aa06a];
        let l = self.lift;
        let (pa, pb) = (f.v(a.0, self.gy(f, a.0, a.1) + y - l, a.1), f.v(b.0, self.gy(f, b.0, b.1) + y - l, b.1));
        let d = pb - pa;
        let n = (d.norm() / 0.9) as usize;
        let side = v3(0.0, 0.01, 0.0);
        self.p.col(0xdddddd).quad2([pa - side, pb - side, pb + side, pa + side], [(0.0, 0.0); 4]);
        for e in [pa, pb] {
            self.p.col(0x8a8f94).prism(&tr(e.x, e.y - y, e.z), 0.035, 0.035, y, 5, false);
        }
        for k in 1..n {
            if self.rng.chance(0.3) {
                continue;
            }
            let c = pa + d * (k as f32 / n as f32);
            let w = d.normalize() * self.rng.range(0.22, 0.38);
            let hgt = self.rng.range(0.5, 0.95);
            let sway = v3(-d.z, 0.0, d.x).normalize() * self.rng.range(-0.12, 0.12);
            let col = cols[self.rng.idx(8)];
            self.p.col(col).quad2([c - w - v3(0.0, hgt, 0.0) + sway, c + w - v3(0.0, hgt, 0.0) + sway, c + w, c - w], [(0.0, 0.0); 4]);
        }
    }

    // ----- houses -----

    /// Victorian terrace: `n` houses with yards behind. Each house takes its own floor level, so
    /// the row steps down a slope the way hillside terraces do.
    fn terrace_row(&mut self, f: &F, n: usize, yard: f32) {
        const W: f32 = 4.8;
        const D: f32 = 8.0;
        const H: f32 = 5.6;
        for k in 0..n {
            let (x0, x1) = (k as f32 * W, (k + 1) as f32 * W);
            let slot = [F_TERR_A, F_TERR_B, F_TERR_C, F_TERR_A, F_TERR_B][self.rng.idx(5)];
            let flip = k % 2 == 1;
            let base = self.level(f, x0, 0.0, x1, D);
            self.lifted(base, |g| {
                g.fac(f, slot, (x1, 0.0), (x0, 0.0), 0.0, H, flip);
                g.fac(f, F_TERR_BACK, (x0, D), (x1, D), 0.0, H, flip);
                if g.rng.chance(0.3) {
                    g.dish(f, x0 + 2.2, H - 0.7, 0.0);
                }
                // party walls show where the row steps; gables close the ends
                g.wall(f, T_BRICK, (x0, 0.0), (x0, D), 0.0, H);
                g.wall(f, T_BRICK, (x1, D), (x1, 0.0), 0.0, H);
                g.gable_roof(f, T_SLATE, T_BRICK, x0, 0.0, x1, D, H, 2.4, 0.2);
                if k % 2 == 0 {
                    g.chimney(f, x0 + 0.6, D * 0.5 - 0.9, H + 1.5, H + 3.5, T_BRICK);
                }
                g.coll(f, x0, 0.0, x1, D, H + 2.4, true);
                if yard > 0.0 {
                    g.boxw(f, T_BRICK, x0 + 2.6, D, x1 - 0.2, D + 3.2, 0.1, 2.9);
                    g.lean_roof(f, T_SLATE, x0 + 2.5, D, x1 - 0.1, D + 3.4, 3.8, 2.85);
                }
            });
            if yard > 0.0 {
                // the yard follows the ground behind the house
                let yb = self.level(f, x0, D, x1, D + yard);
                self.lifted(yb, |g| {
                    g.boxw(f, T_BRICK, x0 - 0.1, D, x0 + 0.1, D + yard, 0.0, 1.8);
                    g.boxw(f, T_BRICK, x0, D + yard - 0.11, x1, D + yard + 0.11, 0.0, 1.9);
                    g.cbox(f, 0x6a655c, x0 - 0.03, D + yard - 0.15, x1 + 0.03, D + yard + 0.15, 1.9, 1.96);
                    g.slab(f, T_CONCRETE, x0, D, x1, D + yard, 0.02);
                    let gate = [0x2f4f3a, 0x6a2a22, 0x2b3f5c, 0x4a4a48][g.rng.idx(4)];
                    let gx = if flip { x0 + 1.1 } else { x1 - 1.1 };
                    g.cbox(f, gate, gx - 0.42, D + yard - 0.14, gx + 0.42, D + yard + 0.14, 0.0, 1.78);
                    let bin = [0x2f5a3a, 0x33363a, 0x5a4630][g.rng.idx(3)];
                    g.cbox(f, bin, gx - 1.5, D + yard - 0.85, gx - 0.95, D + yard - 0.25, 0.0, 1.1);
                    if k + 1 == n {
                        g.boxw(f, T_BRICK, x1 - 0.1, D, x1 + 0.1, D + yard, 0.0, 1.8);
                    }
                    g.coll(f, x0, D, x1, D + yard + 0.11, 1.9, true);
                });
                if self.rng.chance(0.45) {
                    let lx = if flip { x1 - 1.3 } else { x0 + 1.3 };
                    self.washing(f, (lx, D + 3.6), (lx, D + yard - 0.4), 1.95);
                }
            }
        }
    }

    /// A pair of council semis with front gardens, drive and fenced back gardens.
    fn semi_pair(&mut self, f: &F, x: f32, back: f32) {
        self.council_block(f, x, back, 2);
    }
    /// A block of `n` council houses under one hipped roof: a pair of semis (2) or a short
    /// terrace (4), 6 m a house, 7.5 m deep, the front at local z = 0, with their front
    /// gardens, paths and gates, and back gardens `back` deep with fences, sheds and washing.
    fn council_block(&mut self, f: &F, x: f32, back: f32, n: usize) {
        let w = 6.0 * n as f32;
        let base = self.level(f, x, 0.0, x + w, 7.5);
        self.lifted(base, |g| g.council_block0(f, x, back, n));
    }
    fn council_block0(&mut self, f: &F, x: f32, back: f32, n: usize) {
        const D: f32 = 7.5;
        const H: f32 = 5.4;
        let w = 6.0 * n as f32;
        let style = self.rng.idx(2);
        let slot = if style == 0 { F_SEMI_A } else { F_SEMI_B };
        for k in 0..n {
            let (x0, x1) = (x + k as f32 * 6.0, x + (k + 1) as f32 * 6.0);
            // doors in pairs, back to back where two houses meet
            let flip = k % 2 == 0;
            self.fac(f, slot, (x1, 0.0), (x0, 0.0), 0.0, H, !flip);
            self.fac(f, F_SEMI_BACK, (x0, D), (x1, D), 0.0, H, flip);
            // door canopy and step
            let dx = if flip { x1 - 1.12 } else { x0 + 1.12 };
            self.cbox(f, 0xb9b5aa, dx - 0.75, -0.8, dx + 0.75, 0.0, 2.2, 2.32);
            self.cbox(f, 0x8f8b82, dx - 0.6, -0.5, dx + 0.6, 0.0, 0.1, 0.25);
            // front garden
            self.top(f, T_CONCRETE, dx - 0.5, -5.2, dx + 0.5, -0.5, 0.125);
            let b = self.rng.idx(3);
            let (ga, gb) = if flip { (x0, dx - 0.6) } else { (dx + 0.6, x1) };
            self.boundary(f, b, ga, -5.3, gb, -5.3, true);
            let (ha, hb) = if flip { (dx + 0.6, x1) } else { (x0, dx - 0.6) };
            if hb - ha > 0.3 {
                self.boundary(f, b, ha, -5.3, hb, -5.3, true);
            }
            if self.rng.chance(0.35) {
                self.dish(f, if flip { x0 + 0.5 } else { x1 - 0.5 }, H - 0.8, 0.0);
            }
            // back garden bits: a shed at the bottom, the washing out
            let gx = (x0 + x1) / 2.0;
            if self.rng.chance(0.55) && back > 4.5 {
                let (sx, sz) = (if flip { x1 - 2.4 } else { x0 + 0.4 }, D + back - 2.4);
                let sb = self.level(f, sx, sz, sx + 2.0, sz + 1.8);
                self.lifted(sb, |g| {
                    g.boxw(f, T_FENCE, sx, sz, sx + 2.0, sz + 1.8, 0.0, 2.0);
                    g.slab(f, T_FELT, sx - 0.1, sz - 0.1, sx + 2.1, sz + 1.9, 2.0);
                });
            }
            if self.rng.chance(0.6) && back > 8.0 {
                self.washing(f, (gx - 1.8, D + 4.0), (gx + 1.8, D + 6.5), 1.9);
            }
            self.top(f, T_PAVE, x0 + 0.6, D, x1 - 0.6, D + 2.4, 0.125);
            if k > 0 {
                // the fence between the front gardens, and between the back gardens
                self.boundary(f, 2, x0, -5.3, x0, 0.0, true);
                self.boundary(f, 3, x0, D + 2.4, x0, D + back, false);
            }
        }
        let side = if style == 0 { T_BRICK } else { T_PEBBLE };
        self.wall(f, side, (x, 0.0), (x, D), 0.0, 2.65);
        self.wall(f, T_PEBBLE, (x, 0.0), (x, D), 2.65, H);
        self.wall(f, side, (x + w, D), (x + w, 0.0), 0.0, 2.65);
        self.wall(f, T_PEBBLE, (x + w, D), (x + w, 0.0), 2.65, H);
        self.hip_roof(f, T_PANTILE, x, 0.0, x + w, D, H, 2.5, 0.35);
        for k in (2..=n).step_by(2) {
            self.chimney(f, x + 6.0 * (k as f32 - 1.0), D * 0.5, H + 1.9, H + 3.5, T_BRICK);
        }
        // the outer garden fences, down to the bottom of the gardens
        self.boundary(f, 3, x, D, x, D + back, false);
        self.boundary(f, 3, x + w, D, x + w, D + back, false);
        self.coll(f, x, 0.0, x + w, D, H + 2.5, true);
    }

    /// A row of lock-up garages behind a concrete apron, the doors facing the road: the
    /// council's garage court. `n` garages of 3 m.
    fn garages(&mut self, f: &F, n: usize) {
        let w = 3.0 * n as f32;
        let base = self.level(f, 0.0, 0.0, w, 14.0);
        self.lifted(base, |g| {
            g.top(f, T_CONCRETE, -0.5, 0.0, w + 0.5, 8.0, 0.1);
            g.boxw(f, T_BRICK, 0.0, 8.0, w, 14.0, 0.0, 2.4);
            g.slab(f, T_FELT, -0.15, 7.85, w + 0.15, 14.15, 2.4);
            let doors = [0x5a6a74, 0x7a4a3a, 0x4a5a3a, 0x8a8a80, 0x3a4a6a];
            for k in 0..n {
                let x0 = k as f32 * 3.0;
                let hex = doors[g.rng.idx(doors.len())];
                g.cbox(f, hex, x0 + 0.35, 7.92, x0 + 2.65, 8.0, 0.0, 2.1);
            }
            g.coll(f, 0.0, 8.0, w, 14.0, 2.6, true);
        });
    }

    /// Point block of council flats.
    fn tower(&mut self, f: &F, floors: usize) {
        let base = self.level(f, 0.0, 0.0, 24.0, 18.0);
        self.lifted(base, |g| g.tower0(f, floors));
    }
    fn tower0(&mut self, f: &F, floors: usize) {
        let (bx, bz) = (4usize, 3usize);
        let (w, d) = (bx as f32 * 6.0, bz as f32 * 6.0);
        let base = 3.2;
        let cols: Vec<usize> = (0..2 * (bx + bz)).map(|_| if self.rng.chance(0.4) { F_TOWER_B } else { F_TOWER_A }).collect();
        for fl in 0..=floors {
            let (y0, y1) = if fl == 0 { (0.0, base) } else { (base + (fl - 1) as f32 * 2.8, base + fl as f32 * 2.8) };
            for b in 0..bx {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let (s0, s1) = if fl == 0 { (F_TOWER_BASE, F_TOWER_BASE) } else { (cols[b], cols[bx + b]) };
                self.fac(f, s0, (x1, 0.0), (x0, 0.0), y0, y1, fl == 0 && b % 2 == 1);
                self.fac(f, s1, (x0, d), (x1, d), y0, y1, false);
            }
            for b in 0..bz {
                let (z0, z1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let (s0, s1) = if fl == 0 { (F_TOWER_BASE, F_TOWER_BASE) } else { (cols[2 * bx + b], cols[2 * bx + bz + b]) };
                self.fac(f, s0, (0.0, z0), (0.0, z1), y0, y1, false);
                self.fac(f, s1, (w, z1), (w, z0), y0, y1, false);
            }
        }
        let h = base + floors as f32 * 2.8;
        self.slab(f, T_FELT, 0.0, 0.0, w, d, h);
        for (x0, z0, x1, z1) in [(-0.1, -0.1, w + 0.1, 0.2), (-0.1, d - 0.2, w + 0.1, d + 0.1), (-0.1, 0.2, 0.2, d - 0.2), (w - 0.2, 0.2, w + 0.1, d - 0.2)] {
            self.cbox(f, 0x8d8b84, x0, z0, x1, z1, h - 0.1, h + 0.9);
        }
        self.boxw(f, T_CONCRETE, w / 2.0 - 4.0, d / 2.0 - 3.0, w / 2.0 + 4.0, d / 2.0 + 3.0, h, h + 3.2);
        self.slab(f, T_FELT, w / 2.0 - 4.0, d / 2.0 - 3.0, w / 2.0 + 4.0, d / 2.0 + 3.0, h + 3.2);
        let (ax, az) = f.p(w / 2.0 + 2.0, d / 2.0);
        self.p.col(0x6a6e73).prism(&tr(ax, h + 3.2, az), 0.12, 0.04, 8.0, 5, false);
        self.p.glow(0xff3030).cuboid(v3(ax, h + 11.3, az), v3(0.3, 0.3, 0.3));
        // entrance canopy
        self.cbox(f, 0x8d8b84, w / 2.0 - 3.0, -2.2, w / 2.0 + 3.0, 0.0, 2.9, 3.1);
        self.coll(f, 0.0, 0.0, w, d, h + 3.2, true);
    }

    /// Deck-access maisonette slab.
    fn deck_flats(&mut self, f: &F, bays: usize, floors: usize) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 6.0 + 4.0, 9.0);
        self.lifted(base, |g| g.deck_flats0(f, bays, floors));
    }
    fn deck_flats0(&mut self, f: &F, bays: usize, floors: usize) {
        let (w, d) = (bays as f32 * 6.0, 9.0);
        for fl in 0..floors {
            let (y0, y1) = (fl as f32 * 2.8, (fl + 1) as f32 * 2.8);
            for b in 0..bays {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                self.fac(f, F_FLATS, (x1, 0.0), (x0, 0.0), y0, y1, b % 2 == 1);
                self.fac(f, F_SHOP_UP_B, (x0, d), (x1, d), y0, y1, b % 2 == 1);
            }
        }
        let h = floors as f32 * 2.8;
        self.wall(f, T_BRICK_BUFF, (0.0, 0.0), (0.0, d), 0.0, h);
        self.wall(f, T_BRICK_BUFF, (w, d), (w, 0.0), 0.0, h);
        self.slab(f, T_FELT, 0.0, 0.0, w, d, h);
        self.cbox(f, 0x8d8b84, -0.15, -0.15, w + 0.15, d + 0.15, h, h + 0.3);
        // stair tower
        self.boxw(f, T_CONCRETE, w, 1.5, w + 4.0, 7.5, 0.0, h + 2.0);
        self.slab(f, T_FELT, w, 1.5, w + 4.0, 7.5, h + 2.0);
        self.coll(f, 0.0, 0.0, w + 4.0, d, h + 2.0, true);
    }

    fn garage_row(&mut self, f: &F, units: usize, graffiti_back: bool) {
        let base = self.level(f, 0.0, 0.0, units as f32 * 10.4, 5.5);
        self.lifted(base, |g| g.garage_row0(f, units, graffiti_back));
    }
    fn garage_row0(&mut self, f: &F, units: usize, graffiti_back: bool) {
        let w = units as f32 * 10.4;
        for u in 0..units {
            let (x0, x1) = (u as f32 * 10.4, (u + 1) as f32 * 10.4);
            self.fac(f, F_GARAGES, (x1, 0.0), (x0, 0.0), 0.0, 2.6, u % 2 == 1);
        }
        if graffiti_back {
            let n = (w / 6.0).round().max(1.0) as usize;
            for k in 0..n {
                let (x0, x1) = (k as f32 * w / n as f32, (k + 1) as f32 * w / n as f32);
                self.fac(f, if k % 2 == 0 { F_GRAFF_A } else { F_GRAFF_B }, (x0, 5.5), (x1, 5.5), 0.0, 2.6, false);
            }
        } else {
            self.wall(f, T_BRICK_BUFF, (0.0, 5.5), (w, 5.5), 0.0, 2.6);
        }
        self.wall(f, T_BRICK_BUFF, (0.0, 0.0), (0.0, 5.5), 0.0, 2.6);
        self.wall(f, T_BRICK_BUFF, (w, 5.5), (w, 0.0), 0.0, 2.6);
        self.slab(f, T_FELT, -0.1, -0.2, w + 0.1, 5.6, 2.6);
        self.cbox(f, 0x55524c, -0.1, -0.2, w + 0.1, 5.6, 2.5, 2.6);
        self.coll(f, 0.0, 0.0, w, 5.5, 2.7, true);
    }

    /// Parade of shops with flats over.
    /// `first`: the shop in the first bay, when it matters which (the rest follow at random).
    fn parade(&mut self, f: &F, bays: usize, uppers: usize, first: Option<usize>) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 6.0, 10.0);
        self.lifted(base, |g| g.parade0(f, bays, uppers, first));
    }
    fn parade0(&mut self, f: &F, bays: usize, uppers: usize, first: Option<usize>) {
        const SHOPS: [usize; 9] = [F_SHOP_CHIPPY, F_SHOP_OFFY, F_SHOP_BOOKIES, F_SHOP_NEWS, F_SHOP_SHUT, F_KEBAB, F_TAXI, F_SHOP_BOOKIES, F_SHOP_SHUT];
        let (w, d) = (bays as f32 * 6.0, 10.0);
        let h = 3.6 + uppers as f32 * 3.0;
        let start = self.rng.idx(9);
        for b in 0..bays {
            let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
            let s = match first {
                Some(s) if b == 0 => s,
                _ => SHOPS[(start + b) % 9],
            };
            self.fac(f, s, (x1, 0.0), (x0, 0.0), 0.0, 3.6, false);
            for u in 0..uppers {
                let (y0, y1) = (3.6 + u as f32 * 3.0, 3.6 + (u + 1) as f32 * 3.0);
                let up = if (b + u) % 3 == 0 { F_SHOP_UP_B } else { F_SHOP_UP_A };
                self.fac(f, up, (x1, 0.0), (x0, 0.0), y0, y1, b % 2 == 1);
                self.fac(f, F_SHOP_UP_B, (x0, d), (x1, d), y0, y1, b % 2 == 0);
            }
        }
        self.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, 3.6);
        self.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        self.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        self.slab(f, T_FELT, 0.0, 0.0, w, d, h);
        self.cbox(f, 0x8a877f, -0.15, -0.15, w + 0.15, d + 0.15, h, h + 0.35);
        // concrete canopy over the pavement
        self.cbox(f, 0x9a978f, -0.2, -2.2, w + 0.2, 0.0, 3.5, 3.68);
        // yard doors and bins behind
        for b in 0..bays {
            let x = b as f32 * 6.0 + 2.0;
            self.cbox(f, 0x3d4a57, x, d, x + 1.0, d + 0.06, 0.1, 2.1);
            if self.rng.chance(0.5) {
                let bc = [0x2f5a3a, 0x33363a, 0x8a3028][self.rng.idx(3)];
                self.cbox(f, bc, x + 2.0, d + 0.2, x + 3.2, d + 1.0, 0.1, 1.3);
            }
        }
        self.coll(f, 0.0, 0.0, w, d, h + 0.3, true);
    }

    fn pub_house(&mut self, f: &F) {
        let base = self.level(f, 0.0, 0.0, 12.0, 10.0);
        self.lifted(base, |g| g.pub_house0(f));
    }
    fn pub_house0(&mut self, f: &F) {
        let (w, d, h) = (12.0, 10.0, 6.6);
        self.fac(f, F_PUB, (6.0, 0.0), (0.0, 0.0), 0.0, 3.6, false);
        self.fac(f, F_PUB, (12.0, 0.0), (6.0, 0.0), 0.0, 3.6, true);
        self.fac(f, F_SHOP_UP_A, (6.0, 0.0), (0.0, 0.0), 3.6, h, false);
        self.fac(f, F_SHOP_UP_A, (12.0, 0.0), (6.0, 0.0), 3.6, h, true);
        self.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        self.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, h);
        self.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        self.gable_roof(f, T_SLATE, T_BRICK, 0.0, 0.0, w, d, h, 2.8, 0.3);
        self.chimney(f, 0.7, d / 2.0, h + 1.6, h + 4.0, T_BRICK);
        self.chimney(f, w - 0.7, d / 2.0, h + 1.6, h + 4.0, T_BRICK);
        // hanging sign
        self.cbox(f, 0x1a1a1c, 5.95, -1.0, 6.05, 0.0, 4.9, 4.98);
        self.cbox(f, 0x14201a, 5.97, -0.95, 6.03, -0.15, 3.9, 4.85);
        self.cbox(f, 0xd9b55a, 5.96, -0.8, 6.04, -0.3, 4.1, 4.65);
        self.coll(f, 0.0, 0.0, w, d, h + 2.8, true);
    }

    fn shed(&mut self, f: &F, bays: usize, d: f32) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 12.0, d);
        self.lifted(base, |g| g.shed0(f, bays, d));
    }
    fn shed0(&mut self, f: &F, bays: usize, d: f32) {
        let w = bays as f32 * 12.0;
        for b in 0..bays {
            self.fac(f, F_IND, ((b + 1) as f32 * 12.0, 0.0), (b as f32 * 12.0, 0.0), 0.0, 6.0, b % 2 == 1);
        }
        self.wall(f, T_CORRUG, (0.0, 0.0), (0.0, d), 0.0, 6.0);
        self.wall(f, T_CORRUG, (0.0, d), (w, d), 0.0, 6.0);
        self.wall(f, T_CORRUG, (w, d), (w, 0.0), 0.0, 6.0);
        // ridge runs front to back on big sheds: build the roof in a frame turned a quarter
        self.gable_roof(f, T_CORRUG, T_CORRUG, 0.0, 0.0, w, d, 6.0, 2.2, 0.2);
        self.coll(f, 0.0, 0.0, w, d, 8.2, true);
    }

    fn cooling_tower(&mut self, x: f32, z: f32, r: f32, h: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.cooling_tower0(x, z, r, h));
    }
    fn cooling_tower0(&mut self, x: f32, z: f32, r: f32, h: f32) {
        let n = 12;
        let sec: Vec<(f32, f32, f32, f32)> = (0..=n)
            .map(|k| {
                let t = k as f32 / n as f32;
                let rr = r * (0.62 + 0.38 * ((t - 0.72) / 0.72).powi(2)).min(1.0) * if t > 0.72 { 1.0 + (t - 0.72) * 0.25 } else { 1.0 };
                (t * h, rr, rr, 0.0)
            })
            .collect();
        let cols = [0x8f8d86, 0x9a9890, 0x858379, 0x94928a];
        self.p.solid.tube(&tr(x, 0.0, z), &sec, 20, |s, i| Some(pal_uv(cols[(s + i / 5) % 4])), (None, None));
        // dark mouth
        self.p.col(0x1c1c1e).prism(&tr(x, h - 0.4, z), r * 0.66, r * 0.66, 0.1, 20, true);
        self.c.colliders.push(Collider { min_x: x - r * 0.78, max_x: x + r * 0.78, min_z: z - r * 0.78, max_z: z + r * 0.78, h, los: true });
    }

    fn stack(&mut self, x: f32, z: f32, h: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.stack0(x, z, h));
    }
    fn stack0(&mut self, x: f32, z: f32, h: f32) {
        let n = 10;
        let sec: Vec<(f32, f32, f32, f32)> = (0..=n).map(|k| (k as f32 / n as f32 * h, 1.7 - 0.7 * k as f32 / n as f32, 1.7 - 0.7 * k as f32 / n as f32, 0.0)).collect();
        self.p.solid.tube(&tr(x, 0.0, z), &sec, 12, |s, _| Some(pal_uv(if s >= 7 { [0xb8322a, 0xe8e6de, 0xb8322a][s - 7] } else { 0x7a4a3a })), (None, None));
        self.p.glow(0xff3030).cuboid(v3(x, h + 0.3, z), v3(0.4, 0.4, 0.4));
        self.c.colliders.push(Collider { min_x: x - 1.5, max_x: x + 1.5, min_z: z - 1.5, max_z: z + 1.5, h, los: true });
    }

    fn gas_holder(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.gas_holder0(x, z));
    }
    fn gas_holder0(&mut self, x: f32, z: f32) {
        let (r, h) = (11.0, 13.0);
        self.p.col(0x4f6a5a).prism(&tr(x, 0.0, z), r, r, h, 24, true);
        self.p.col(0x435a4c).prism(&tr(x, h, z), r, r * 0.3, 1.6, 24, true);
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let (px, pz) = (x + a.sin() * (r + 0.7), z + a.cos() * (r + 0.7));
            self.p.col(0x2f3f36).prism(&tr(px, 0.0, pz), 0.22, 0.18, h + 5.0, 5, false);
        }
        for y in [h * 0.5, h + 4.8] {
            self.p.col(0x2f3f36).prism(&tr(x, y, z), r + 0.9, r + 0.9, 0.25, 24, false);
        }
        self.c.colliders.push(Collider { min_x: x - r * 0.8, max_x: x + r * 0.8, min_z: z - r * 0.8, max_z: z + r * 0.8, h: h + 2.0, los: true });
    }

    /// Run of railings (alpha-cut texture) following the ground, optionally solid.
    fn railing(&mut self, f: &F, a: (f32, f32), b: (f32, f32), h: f32, solid: bool) {
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let n = (len / 8.0).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (pa, pb) = ((a.0 + (b.0 - a.0) * s0, a.1 + (b.1 - a.1) * s0), (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1));
            let (ya, yb) = (self.gy(f, pa.0, pa.1) - l + 0.05, self.gy(f, pb.0, pb.1) - l + 0.05);
            let (ua, ub) = ((len * s0 / 2.0).round(), (len * s1 / 2.0).round().max((len * s0 / 2.0).round() + 1.0));
            let q = [f.v(pa.0, ya, pa.1), f.v(pb.0, yb, pb.1), f.v(pb.0, yb + h, pb.1), f.v(pa.0, ya + h, pa.1)];
            self.p.tex(T_RAIL).quad2(q, [(ua, 1.0), (ub, 1.0), (ub, 0.0), (ua, 0.0)]);
        }
        if solid {
            self.gcoll(f, a.0.min(b.0) - 0.08, a.1.min(b.1) - 0.08, a.0.max(b.0) + 0.08, a.1.max(b.1) + 0.08, h, false);
        }
    }

    /// Bow-top wagon with a piebald cob grazing beside it.
    fn vardo(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.vardo0(x, z));
    }
    fn vardo0(&mut self, x: f32, z: f32) {
        // the model is built in Blender (assets/vardo.py): origin under the middle of the bed,
        // +x towards the shafts
        let m = tr(x + 1.6, 0.0, z);
        for part in crate::meshgen::vardo_models() {
            self.p.tex(T_VARDO).append(&part.geo, &m);
        }
        let f = F::new(x, z, 0);
        self.coll(&f, -0.3, -1.15, 4.4, 1.15, 3.2, true);
        // hearth: fire ring, kettle iron and water jack
        self.coll(&f, 4.2, -2.6, 5.6, -1.0, 1.2, false);
        self.horse(HorseSpot { x: x + 7.5, z: z + 4.5, yaw: 2.4, coat: 0, scale: 1.0, roam: 0.0, home: true });
    }
    /// A tethered horse: the animal itself is an animated model drawn by the renderer; here it
    /// gets its place, something solid to bump into, and the tether peg.
    /// Moves a spot out from under any tree already planted in this cell.
    fn clear_of_trees(&self, mut x: f32, mut z: f32) -> (f32, f32) {
        for _ in 0..4 {
            let Some(&(tx, tz)) = self.trees.iter().find(|t| (t.0 - x).hypot(t.1 - z) < TREE_CLEAR) else { break };
            let (dx, dz) = (x - tx, z - tz);
            let d = dx.hypot(dz);
            let (ux, uz) = if d > 0.05 { (dx / d, dz / d) } else { (1.0, 0.0) };
            x = tx + ux * (TREE_CLEAR + 0.2);
            z = tz + uz * (TREE_CLEAR + 0.2);
        }
        (x, z)
    }
    fn horse(&mut self, mut spot: HorseSpot) {
        (spot.x, spot.z) = self.clear_of_trees(spot.x, spot.z);
        let (x, z) = (spot.x, spot.z);
        let base = ground_y(x, z);
        self.c.horses.push(spot);
        self.lifted(base, |g| {
            g.c.colliders.push(Collider { min_x: x - 0.9, max_x: x + 0.9, min_z: z - 0.9, max_z: z + 0.9, h: 1.8, los: false });
            g.p.col(0x6b5236).prism(&tr(x + 2.4, -0.1, z + 1.6), 0.035, 0.03, 0.45, 6, true);
        });
    }
    /// A horse loose in a field: it wanders, so it has no fixed collider (animals.rs keeps people
    /// from walking through it).
    fn loose_horse(&mut self, x: f32, z: f32, roam: f32) {
        let (x, z) = self.clear_of_trees(x, z);
        let coat = [0u8, 1, 2, 3, 1, 0, 2, 1][self.rng.idx(8)];
        let (yaw, scale) = (self.rng.range(0.0, TAU), self.rng.range(0.86, 1.08));
        self.c.horses.push(HorseSpot { x, z, yaw, coat, scale, roam, home: false });
    }
    fn tethered(&mut self, x: f32, z: f32) {
        let coat = [1u8, 2, 3, 0, 2, 1][self.rng.idx(6)];
        let (yaw, scale) = (self.rng.range(0.0, TAU), self.rng.range(0.88, 1.06));
        self.horse(HorseSpot { x, z, yaw, coat, scale, roam: 0.0, home: false });
    }

    fn playground(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.playground0(x, z));
    }
    fn playground0(&mut self, x: f32, z: f32) {
        self.top(&WORLD, T_TARMAC, x - 6.0, z - 5.0, x + 6.0, z + 5.0, 0.13);
        // swings
        for s in [-2.2f32, 2.2] {
            for l in [-1.0f32, 1.0] {
                let m = tr(x + s, 0.1, z - 2.0 + l * 0.9) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -l * 0.36).to_homogeneous();
                self.p.col(0x2f5fa8).prism(&m, 0.05, 0.05, 2.6, 6, false);
            }
        }
        self.p.col(0x2f5fa8).cuboid(v3(x, 2.52, z - 2.0), v3(4.6, 0.09, 0.09));
        for s in [-1.0f32, 1.0] {
            for c in [-0.22f32, 0.22] {
                self.p.col(0x9a9da0).cuboid(v3(x + s + c, 1.55, z - 2.0), v3(0.02, 1.9, 0.02));
            }
            self.p.col(0x1a1a1c).cuboid(v3(x + s, 0.6, z - 2.0), v3(0.5, 0.05, 0.2));
        }
        // roundabout
        self.p.col(0xc8281e).prism(&tr(x + 3.0, 0.3, z + 2.2), 1.3, 1.3, 0.1, 12, true);
        self.p.col(0xf2d23c).prism(&tr(x + 3.0, 0.1, z + 2.2), 0.1, 0.1, 1.0, 6, false);
        // slide
        self.p.col(0x9a9da0).cuboid_m(&(tr(x - 3.0, 1.0, z + 2.0) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.6).to_homogeneous()), v3(0.6, 0.05, 3.4), (1.0, 1.0, 1.0));
        for l in [-0.28f32, 0.28] {
            self.p.col(0xc8281e).prism(&tr(x - 3.0 + l, 0.1, z + 0.75), 0.04, 0.04, 1.9, 5, false);
        }
        self.c.colliders.push(Collider { min_x: x + 1.9, max_x: x + 4.1, min_z: z + 1.1, max_z: z + 3.3, h: 1.0, los: false });
    }

    fn goal(&mut self, x: f32, z: f32, face: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.goal0(x, z, face));
    }
    fn goal0(&mut self, x: f32, z: f32, face: f32) {
        for s in [-3.0f32, 3.0] {
            self.p.col(0xf0f0ec).prism(&tr(x, 0.1, z + s), 0.06, 0.06, 2.3, 6, false);
            self.c.colliders.push(Collider { min_x: x - 0.1, max_x: x + 0.1, min_z: z + s - 0.1, max_z: z + s + 0.1, h: 2.4, los: false });
        }
        self.p.col(0xf0f0ec).cuboid(v3(x, 2.4, z), v3(0.12, 0.12, 6.1));
        let _ = face;
    }

    // ----- roads -----

    /// Road markings owned by this cell: its west road, its north road (not on the sands, which
    /// have none) and the junction at its north-west corner, each marked as its class is.
    fn markings(&mut self, ci: i32, cj: i32, north_road: bool) {
        if crate::roads::on() {
            return;
        }
        let (rx, rz) = node_pos(ci, cj);
        let (y, white, yellow) = (0.03, 0xdcdcd4, 0xd8b83a);
        for ew in [false, true] {
            if ew && !north_road {
                continue;
            }
            let class = if ew { road_ew(ci, cj) } else { road_ns(ci, cj) };
            let hw = class.half();
            // a mark `a` metres along the road from the junction and `o` to the side of its
            // middle (towards this cell is positive), `la` long and `lo` wide (half sizes)
            let put = |g: &mut Gen, hex: u32, a: f32, o: f32, la: f32, lo: f32| {
                if ew {
                    g.flat(hex, rx + a, rz + o, la, lo, y)
                } else {
                    g.flat(hex, rx + o, rz + a, lo, la, y)
                }
            };
            match class {
                Road::Street | Road::Estate | Road::Aroad => {
                    let mut k = 14.0;
                    while k <= 66.0 {
                        put(self, white, k, 0.0, 1.5, 0.07);
                        k += 6.0;
                    }
                }
                Road::Main => {
                    // a hatched strip down the middle
                    for o in [-0.9f32, 0.9] {
                        put(self, white, 40.0, o, 25.0, 0.06);
                    }
                    let mut k = 16.0;
                    while k <= 64.0 {
                        put(self, white, k, 0.0, 0.14, 0.84);
                        k += 3.0;
                    }
                }
                Road::Terrace | Road::Lane | Road::Track | Road::Path | Road::None => {}
            }
            if class == Road::Aroad {
                for o in [-(hw - 0.25), hw - 0.25] {
                    put(self, white, 40.0, o, 31.0, 0.05);
                }
            }
            if matches!(class, Road::Lane | Road::Track | Road::Path | Road::None) {
                continue;
            }
            // give-way lines on the approach lane at each end, set back from the road crossed:
            // only where three or more roads meet, and not on a main road that carries on
            let side = if ew { 1.0 } else { -1.0 };
            let cross = |n: i32| if ew { road_ns(ci + n, cj - 1).half().max(road_ns(ci + n, cj).half()) } else { road_ew(ci - 1, cj + n).half().max(road_ew(ci, cj + n).half()) };
            let (e0, e1) = (cross(0) + 0.8, 80.0 - cross(1) - 0.8);
            let gives = |n: i32| {
                let (ni, nj) = if ew { (ci + n, cj) } else { (ci, cj + n) };
                let on = if ew { road_ew(ci + 2 * n - 1, cj) } else { road_ns(ci, cj + 2 * n - 1) };
                neighbors(ni, nj).1 >= 3 && !(matches!(class, Road::Main | Road::Aroad) && matches!(on, Road::Main | Road::Aroad))
            };
            let (g0, g1) = (gives(0), gives(1));
            for d in 0..((hw - 0.5) / 0.9) as usize {
                let o = 0.5 + d as f32 * 0.9;
                for r in [0.0f32, 0.4] {
                    if g0 {
                        put(self, white, e0 + r, side * o, 0.1, 0.3);
                    }
                    if g1 {
                        put(self, white, e1 - r, -side * o, 0.1, 0.3);
                    }
                }
            }
            // double yellows near the junctions
            if matches!(class, Road::Street | Road::Main) {
                for s in [-1.0f32, 1.0] {
                    for e in [14.5f32, 65.5] {
                        for off in [hw - 0.7, hw - 0.45] {
                            put(self, yellow, e, s * off, 6.0, 0.05);
                        }
                    }
                }
            }
            // zebra crossing with Belisha beacons
            let zebra = match class {
                Road::Main => hash(ci, cj, 41 + ew as u32) % 2 == 0,
                Road::Street | Road::Estate => !ew && hash(ci, cj, 41) % 3 == 0,
                _ => false,
            };
            if zebra {
                let n = (2.0 * (hw - 0.8) / 1.2) as usize + 1;
                for b in 0..n {
                    put(self, 0xeeeeea, 40.0, -(hw - 0.8) + b as f32 * 1.2, 1.5, 0.3);
                }
                let (o, a) = (hw + 0.7, 1.8);
                if ew {
                    self.belisha(rx + 40.0 - a, rz - o);
                    self.belisha(rx + 40.0 + a, rz + o);
                } else {
                    self.belisha(rx - o, rz + 40.0 - a);
                    self.belisha(rx + o, rz + 40.0 + a);
                }
            }
            // a bus stop on this cell's side of a main road: the cage at the kerb, the shelter behind it
            if class == Road::Main && bus_stop(ci, cj, ew) {
                for o in [hw - 2.7, hw - 0.3] {
                    put(self, yellow, 26.0, o, 8.0, 0.06);
                }
                for a in [18.0f32, 34.0] {
                    put(self, yellow, a, hw - 1.5, 0.06, 1.2);
                }
                let (sx, sz, rot) = if ew { (rx + 26.0, rz + hw + 1.6, 0) } else { (rx + hw + 1.6, rz + 26.0, 2) };
                self.bus_shelter(&F::new(sx, sz, rot), 0.0, 0.0);
            }
        }
    }
}

/// Is there a bus stop on this cell's side of its west (or, `ew`, north) road? Only main roads have them.
pub fn bus_stop(ci: i32, cj: i32, ew: bool) -> bool {
    district(ci, cj) != District::Country && hash(ci, cj, 43 + ew as u32) % 3 == 0
}

/// The classes of the roads on a cell's four sides: west, north, east, south.
pub fn sides(ci: i32, cj: i32) -> [Road; 4] {
    [road_ns(ci, cj), road_ew(ci, cj), road_ns(ci + 1, cj), road_ew(ci, cj + 1)]
}

/// Everything a town block has whatever is built on it: the carriageways with their markings,
/// verges where the road is narrower than the gap between blocks, the pavement and its kerb,
/// street lamps, cars left at the kerb and the bins out on the pavement.
fn frame_town(g: &mut Gen, ci: i32, cj: i32, d: District) {
    let (cx, cz) = block_center(ci, cj);
    let r = sides(ci, cj);
    let h = r.map(|c| c.half());
    g.top(&WORLD, T_TARMAC, cx - 40.0, cz - 40.0, cx + 40.0, cz + 40.0, 0.0);
    g.markings(ci, cj, true);
    let f = F::new(cx, cz, 0);
    let (xw, zn, xe, zs) = (-40.0 + h[0], -40.0 + h[1], 40.0 - h[2], 40.0 - h[3]);
    // what lies between the pavement and a carriageway narrower than the gap between blocks:
    // grass beside an estate road, and where the plan has left the road out or made it a path
    // or a drive, grass in the estates and flags or concrete elsewhere
    let soft = matches!(d, District::Suburb | District::Downtown) || matches!(cell_kind(ci, cj), CellKind::Park);
    let verge = |c: Road| match c {
        Road::Estate => T_GRASS,
        Road::None | Road::Path | Road::Track if soft => T_GRASS,
        Road::None if d == District::Industrial => T_CONCRETE,
        _ => T_PAVE,
    };
    let kerb = |g: &mut Gen, a: (f32, f32), b: (f32, f32)| g.gwall(&f, T_CONCRETE, a, b, -0.05, PAVE_Y);
    // west and east verges run the whole side; north and south ones fill in between them
    if h[0] < 8.0 {
        g.top(&f, verge(r[0]), xw, zn, -32.0, zs, PAVE_Y);
        kerb(g, (xw, zn), (xw, zs));
        kerb(g, (-32.0, zn), (xw, zn));
        kerb(g, (xw, zs), (-32.0, zs));
    } else {
        kerb(g, (-32.0, -32.0), (-32.0, 32.0));
    }
    if h[2] < 8.0 {
        g.top(&f, verge(r[2]), 32.0, zn, xe, zs, PAVE_Y);
        kerb(g, (xe, zs), (xe, zn));
        kerb(g, (xe, zn), (32.0, zn));
        kerb(g, (32.0, zs), (xe, zs));
    } else {
        kerb(g, (32.0, 32.0), (32.0, -32.0));
    }
    if h[1] < 8.0 {
        g.top(&f, verge(r[1]), -32.0, zn, 32.0, -32.0, PAVE_Y);
    }
    kerb(g, (32.0, zn), (-32.0, zn));
    if h[3] < 8.0 {
        g.top(&f, verge(r[3]), -32.0, 32.0, 32.0, zs, PAVE_Y);
    }
    kerb(g, (-32.0, zs), (32.0, zs));
    g.top(&WORLD, T_PAVE, cx - 32.0, cz - 32.0, cx + 32.0, cz + 32.0, PAVE_Y);
    // a path through the old town or the centre is a cobbled ginnel, not a strip of tarmac
    if matches!(d, District::OldTown | District::Midtown) {
        for (k, c) in r.iter().enumerate() {
            if *c == Road::Path {
                let w = c.half();
                let (x0, z0, x1, z1) = [(-40.0, -40.0, -40.0 + w, 40.0), (-40.0, -40.0, 40.0, -40.0 + w), (40.0 - w, -40.0, 40.0, 40.0), (-40.0, 40.0 - w, 40.0, 40.0)][k];
                g.top(&f, T_COBBLE, x0, z0, x1, z1, 0.02);
            }
        }
    }
    lanes::infill(g, ci, cj, d, r);
    // lamps at the corners, where there is a street to light
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (ns, ew) = (r[if a < 0.0 { 0 } else { 2 }], r[if b < 0.0 { 1 } else { 3 }]);
        if ns.exists() || ew.exists() {
            g.lamp(cx + a * 31.5, cz + b * 31.5);
        }
    }
    // a young tree here and there on the verge of an estate road
    for (k, c) in r.iter().enumerate() {
        if *c != Road::Estate {
            continue;
        }
        for t in [-25.0f32, 25.0] {
            if g.rng.chance(0.4) {
                let o = 33.0;
                let (x, z) = [(cx - o, cz + t), (cx + t, cz - o), (cx + o, cz + t), (cx + t, cz + o)][k];
                let hgt = g.rng.range(4.6, 6.5);
                g.tree_kind(x, z, hgt, 1);
            }
        }
    }
    // kerbside parking on the west and north roads, where the class of road has any
    let (rx, rz) = node_pos(ci, cj);
    let busy = if d == District::Industrial { 0.25 } else { 0.5 };
    for _ in 0..2 {
        if let Some(off) = r[0].parking().filter(|_| g.rng.chance(busy)) {
            let side = g.rng.sign();
            let z = cz + g.rng.range(-20.0, 20.0);
            g.c.parked.push((rx + side * off, z, if side > 0.0 { 0.0 } else { PI }));
        }
        if let Some(off) = r[1].parking().filter(|_| g.rng.chance(busy)) {
            let side = g.rng.sign();
            let x = cx + g.rng.range(-20.0, 20.0);
            g.c.parked.push((x, rz + side * off, if side > 0.0 { -PI / 2.0 } else { PI / 2.0 }));
        }
    }
    // wheelie bins, pillar boxes and the odd abandoned trolley on the pavement
    let bins = [0x2f5a3a, 0x33363a, 0x5a4630, 0x2a4a7a];
    for side in [-1.0f32, 1.0] {
        let nb = if matches!(d, District::Suburb | District::OldTown) { 3 } else { 1 };
        for _ in 0..nb {
            if g.rng.chance(0.6) {
                let (v, c) = (g.rng.range(-24.0, 24.0), bins[g.rng.idx(4)]);
                if g.rng.chance(0.5) {
                    g.prop(PropKind::Bin, cx + side * 31.0, cz + v, 0.0, c);
                } else {
                    g.prop(PropKind::Bin, cx + v, cz + side * 31.0, 0.0, c);
                }
            }
        }
        if g.rng.chance(0.2) {
            let x = cx + g.rng.range(-22.0, 22.0);
            g.prop(PropKind::Postbox, x, cz + side * 31.1, 0.0, 0xc01c1c);
        }
        if g.rng.chance(0.18) {
            let (z, yaw) = (cz + g.rng.range(-22.0, 22.0), g.rng.range(0.0, TAU));
            g.prop(PropKind::Trolley, cx - side * 31.0, z, yaw, 0x9a9da0);
        }
    }
}

/// The carriageways round a country block (each side as wide as its class of road) with the
/// land between them: `base` everywhere, to be covered by whatever the field is.
fn frame_country(g: &mut Gen, ci: i32, cj: i32, base: usize) -> [f32; 4] {
    let (cx, cz) = block_center(ci, cj);
    let r = sides(ci, cj);
    // only a road for traffic is tarmac; a track is two ruts and a path a trodden line on the
    // land, and where the plan has left the road out the land simply runs on
    let h = r.map(|c| if c.drivable() { c.half() } else { 0.0 });
    let (xw, zn, xe, zs) = (cx - 40.0 + h[0], cz - 40.0 + h[1], cx + 40.0 - h[2], cz + 40.0 - h[3]);
    if plan().land(ci, cj) != Some(Use::Beck) {
        g.top(&WORLD, base, xw, zn, xe, zs, 0.0);
    }
    if h[0] > 0.0 {
        g.top(&WORLD, T_TARMAC, cx - 40.0, cz - 40.0, xw, cz + 40.0, 0.0);
    }
    if h[2] > 0.0 {
        g.top(&WORLD, T_TARMAC, xe, cz - 40.0, cx + 40.0, cz + 40.0, 0.0);
    }
    if h[1] > 0.0 {
        g.top(&WORLD, T_TARMAC, xw, cz - 40.0, xe, zn, 0.0);
    }
    if h[3] > 0.0 {
        g.top(&WORLD, T_TARMAC, xw, zs, xe, cz + 40.0, 0.0);
    }
    for (k, c) in r.iter().enumerate() {
        // this cell's half of the track or path: a strip `a`..`b` metres in from the edge
        let (a, b) = match c {
            Road::Track => (0.55, 1.35),
            Road::Path => (0.0, 0.7),
            _ => continue,
        };
        let (x0, z0, x1, z1) = [(cx - 40.0 + a, cz - 40.0, cx - 40.0 + b, cz + 40.0), (cx - 40.0, cz - 40.0 + a, cx + 40.0, cz - 40.0 + b), (cx + 40.0 - b, cz - 40.0, cx + 40.0 - a, cz + 40.0), (cx - 40.0, cz + 40.0 - b, cx + 40.0, cz + 40.0 - a)][k];
        g.top(&WORLD, T_SAND, x0, z0, x1, z1, 0.045);
    }
    g.markings(ci, cj, true);
    [xw, zn, xe, zs]
}

// ---------------------------------------------------------------------------------------------
// Districts
// ---------------------------------------------------------------------------------------------

/// Small thing standing on the ground at (x, z): runs `f` with y = 0 at ground level.
fn on_ground(g: &mut Gen, x: f32, z: f32, f: impl FnOnce(&mut Gen)) {
    g.lifted(ground_y(x, z), f);
}

fn terraces(g: &mut Gen, cx: f32, cz: f32) {
    g.terrace_row(&F::new(cx - 28.8, cz - 28.5, 0), 12, 6.0);
    g.terrace_row(&F::new(cx + 28.8, cz + 28.5, 1), 12, 6.0);
    // cobbled back lanes
    for s in [-1.0f32, 1.0] {
        g.top(&WORLD, T_COBBLE, cx - 32.0, cz + s * 12.4 - 2.2, cx + 32.0, cz + s * 12.4 + 2.2, 0.115);
    }
    g.terrace_row(&F::new(cx - 28.5, cz + 9.6, 2), 4, 6.0);
    g.terrace_row(&F::new(cx + 28.5, cz - 9.6, 3), 4, 6.0);
    g.top(&WORLD, T_COBBLE, cx - 14.4, cz - 10.2, cx + 14.4, cz + 10.2, 0.115);
    if g.rng.chance(0.7) {
        g.garage_row(&F::new(cx + 10.4, cz + 2.75, 1), 2, true);
    } else {
        g.top(&WORLD, T_GRASS, cx - 10.0, cz - 6.0, cx + 10.0, cz + 6.0, 0.125);
        g.goal(cx - 9.0, cz, 0.0);
        g.goal(cx + 9.0, cz, 0.0);
    }
}

fn semis(g: &mut Gen, cx: f32, cz: f32) {
    for (f, hd) in [(F::new(cx - 30.0, cz - 23.0, 0), PI), (F::new(cx + 30.0, cz + 23.0, 1), 0.0)] {
        g.top(&f, T_GRASS, 0.0, -5.3, 60.0, 0.0, 0.12);
        g.top(&f, T_GRASS, 0.0, 7.5, 60.0, 23.0, 0.12);
        for k in 0..4 {
            g.semi_pair(&f, k as f32 * 16.0, 15.5);
            if k < 3 {
                let x = k as f32 * 16.0 + 12.0;
                g.top(&f, T_CONCRETE, x + 0.3, -5.3, x + 3.7, 7.4, 0.125);
                g.boundary(&f, 3, x, 7.5, x + 4.0, 7.5, false);
                if g.rng.chance(0.55) {
                    let (px, pz) = f.p(x + 2.0, 2.0);
                    g.c.parked.push((px, pz, hd));
                }
            }
        }
        g.boundary(&f, 3, 0.0, 23.0, 60.0, 23.0, false);
        g.gcoll(&f, 0.0, 7.5, 60.0, 23.0, 1.9, true);
    }
}

/// A tower-block cell is one point block (this many floors) or, `None`, two deck-access slabs.
/// Decided by hash, not by the cell's random stream, so the distant stand-in agrees (`far.rs`).
pub fn tower_floors(ci: i32, cj: i32) -> Option<usize> {
    let h = hash(ci, cj, 81);
    (h % 100 < 55).then(|| 10 + (h >> 8) as usize % 9)
}
pub fn deck_floors(ci: i32, cj: i32) -> usize {
    3 + (hash(ci, cj, 82) % 2) as usize
}
/// What a works cell is: 0 a big shed and containers, 1 cooling towers and a stack (the power
/// station), 2 a gas holder, 3 a shed, a stack and tanks. The plan's works are sheds unless a
/// landmark says otherwise.
pub fn works_kind(ci: i32, cj: i32) -> u32 {
    match plan().landmark(ci, cj).map(|l| l.kind) {
        Some(Kind::Power) => 1,
        Some(Kind::GasWorks) => 2,
        _ if crate::plan::inside(ci, cj) => [0, 3, 0, 0, 3][(hash(ci, cj, 83) % 5) as usize],
        _ => hash(ci, cj, 83) % 3,
    }
}

fn tower_estate(g: &mut Gen, cx: f32, cz: f32) {
    g.top(&WORLD, T_GRASS, cx - 29.0, cz - 29.0, cx + 29.0, cz + 29.0, 0.12);
    if let Some(floors) = tower_floors(g.ci, g.cj) {
        g.tower(&F::new(cx - 22.0, cz - 24.0, 0), floors);
        g.top(&WORLD, T_PAVE, cx - 24.0, cz - 28.0, cx + 4.0, cz - 24.0, 0.125);
        // car park
        g.top(&WORLD, T_TARMAC, cx - 26.0, cz + 6.0, cx + 26.0, cz + 26.0, 0.125);
        for k in -3..=3 {
            let x = cx + k as f32 * 6.0;
            g.flat(0xdcdcd4, x + 3.0, cz + 21.0, 0.06, 2.5, 0.145);
            if g.rng.chance(0.5) {
                g.c.parked.push((x, cz + 21.0, 0.0));
            }
        }
        g.garage_row(&F::new(cx + 22.5, cz, 2), 2, true);
        // "no ball games"
        on_ground(g, cx - 4.0, cz + 2.0, |g| {
            g.p.col(0x55585c).prism(&tr(cx - 4.0, 0.1, cz + 2.0), 0.04, 0.04, 1.6, 5, false);
            g.p.col(0xf0f0ec).cuboid(v3(cx - 4.0, 1.75, cz + 2.0), v3(0.7, 0.45, 0.04));
            g.p.col(0xb01c1c).cuboid(v3(cx - 4.0, 1.75, cz + 2.03), v3(0.5, 0.08, 0.01));
        });
        if g.rng.chance(0.6) {
            g.playground(cx + 12.0, cz - 4.0);
        }
        g.c.pickups.push((cx - 10.0, cz + 2.0));
    } else {
        let floors = deck_floors(g.ci, g.cj);
        g.deck_flats(&F::new(cx - 26.0, cz - 26.0, 0), 8, floors);
        g.deck_flats(&F::new(cx + 26.0, cz + 26.0, 1), 8, floors);
        g.top(&WORLD, T_PAVE, cx - 28.0, cz - 4.0, cx + 28.0, cz - 1.0, 0.125);
        g.garage_row(&F::new(cx - 10.4, cz + 4.0, 0), 2, true);
        for k in 0..3 {
            let x = cx - 20.0 + k as f32 * 20.0;
            g.washing(&WORLD, (x, cz - 12.0), (x + 7.0, cz - 12.0), 2.0);
        }
        for _ in 0..3 {
            let (x, z, h) = (cx + g.rng.range(-26.0, 26.0), cz + g.rng.range(-13.0, -7.0), g.rng.range(6.0, 9.0));
            g.tree(x, z, h);
        }
        g.c.pickups.push((cx + 16.0, cz - 2.5));
    }
}

fn town_centre(g: &mut Gen, cx: f32, cz: f32) {
    centre_block(g, &F::new(cx, cz, 0), None);
}

/// A block of the town centre in a frame centred on the block, its front (local -z) to one road:
/// a parade of shops on the front and another, or a shorter one and a pub, on the back, with the
/// service yard between. `first` picks the shop on the front's first bay.
fn centre_block(g: &mut Gen, c: &F, first: Option<usize>) {
    let sub = |x: f32, z: f32, turn: bool| {
        let (a, b) = c.p(x, z);
        F::new(a, b, if turn { c.rot ^ 1 } else { c.rot })
    };
    let up = 1 + g.rng.idx(2);
    g.parade(&sub(-24.0, -28.5, false), 8, up, first);
    if g.rng.chance(0.5) {
        let up2 = 1 + g.rng.idx(2);
        g.parade(&sub(24.0, 28.5, true), 8, up2, None);
    } else {
        g.parade(&sub(24.0, 28.5, true), 5, 1, None);
        g.pub_house(&sub(-14.0, 28.5, true));
    }
    // service yard between the parades
    g.top(c, T_TARMAC, -32.0, -17.5, 32.0, 17.5, 0.115);
    for k in 0..2 {
        let (x, z) = c.p(-14.0 + k as f32 * 22.0 + g.rng.range(-3.0, 3.0), g.rng.range(-8.0, 8.0));
        // builder's skip
        let along = c.rot >= 2;
        on_ground(g, x, z, |g| {
            g.model0(PropModel::Skip, x, z, if along { PI / 2.0 } else { 0.0 });
            let (hx, hz) = if along { (0.95, 1.75) } else { (1.75, 0.95) };
            g.c.colliders.push(Collider { min_x: x - hx, max_x: x + hx, min_z: z - hz, max_z: z + hz, h: 1.6, los: false });
        });
    }
    for k in -2..=2 {
        if g.rng.chance(0.5) {
            let (x, z) = c.p(k as f32 * 9.0, g.rng.range(-3.0, 3.0));
            g.c.parked.push((x, z, c.heading() + PI / 2.0));
        }
    }
    let (x, z) = c.p(-27.0, -26.0);
    g.phone_box(x, z);
    let (x, z) = c.p(6.0, -31.0);
    g.bus_shelter(&F::new(x, z, c.rot), 0.0, 0.0);
    let (x, z) = c.p(30.5, g.rng.range(-14.0, 14.0));
    g.c.pickups.push((x, z));
}

fn industrial(g: &mut Gen, cx: f32, cz: f32) {
    g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
    // palisade fence round the yard with a gate gap on the south side
    for (a, b) in [((-28.5, -28.5), (28.5, -28.5)), ((28.5, -28.5), (28.5, 28.5)), ((-28.5, 28.5), (-28.5, -28.5)), ((-28.5, 28.5), (-6.0, 28.5)), ((6.0, 28.5), (28.5, 28.5))] {
        g.railing(&F::new(cx, cz, 0), a, b, 2.2, true);
    }
    // the firm's board at the gate (the landmark's name where the works is one)
    let firm = plan().landmark(g.ci, g.cj).map(|l| l.name.clone()).unwrap_or_else(|| signs::firm_name(g.ci, g.cj).to_string());
    g.name_board(&F::new(cx, cz, 1), &firm, 15.0, -29.3, 0x23405c, 0xf2efe2);
    match works_kind(g.ci, g.cj) {
        0 => {
            g.shed(&F::new(cx - 24.0, cz - 26.0, 0), 4, 26.0);
            let cols = [0xa83228, 0x2e6a98, 0xc49a1c, 0x2a6a44, 0x7f8c8d, 0xc8661e];
            for k in 0..4 {
                if g.rng.chance(0.75) {
                    let x = cx - 18.0 + k as f32 * 12.0;
                    let stack = if g.rng.chance(0.35) { 2 } else { 1 };
                    let base = g.level(&WORLD, x - 1.25, cz + 10.0, x + 1.25, cz + 22.0);
                    g.lifted(base, |g| {
                        for s in 0..stack {
                            let c = cols[g.rng.idx(6)];
                            g.p.col(c).cuboid(v3(x, 1.4 + s as f32 * 2.62, cz + 16.0), v3(2.5, 2.6, 12.0));
                            g.p.col(0x2a2a2c).cuboid(v3(x, 1.4 + s as f32 * 2.62, cz + 22.02), v3(2.3, 2.4, 0.04));
                        }
                        g.p.col(0x3a3a3c).cuboid(v3(x, -1.0, cz + 16.0), v3(2.4, 2.2, 11.9));
                        g.c.colliders.push(Collider { min_x: x - 1.25, max_x: x + 1.25, min_z: cz + 10.0, max_z: cz + 22.0, h: 2.7 * stack as f32, los: true });
                    });
                }
            }
        }
        1 => {
            g.cooling_tower(cx - 13.0, cz - 10.0, 14.0, 44.0);
            g.cooling_tower(cx + 15.0, cz + 8.0, 12.0, 38.0);
            g.stack(cx + 20.0, cz - 20.0, 52.0);
        }
        k => {
            if k == 2 {
                g.gas_holder(cx - 12.0, cz - 12.0);
            } else {
                g.shed(&F::new(cx - 26.0, cz - 26.0, 0), 2, 20.0);
            }
            g.shed(&F::new(cx + 26.0, cz + 26.0, 1), 2, 18.0);
            g.stack(cx + 18.0, cz - 18.0, 36.0);
            for k in 0..3 {
                let (x, z) = (cx - 22.0 + k as f32 * 5.0, cz + 18.0);
                on_ground(g, x, z, |g| {
                    g.p.col(0xd8d6ce).prism(&tr(x, -1.5, z), 1.8, 1.8, 6.5, 12, true);
                    g.c.colliders.push(Collider { min_x: x - 1.5, max_x: x + 1.5, min_z: z - 1.5, max_z: z + 1.5, h: 5.0, los: true });
                });
            }
        }
    }
    if g.rng.chance(0.3) {
        g.c.pickups.push((cx + 30.8, cz + g.rng.range(-20.0, 20.0)));
    }
}

fn seafront_block(g: &mut Gen, cx: f32, cz: f32) {
    let amusements = plan().landmark(g.ci, g.cj).map_or(false, |l| l.kind == Kind::Amusements);
    // guest houses and amusements looking out to sea
    let f = F::new(cx + 28.5, cz - 27.0, 3);
    let h = 8.4;
    let base = g.level(&f, 0.0, 0.0, 54.0, 10.0);
    g.lifted(base, |g| {
        for b in 0..9 {
            let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
            let r = if amusements { [6, 7, 6, 8, 7, 6, 9, 7, 6][b] } else { g.rng.idx(10) };
            if r < 6 {
                g.fac(&f, if r % 2 == 0 { F_GUEST_A } else { F_GUEST_B }, (x1, 0.0), (x0, 0.0), 0.0, h, b % 2 == 1);
            } else {
                let (slot, gh) = [(F_ARCADE, 4.2), (F_BINGO, 4.2), (F_SHOP_CHIPPY, 3.6), (F_KEBAB, 3.6)][r - 6];
                g.fac(&f, slot, (x1, 0.0), (x0, 0.0), 0.0, gh, false);
                g.fac(&f, F_SHOP_UP_A, (x1, 0.0), (x0, 0.0), gh, h, false);
            }
            g.fac(&f, F_SHOP_UP_B, (x0, 10.0), (x1, 10.0), 5.4, h, false);
        }
        g.wall(&f, T_BRICK, (0.0, 10.0), (54.0, 10.0), 0.0, 5.4);
        g.wall(&f, T_BRICK, (0.0, 0.0), (0.0, 10.0), 0.0, h);
        g.wall(&f, T_BRICK, (54.0, 10.0), (54.0, 0.0), 0.0, h);
        g.gable_roof(&f, T_SLATE, T_BRICK, 0.0, 0.0, 54.0, 10.0, h, 3.0, 0.3);
        for k in 0..4 {
            g.chimney(&f, 0.8 + k as f32 * 17.4, 4.0, h + 2.0, h + 4.2, T_BRICK);
        }
        g.coll(&f, 0.0, 0.0, 54.0, 10.0, h + 3.0, true);
    });
    // back street terrace and a car park between
    g.terrace_row(&F::new(cx - 28.5, cz + 28.8, 2), 12, 6.0);
    g.top(&WORLD, T_TARMAC, cx - 14.4, cz - 30.0, cx + 18.4, cz + 30.0, 0.115);
    for k in -3..=3 {
        let z = cz + k as f32 * 7.0;
        g.flat(0xdcdcd4, cx + 12.0, z + 3.5, 2.6, 0.06, 0.135);
        if g.rng.chance(0.45) {
            g.c.parked.push((cx + 12.0, z, PI / 2.0));
        }
    }
    g.phone_box(cx + 23.0, cz + 28.2);
    if g.rng.chance(0.3) {
        g.c.pickups.push((cx + 2.0, cz + g.rng.range(-20.0, 20.0)));
    }
}

/// The trees on a green: (x, z, height). By hash, so the distant stand-in has the same ones.
pub fn park_trees(ci: i32, cj: i32) -> Vec<(f32, f32, f32)> {
    let (cx, cz) = block_center(ci, cj);
    let home = (ci, cj) == (2, 2);
    (0..12u32)
        .filter_map(|k| {
            let hk = hash(ci, cj, 340 + k);
            let (x, z) = (cx + (hk % 540) as f32 / 10.0 - 27.0, cz + ((hk >> 10) % 540) as f32 / 10.0 - 27.0);
            // clear of the paths, the kick-about pitch and the playground (the wagon at home)
            let clear = (x - cx).abs() >= 3.5 && (z - cz).abs() >= 3.5 && !(x - cx > 2.0 && z - cz > 2.0) && !(x - cx < -2.0 && z - cz < -2.0 && !home) && !(home && x - cx < -8.0 && z - cz < -6.0);
            clear.then(|| (x, z, 7.0 + (hk >> 20) as f32 % 4.0))
        })
        .collect()
}

fn park(g: &mut Gen, ci: i32, cj: i32, cx: f32, cz: f32) {
    g.top(&WORLD, T_GRASS, cx - 28.5, cz - 28.5, cx + 28.5, cz + 28.5, 0.12);
    g.top(&WORLD, T_PAVE, cx - 30.0, cz - 1.5, cx + 30.0, cz + 1.5, 0.13);
    g.top(&WORLD, T_PAVE, cx - 1.5, cz - 30.0, cx + 1.5, cz + 30.0, 0.13);
    let f = F::new(cx, cz, 0);
    for s in [-1.0f32, 1.0] {
        for (a, b) in [(-28.5f32, -2.5f32), (2.5, 28.5)] {
            g.railing(&f, (a, s * 28.5), (b, s * 28.5), 1.1, true);
            g.railing(&f, (s * 28.5, a), (s * 28.5, b), 1.1, true);
        }
    }
    let home = (ci, cj) == (2, 2);
    for (x, z, h) in park_trees(ci, cj) {
        g.tree(x, z, h);
    }
    if home {
        g.vardo(cx - 20.0, cz - 16.0);
        // a neighbour's mare on the far corner of the green
        g.horse(HorseSpot { x: cx + 19.0, z: cz - 20.0, yaw: 4.1, coat: 2, scale: 0.94, roam: 0.0, home: false });
    } else {
        g.playground(cx - 15.0, cz - 15.0);
        // somebody's cob tethered on the grass, as often as not
        if green_horses(ci, cj) {
            let (jx, jz) = (g.rng.range(-3.0, 3.0), g.rng.range(-3.0, 3.0));
            g.tethered(cx + 14.0 + jx, cz - 16.0 + jz);
            if g.rng.chance(0.45) {
                g.tethered(cx - 14.0 + jz, cz + 15.0 + jx);
            }
        }
    }
    // kick-about pitch
    g.goal(cx + 6.0, cz + 16.0, 0.0);
    g.goal(cx + 27.0, cz + 16.0, 0.0);
    g.flat(0xe6e6de, cx + 16.5, cz + 16.0, 0.06, 9.0, 0.135);
    g.prop(PropKind::Bench, cx - 2.6, cz + 9.0, PI / 2.0, 0x4a3a2a);
    g.prop(PropKind::Bench, cx + 9.0, cz - 2.6, 0.0, 0x4a3a2a);
    g.prop(PropKind::Bin, cx + 2.4, cz + 2.4, 0.0, 0x33363a);
    g.c.pickups.push((cx + 6.0, cz + 6.0));
    g.c.pickups.push((cx + 14.0, cz - 12.0));
}

fn supermarket(g: &mut Gen, cx: f32, cz: f32) {
    g.top(&WORLD, T_TARMAC, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
    let f = F::new(cx + 18.0, cz - 12.0, 1);
    let base = g.level(&f, 0.0, 0.0, 36.0, 16.0);
    g.lifted(base, |g| {
        for b in 0..3 {
            g.fac(&f, F_SUPER, ((b + 1) as f32 * 12.0, 0.0), (b as f32 * 12.0, 0.0), 0.0, 5.0, false);
        }
        g.wall(&f, T_BRICK_BUFF, (0.0, 0.0), (0.0, 16.0), 0.0, 5.0);
        g.wall(&f, T_BRICK_BUFF, (0.0, 16.0), (36.0, 16.0), 0.0, 5.0);
        g.wall(&f, T_BRICK_BUFF, (36.0, 16.0), (36.0, 0.0), 0.0, 5.0);
        g.gable_roof(&f, T_CORRUG, T_BRICK_BUFF, 0.0, 0.0, 36.0, 16.0, 5.0, 2.0, 0.3);
        g.coll(&f, 0.0, 0.0, 36.0, 16.0, 7.0, true);
    });
    for r in [0.0f32, 14.0] {
        for k in -3..=3 {
            let x = cx + k as f32 * 6.0;
            g.flat(0xdcdcd4, x + 3.0, cz + 6.0 + r, 0.06, 2.6, 0.135);
            if g.rng.chance(0.5) {
                g.c.parked.push((x, cz + 6.0 + r, if r > 0.0 { 0.0 } else { PI }));
            }
        }
    }
    for _ in 0..4 {
        let (x, z) = (cx + g.rng.range(-24.0, 24.0), cz + 13.0 + g.rng.range(-2.0, 2.0));
        let yaw = g.rng.range(0.0, TAU);
        g.prop(PropKind::Trolley, x, z, yaw, 0x9a9da0);
    }
    for k in 0..3 {
        g.prop(PropKind::Cone, cx - 26.0 + k as f32 * 1.4, cz - 6.0, 0.0, 0xff6a1a);
    }
    // bottle banks
    for (k, c) in [0x2f6a3f, 0x6a4a2a, 0xdedede].iter().enumerate() {
        let (x, z) = (cx - 26.0, cz + 20.0 + k as f32 * 2.6);
        on_ground(g, x, z, |g| {
            g.p.col(*c).prism(&tr(x, -0.5, z), 1.1, 0.9, 2.5, 8, true);
            g.c.colliders.push(Collider { min_x: x - 1.0, max_x: x + 1.0, min_z: z - 1.0, max_z: z + 1.0, h: 2.0, los: false });
        });
    }
    g.c.pickups.push((cx + 20.0, cz + 26.0));
}

// ---------------------------------------------------------------------------------------------
// Countryside
// ---------------------------------------------------------------------------------------------

fn sheep(g: &mut Gen, x: f32, z: f32) {
    let yaw = g.rng.range(0.0, TAU);
    let grazing = g.rng.chance(0.6);
    on_ground(g, x, z, |g| {
        let m = tr(x, 0.0, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        let wool = pal_uv(0xd8d4c6);
        g.p.solid.tube(&(m * tr(0.0, 0.62, 0.0) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI / 2.0).to_homogeneous()), &[(-0.52, 0.02, 0.02, 0.0), (-0.44, 0.24, 0.24, 0.0), (0.0, 0.3, 0.3, 0.0), (0.42, 0.25, 0.25, 0.0), (0.5, 0.02, 0.02, 0.0)], 8, |_, _| Some(wool), (None, None));
        let (hy, hz) = if grazing { (0.34, 0.66) } else { (0.78, 0.6) };
        let head = m * tr(0.0, hy, hz);
        g.p.col(0x1c1a18).cuboid_m(&head, v3(0.16, 0.18, 0.26), (1.0, 1.0, 1.0));
        for (lx, lz) in [(0.14f32, 0.3f32), (-0.14, 0.3), (0.14, -0.3), (-0.14, -0.3)] {
            g.p.col(0x1c1a18).cuboid_m(&(m * tr(lx, 0.2, lz)), v3(0.07, 0.42, 0.07), (1.0, 1.0, 1.0));
        }
        g.c.colliders.push(Collider { min_x: x - 0.4, max_x: x + 0.4, min_z: z - 0.4, max_z: z + 0.4, h: 1.0, los: false });
    });
}

/// Five-bar field gate across a gap in a boundary running along local x.
fn gate(g: &mut Gen, f: &F, x0: f32, x1: f32, z: f32) {
    let base = g.gy(f, (x0 + x1) / 2.0, z);
    g.lifted(base, |g| {
        for k in 0..5 {
            g.cbox(f, 0x8a7a62, x0, z - 0.03, x1, z + 0.03, 0.25 + k as f32 * 0.22, 0.33 + k as f32 * 0.22);
        }
        for x in [x0, x1 - 0.12] {
            g.cbox(f, 0x6b5a44, x, z - 0.07, x + 0.12, z + 0.07, 0.0, 1.35);
        }
    });
}

fn telegraph_poles(g: &mut Gen, x: f32, zn: f32, zs: f32) {
    let mut prev: Option<V3> = None;
    for k in 0..3 {
        // on the verge: clear of the lanes along the north and south sides, however wide
        let z = zn + 2.0 + k as f32 * (zs - zn - 4.0) / 2.0;
        let gy = ground_y(x, z);
        on_ground(g, x, z, |g| {
            g.p.col(0x4a3b2c).prism(&tr(x, -0.3, z), 0.13, 0.09, 8.3, 6, false);
            g.p.col(0x4a3b2c).cuboid(v3(x, 7.5, z), v3(1.4, 0.1, 0.1));
            g.c.colliders.push(Collider { min_x: x - 0.15, max_x: x + 0.15, min_z: z - 0.15, max_z: z + 0.15, h: 8.0, los: false });
        });
        let top = v3(x, gy + 7.55, z);
        if let Some(p) = prev {
            for s in [-0.6f32, 0.6] {
                let (a, b) = (p + v3(s, 0.0, 0.0), top + v3(s, 0.0, 0.0));
                let mid = (a + b) * 0.5 - v3(0.0, 0.5, 0.0);
                let w = v3(0.0, 0.012, 0.0);
                g.p.col(0x1a1a1a).quad2([a - w, mid - w, mid + w, a + w], [(0.0, 0.0); 4]);
                g.p.col(0x1a1a1a).quad2([mid - w, b - w, b + w, mid + w], [(0.0, 0.0); 4]);
            }
        }
        prev = Some(top);
    }
}

/// What a country cell is.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Land {
    Pasture,
    Meadow,
    Crop,
    Wood,
    Pines,
    Moor,
    Farm,
    /// Grass banks with the beck through the middle (only where the plan puts it).
    Beck,
}

pub fn land_of(ci: i32, cj: i32) -> Land {
    if let Some(u) = plan().land(ci, cj) {
        return match u {
            Use::Meadow => Land::Meadow,
            Use::Crop => Land::Crop,
            Use::Wood => Land::Wood,
            Use::Pines => Land::Pines,
            Use::Moor => Land::Moor,
            Use::Farm => Land::Farm,
            Use::Beck => Land::Beck,
            _ => Land::Pasture,
        };
    }
    let (cx, cz) = block_center(ci, cj);
    let rug = ruggedness(cx, cz);
    let h = hash(ci, cj, 51) % 100;
    if rug > 0.5 {
        if h < 22 { Land::Pines } else { Land::Moor }
    } else if rug > 0.28 {
        if h < 45 { Land::Pasture } else if h < 62 { Land::Moor } else if h < 82 { Land::Wood } else { Land::Pines }
    } else if h < 34 {
        Land::Pasture
    } else if h < 52 {
        Land::Meadow
    } else if h < 72 {
        Land::Crop
    } else if h < 92 {
        Land::Wood
    } else {
        Land::Farm
    }
}

/// What goes on in a pasture besides sheep.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Pasture {
    Sheep,
    /// Cobs turned out loose.
    Horses,
    /// Men with a running dog: the hare is coursed up the field (and always gets away).
    Coursing,
}

/// `None` if the cell is not a pasture.
pub fn pasture_of(ci: i32, cj: i32) -> Option<Pasture> {
    if ci > 3 || district(ci, cj) != District::Country || land_of(ci, cj) != Land::Pasture {
        return None;
    }
    if plan().land(ci, cj).is_some() {
        // in the designed country the horses and the coursing are on named fields
        return Some(match plan().landmark(ci, cj).map(|l| l.kind) {
            Some(Kind::Horses) => Pasture::Horses,
            Some(Kind::Coursing) => Pasture::Coursing,
            _ => Pasture::Sheep,
        });
    }
    // (horses are heavy to draw: with open country all round the plan, a field in six has them)
    Some(match hash(ci, cj, 61) % 100 {
        0..=15 => Pasture::Horses,
        16..=27 => Pasture::Coursing,
        _ => Pasture::Sheep,
    })
}

/// Town greens with a cob or two tethered on them (the one north of the camp always has).
pub fn green_horses(ci: i32, cj: i32) -> bool {
    cell_kind(ci, cj) == CellKind::Park && (ci, cj) != (2, 2) && ((ci, cj) == (2, 1) || hash(ci, cj, 62) % 100 < 60)
}

/// A cob tethered on the lane verge south of a country cell.
pub fn verge_horse(ci: i32, cj: i32) -> bool {
    ci <= 3 && district(ci, cj) == District::Country && hash(ci, cj, 63) % 100 < 16
}

/// The trees in a field's hedges: (side as the hedges are numbered, metres along it from the
/// middle, height). By hash, so the cell and its distant stand-in agree.
pub fn hedge_trees(ci: i32, cj: i32) -> Vec<(usize, f32, f32)> {
    (0..2 + hash(ci, cj, 54) % 4)
        .map(|k| {
            let hk = hash(ci, cj, 55 + k);
            let t = 6.0 + (hk % 22) as f32;
            ((hk >> 8) as usize % 4, if (hk >> 11) % 2 == 0 { t } else { -t }, 8.0 + (hk >> 12) as f32 % 5.0)
        })
        .collect()
}

/// Which side of a field its gateway is on: 0 north, 1 south, 2 west, 3 east. The beck's fields
/// open north or south only.
pub fn gate_side(ci: i32, cj: i32) -> usize {
    let h = hash(ci, cj, 53);
    let want = if land_of(ci, cj) == Land::Beck { (h % 2) as usize } else { (h % 4) as usize };
    road_side(ci, cj, want)
}

fn country(g: &mut Gen, ci: i32, cj: i32, cx: f32, cz: f32) {
    let rug = ruggedness(cx, cz);
    let h = hash(ci, cj, 51) % 100;
    let land = land_of(ci, cj);
    let ground = match land {
        Land::Pasture | Land::Farm | Land::Beck => T_GRASS,
        Land::Meadow => T_FIELD,
        Land::Crop => T_CROP,
        Land::Wood | Land::Pines => T_GRASS,
        Land::Moor => T_MOOR,
    };
    // the lanes round the block, and the land between them
    let lm = plan().landmark(ci, cj).map(|l| l.kind);
    let bounds = frame_country(g, ci, cj, if rug > 0.5 { T_MOOR } else { T_GRASS });
    // where the plan has left out the road on a side, the field runs on into the next block:
    // `gone` is by side as the hedges are numbered (0 north, 1 south, 2 west, 3 east)
    let rd = sides(ci, cj);
    let gone = [rd[1] == Road::None, rd[3] == Road::None, rd[0] == Road::None, rd[2] == Road::None];
    let reach = |k: usize| if gone[k] { 40.0 } else { 31.0 };
    if land != Land::Beck {
        g.top(&WORLD, ground, cx - reach(2), cz - reach(0), cx + reach(3), cz + reach(1), 0.03);
    }
    if hash(ci, cj, 52) % 3 != 0 && rd[0].drivable() {
        telegraph_poles(g, bounds[0] + 1.6, bounds[1], bounds[3]);
    }
    if verge_horse(ci, cj) && rd[3].drivable() {
        // tethered on the wide verge of the lane along the south side
        let x = cx + (hash(ci, cj, 64) % 40) as f32 - 20.0;
        g.tethered(x, cz + 33.0);
    }

    // field boundary with a gateway on one side
    let f = F::new(cx, cz, 0);
    let kind = if rug > 0.5 { 5 } else if rug > 0.3 && h % 2 == 0 { 5 } else { 4 };
    let e = 31.5;
    let gate_side = gate_side(ci, cj);
    let open = matches!(lm, Some(Kind::Mast | Kind::EngineHouse | Kind::Harbour | Kind::Rail | Kind::Station));
    if (land != Land::Moor || rug < 0.6) && !open {
        for side in 0..4 {
            // the beck runs out through the west and east sides
            if land == Land::Beck && side >= 2 {
                continue;
            }
            if gone[side] {
                continue;
            }
            // a hedge runs on to the block's edge where the field does
            let (lo, hi) = if side < 2 { (if gone[2] { -40.0 } else { -e }, if gone[3] { 40.0 } else { e }) } else { (if gone[0] { -40.0 } else { -e }, if gone[1] { 40.0 } else { e }) };
            let runs: Vec<(f32, f32)> = if side == gate_side { vec![(lo, -3.0), (3.0, hi)] } else { vec![(lo, hi)] };
            for (a, b) in runs {
                match side {
                    0 => g.boundary(&f, kind, a, -e, b, -e, true),
                    1 => g.boundary(&f, kind, a, e, b, e, true),
                    2 => g.boundary(&f, kind, -e, a, -e, b, true),
                    _ => g.boundary(&f, kind, e, a, e, b, true),
                }
            }
        }
        if !gone[gate_side] {
            match gate_side {
                0 => gate(g, &f, -3.0, 3.0, -e),
                1 => gate(g, &f, -3.0, 3.0, e),
                2 => gate(g, &F::new(cx - e, cz + 3.0, 2), 0.0, 6.0, 0.0),
                _ => gate(g, &F::new(cx + e, cz - 3.0, 3), 0.0, 6.0, 0.0),
            }
        }
        // hedgerow trees: where they stand is by hash, so the distant stand-in has them in
        // the same places (`far.rs`)
        if kind == 4 {
            for (side, t, hgt) in hedge_trees(ci, cj) {
                if gone[side] {
                    continue;
                }
                let (x, z) = [(cx + t, cz - e), (cx + t, cz + e), (cx - e, cz + t), (cx + e, cz + t)][side];
                g.tree(x, z, hgt);
            }
        }
        // a field of several blocks is cut by a boundary or two of its own, on no grid
        lanes::inner_bounds(g, ci, cj, kind);
    }

    match land {
        Land::Beck if lm == Some(Kind::Harbour) => water::landing(g, ci, cj),
        Land::Beck => water::beck(g, ci, cj, bounds),
        Land::Pasture if lm == Some(Kind::Fair) => places::fair(g, cx, cz),
        Land::Pasture => match pasture_of(ci, cj).unwrap_or(Pasture::Sheep) {
            Pasture::Sheep => {
                for _ in 0..(3 + g.rng.idx(6)) {
                    let (x, z) = (cx + g.rng.range(-27.0, 27.0), cz + g.rng.range(-27.0, 27.0));
                    sheep(g, x, z);
                }
                if g.rng.chance(0.5) {
                    let (x, z, hgt) = (cx + g.rng.range(-20.0, 20.0), cz + g.rng.range(-20.0, 20.0), g.rng.range(9.0, 13.0));
                    g.tree_kind(x, z, hgt, 0);
                }
            }
            Pasture::Horses => {
                // two to four cobs turned out; the field is kept clear so they can wander
                for k in 0..(2 + g.rng.idx(3)) {
                    let a = k as f32 * 1.7 + g.rng.range(0.0, 1.0);
                    let r = g.rng.range(6.0, 17.0);
                    g.loose_horse(cx + a.cos() * r, cz + a.sin() * r, 9.0);
                }
                // a water trough by the gate side
                let (x, z) = (cx + 24.0, cz + 26.0);
                on_ground(g, x, z, |g| {
                    g.p.col(0x6f757a).cuboid(v3(x, 0.32, z), v3(1.9, 0.62, 0.7));
                    g.p.col(0x2a3b44).cuboid(v3(x, 0.64, z), v3(1.7, 0.02, 0.5));
                    g.c.colliders.push(Collider { min_x: x - 0.95, max_x: x + 0.95, min_z: z - 0.35, max_z: z + 0.35, h: 0.65, los: false });
                });
            }
            Pasture::Coursing => {
                // the slip is near the south hedge; the hare is run north up the field
                let x = cx + g.rng.range(-6.0, 6.0);
                g.c.coursing.push(CourseSpot { x, z: cz + 24.0, yaw: PI, len: 54.0, half: 24.0 });
                // the men stand still, so they are solid
                for (dx, dz) in crate::animals::COURSE_MEN {
                    let (mx, mz) = (x + dx, cz + 24.0 + dz);
                    g.c.colliders.push(Collider { min_x: mx - 0.3, max_x: mx + 0.3, min_z: mz - 0.3, max_z: mz + 0.3, h: ground_y(mx, mz) + 1.8, los: false });
                }
            }
        },
        Land::Meadow => {
            // round bales
            for _ in 0..(2 + g.rng.idx(5)) {
                let (x, z, yaw) = (cx + g.rng.range(-26.0, 26.0), cz + g.rng.range(-26.0, 26.0), g.rng.range(0.0, PI));
                on_ground(g, x, z, |g| {
                    g.model0(PropModel::RoundBaleHay, x, z, yaw);
                    g.c.colliders.push(Collider { min_x: x - 0.7, max_x: x + 0.7, min_z: z - 0.7, max_z: z + 0.7, h: 1.25, los: false });
                });
            }
        }
        Land::Crop => {}
        Land::Wood | Land::Pines => {
            let n = if land == Land::Pines { 34 } else { 26 };
            for k in 0..n {
                // jittered grid so trunks keep their distance
                let (gx, gz) = ((k % 6) as f32, (k / 6) as f32);
                let (x, z) = (cx - 26.0 + gx * 10.4 + g.rng.range(-3.5, 3.5), cz - 26.0 + gz * 9.4 + g.rng.range(-3.5, 3.5));
                if (z - cz).abs() > 28.5 || (x - cx).abs() > 28.5 {
                    continue;
                }
                if land == Land::Pines {
                    let hgt = g.rng.range(11.0, 16.0);
                    g.tree_kind(x, z, hgt, 3);
                } else {
                    let (hgt, kd) = (g.rng.range(7.0, 14.0), [0, 0, 1, 1, 2][g.rng.idx(5)]);
                    g.tree_kind(x, z, if kd == 2 { hgt * 0.45 } else { hgt }, kd);
                }
            }
            // the wood runs on over a road the plan has left out
            for (k, off) in [(0usize, (0.0f32, -35.5f32)), (1, (0.0, 35.5)), (2, (-35.5, 0.0)), (3, (35.5, 0.0))] {
                if !gone[k] {
                    continue;
                }
                for q in 0..6 {
                    let hk = hash(ci * 4 + k as i32, cj, 360 + q);
                    let (t, o) = (-33.0 + q as f32 * 13.0 + (hk % 7) as f32, (hk >> 8) as f32 % 7.0 - 3.5);
                    let (x, z) = if k < 2 { (cx + t, cz + off.1 + o) } else { (cx + off.0 + o, cz + t) };
                    let hgt = 9.0 + (hk >> 16) as f32 % 6.0;
                    g.tree_kind(x, z, hgt, if land == Land::Pines { 3 } else { (hk >> 4) as usize % 2 });
                }
            }
            if g.rng.chance(0.4) {
                g.c.pickups.push((cx + g.rng.range(-8.0, 8.0), cz + g.rng.range(-8.0, 8.0)));
            }
        }
        Land::Moor => {
            for _ in 0..(3 + g.rng.idx(5)) {
                // gritstone boulders
                let (x, z, s) = (cx + g.rng.range(-34.0, 34.0), cz + g.rng.range(-34.0, 34.0), g.rng.range(0.5, 1.6));
                if (x - cx).abs() > 33.0 || (z - cz).abs() > 33.0 || (lm.is_some() && (x - cx).abs() < 14.0 && (z - cz).abs() < 22.0) {
                    continue;
                }
                on_ground(g, x, z, |g| {
                    g.p.solid.ball(v3(x, s * 0.25, z), v3(s, s * 0.6, s * 0.8), 6, 4, pal_uv(0x6e6a60));
                    g.c.colliders.push(Collider { min_x: x - s * 0.7, max_x: x + s * 0.7, min_z: z - s * 0.6, max_z: z + s * 0.6, h: s * 0.8, los: false });
                });
            }
            for _ in 0..g.rng.idx(3) {
                let (x, z) = (cx + g.rng.range(-27.0, 27.0), cz + g.rng.range(-27.0, 27.0));
                sheep(g, x, z);
            }
            if g.rng.chance(0.35) && lm.is_none() {
                let (x, z, hgt) = (cx + g.rng.range(-20.0, 20.0), cz + g.rng.range(-20.0, 20.0), g.rng.range(3.0, 4.5));
                g.tree_kind(x, z, hgt, 2);
            }
            if let Some(k) = lm {
                places::moor_top(g, k, cx, cz);
            }
        }
        Land::Farm => {
            g.top(&WORLD, T_CONCRETE, cx - 20.0, cz - 22.0, cx + 22.0, cz + 6.0, 0.06);
            g.terrace_row(&F::new(cx - 18.0, cz - 20.0, 1), 2, 0.0);
            g.shed(&F::new(cx - 2.0, cz - 20.0, 0), 2, 14.0);
            for k in 0..5 {
                let (x, z) = (cx + 16.0 + (k % 2) as f32 * 1.4, cz + 1.0 - k as f32 * 1.3);
                on_ground(g, x, z, |g| {
                    g.model0(PropModel::RoundBale, x, z, 0.0);
                });
            }
            g.c.colliders.push(Collider { min_x: cx + 15.0, max_x: cx + 18.4, min_z: cz - 5.0, max_z: cz + 1.8, h: ground_y(cx + 16.5, cz - 1.5) + 1.3, los: false });
            g.c.parked.push((cx + 6.0, cz + 2.0, PI / 2.0));
            for _ in 0..4 {
                let (x, z) = (cx + g.rng.range(-26.0, 26.0), cz + g.rng.range(12.0, 27.0));
                sheep(g, x, z);
            }
            g.c.pickups.push((cx + 2.0, cz - 2.0));
        }
    }
    match lm {
        Some(Kind::Viaduct) => places::viaduct(g, ci, cj),
        Some(Kind::Rail) => rail::track_cell(g, ci, cj),
        Some(Kind::Station) => rail::station(g, ci, cj, &plan().landmark(ci, cj).unwrap().name),
        _ => {}
    }
    // the farm's name at its gate
    if land == Land::Farm {
        if let Some(l) = plan().landmarks.iter().find(|l| l.kind == Kind::Farm && (l.ci, l.cj) == (ci, cj)) {
            let (f, x, z) = match gate_side {
                0 => (F::new(cx, cz, 0), 7.0, -32.6),
                1 => (F::new(cx, cz, 1), 7.0, -32.6),
                2 => (F::new(cx, cz, 2), 7.0, -32.6),
                _ => (F::new(cx, cz, 3), 7.0, -32.6),
            };
            g.name_board(&f, &l.name, x, z, 0xf2efe2, 0x1c1c1e);
        }
    }
}

fn new_gen(ci: i32, cj: i32, kind: CellKind) -> Gen {
    Gen { p: Parts::default(), c: Cell { horses: vec![], coursing: vec![], props: vec![], colliders: vec![], parked: vec![], pickups: vec![], kind, obbs: vec![] }, rng: Rng(hash(ci, cj, 1)), ci, cj, lift: 0.0, trees: vec![] }
}

pub fn gen_cell(ci: i32, cj: i32) -> (Cell, Parts) {
    graph::gen_tile(ci, cj)
}

fn gen_beach(g: &mut Gen, ci: i32, cj: i32, cz: f32) {
    let z0 = road_z(cj);
    if !crate::roads::on() {
        g.top(&WORLD, T_TARMAC, 160.0, z0, 168.0, z0 + 80.0, 0.0);
    }
    g.markings(ci, cj, false);
    // promenade
    g.gwall(&WORLD, T_CONCRETE, (BEACH0, z0 + 80.0), (BEACH0, z0), -0.3, PAVE_Y);
    g.gwall(&WORLD, T_CONCRETE, (168.0, z0), (168.0, z0 + 80.0), -0.05, PAVE_Y);
    g.top(&WORLD, T_PAVE, 168.0, z0, BEACH0, z0 + 80.0, PAVE_Y);
    // sea wall railings with gaps for the steps down to the sand
    let pier = plan().landmark(ci, cj).map_or(false, |l| l.kind == Kind::Pier);
    let runs: &[(f32, f32)] = if pier { &[(0.0, 17.0), (23.0, 33.0), (47.0, 57.0), (63.0, 80.0)] } else { &[(0.0, 17.0), (23.0, 57.0), (63.0, 80.0)] };
    for (a, b) in runs {
        g.railing(&WORLD, (BEACH0 - 0.3, z0 + a), (BEACH0 - 0.3, z0 + b), 1.1, true);
    }
    for k in [10.0f32, 40.0, 70.0] {
        g.lamp(170.0, z0 + k);
    }
    // seafront shelter
    if hash(ci, cj, 36) % 2 == 0 && !pier {
        let f = F::new(188.0, cz - 6.0, 3);
        g.cbox(&f, 0x1c3a34, 0.0, 0.0, 5.0, 0.12, 0.1, 2.4);
        g.cbox(&f, 0x1c3a34, -0.3, -1.4, 5.3, 1.4, 2.4, 2.55);
        g.cbox(&f, 0x6b5236, 0.2, -0.6, 4.8, -0.12, 0.5, 0.58);
        g.cbox(&f, 0x6b5236, 0.2, 0.12, 4.8, 0.6, 0.5, 0.58);
        for e in [0.0f32, 4.9] {
            g.cbox(&f, 0x1c3a34, e, -1.2, e + 0.1, 1.2, 0.1, 2.4);
        }
        g.coll(&f, 0.0, -0.7, 5.0, 0.7, 2.5, false);
    }
    for k in [28.0f32, 52.0] {
        g.prop(PropKind::Bench, 192.5, z0 + k, PI / 2.0, 0x4a3a2a);
    }
    g.prop(PropKind::Bin, 180.5, z0 + 40.0, 0.0, 0x33363a);
    // windbreaks and towels on the sand
    let ucols = [0xd8322e, 0x2f5fa8, 0xf2d23c, 0xf08a2a, 0x3aa06a, 0xf2f2ee];
    for _ in 0..4 {
        let (x, z) = (g.rng.range(203.0, 244.0), cz + g.rng.range(-38.0, 38.0));
        let c = ucols[g.rng.idx(6)];
        g.prop(PropKind::Windbreak, x, z, 0.0, c);
        let c2 = ucols[g.rng.idx(6)];
        let (ox, oz) = (g.rng.range(-1.5, 1.5), g.rng.range(-1.5, 1.5));
        g.p.col(c2).cuboid(v3(x + ox, 0.03, z + oz), v3(1.0, 0.04, 2.0));
    }
    // a row of beach huts
    if hash(ci, cj, 31) % 3 == 0 {
        let hc = [0xe8c9c2, 0xbfd3dc, 0xf2e6b0, 0xb8d8b8, 0xf2f2ee];
        for k in 0..6 {
            let z = cz - 8.0 + k as f32 * 2.7;
            let c = hc[g.rng.idx(5)];
            g.p.col(c).cuboid(v3(199.4, 1.2, z), v3(2.6, 2.2, 2.3));
            g.p.col(0xf4f2ea).cuboid(v3(200.72, 1.0, z), v3(0.04, 1.7, 0.8));
            let m = tr(199.4, 2.3, z) * Matrix4::new_nonuniform_scaling(&v3(2.0, 1.0, 1.75)) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
            g.p.col(0x4a4c50).prism(&m, 1.0, 0.0, 0.9, 4, true);
        }
        g.c.colliders.push(Collider { min_x: 198.1, max_x: 200.7, min_z: cz - 9.2, max_z: cz + 6.7, h: 3.2, los: true });
        g.c.pickups.push((204.0, cz));
    }
    // timber groynes running into the sea
    if hash(ci, cj, 35) % 2 == 0 {
        let z = cz + 26.0;
        let mut x = 224.0;
        while x < 284.0 {
            let h = 1.3 - (x - 224.0) * 0.004;
            g.p.col(0x3d3228).prism(&tr(x, ground_y(x, z) - 0.3, z), 0.18, 0.16, h + 0.3, 6, true);
            x += 1.4;
        }
        g.p.col(0x4a3d30).cuboid(v3(254.0, 0.45, z + 0.2), v3(60.0, 0.5, 0.1));
        g.c.colliders.push(Collider { min_x: 224.0, max_x: 262.0, min_z: z - 0.2, max_z: z + 0.3, h: 1.0, los: false });
    }
    if hash(ci, cj, 32) % 2 == 0 {
        g.c.pickups.push((183.0, cz + 2.0));
    }
    if pier {
        places::pier(g, cz);
    }
    if water::outfall_at(cj) {
        water::outfall(g, cz);
    }
    // a pier every so often on the procedural coast
    if hash(ci, cj, 33) % 5 == 0 && !crate::plan::inside(ci, cj) {
        let z = cz - 20.0;
        g.p.col(0x6b5a44).cuboid(v3(287.0, 0.35, z), v3(50.0, 0.3, 5.0));
        let mut x = 266.0;
        while x <= 308.0 {
            for s in [-1.0f32, 1.0] {
                g.p.col(0x3d3228).prism(&tr(x, -3.0, z + s * 2.2), 0.22, 0.22, 3.2, 6, false);
                g.p.col(0xf0f0ec).cuboid(v3(x, 1.0, z + s * 2.45), v3(0.08, 1.1, 0.08));
            }
            x += 6.0;
        }
        for s in [-1.0f32, 1.0] {
            g.p.col(0xf0f0ec).cuboid(v3(287.0, 1.55, z + s * 2.45), v3(50.0, 0.07, 0.07));
        }
    }
}

#[cfg(test)]
mod horse_tree_tests {
    use super::*;
    /// No horse is placed inside a tree (trees are the 0.6 m square colliders with no sight block).
    #[test]
    fn horses_stand_clear_of_trees() {
        for ci in -24..8 {
            for cj in -22..18 {
                let (c, _) = gen_cell(ci, cj);
                for h in &c.horses {
                    for t in c.colliders.iter().filter(|t| !t.los && (t.max_x - t.min_x - 0.6).abs() < 1e-3 && (t.max_z - t.min_z - 0.6).abs() < 1e-3) {
                        let (tx, tz) = ((t.min_x + t.max_x) * 0.5, (t.min_z + t.max_z) * 0.5);
                        assert!((h.x - tx).hypot(h.z - tz) > 2.0, "horse at {:.1},{:.1} in a tree in cell {ci},{cj}", h.x, h.z);
                    }
                }
            }
        }
    }
}
