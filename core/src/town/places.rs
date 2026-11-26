//! Builders for the landmarks the plan places (`core/map/landmarks.txt`): the church, the market
//! place, the bus station, Hartwell's scrapyard, the football ground, allotments, the cemetery,
//! the school and its field, pubs and parades, the beck with its bridges, the pier,
//! the mast, trig points and the ruined engine house on the moors, and the horse-fair field.
//!
//! Town landmarks are built in a frame centred on their block with the front at local -z
//! (`F::new(cx, cz, rot)`), inside the pavement the block already has (`frame_town`).
use super::*;
use crate::plan::Landmark;

/// A frame at a point of another frame, facing the same way.
pub(super) fn sub(c: &F, x: f32, z: f32) -> F {
    let (a, b) = c.p(x, z);
    F { ox: a, oz: b, ..*c }
}

/// 5 x 7 letters, digits and marks for sign-writing (the same letters `tex.rs` paints on shop fronts).
fn glyph(ch: char) -> Option<[u8; 7]> {
    crate::tex::glyph_rows(ch)
}

impl Gen {
    /// Pane of glass (or anything glossy) as a thin box, in the lifted frame.
    pub(super) fn glass(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.gloss(hex).cuboid(v3((a + c) / 2.0, (y0 + y1) / 2.0, (b + d) / 2.0), v3(c - a, y1 - y0, d - b));
    }

    /// Textured block: four walls and a top, in the lifted frame.
    pub(super) fn tblock(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        self.boxw(f, t, x0, z0, x1, z1, y0, y1);
        self.slab(f, t, x0, z0, x1, z1, y1);
    }

    /// A round shaft standing at (x, z) in the lifted frame, faced with a tiling texture: `sec`
    /// is (height, radius) from the foot up, so it may taper.
    pub(super) fn shaft(&mut self, t: usize, x: f32, z: f32, sec: &[(f32, f32)], sides: usize) {
        let (tu, tv) = tile_m(t);
        let g = self.p.tex(t);
        for w in sec.windows(2) {
            let ((y0, r0), (y1, r1)) = (w[0], w[1]);
            let lean = (r0 - r1) / (y1 - y0).max(1e-3);
            let circ = TAU * (r0 + r1) * 0.5;
            for i in 0..sides {
                let (a0, a1) = (i as f32 / sides as f32 * TAU, (i + 1) as f32 / sides as f32 * TAU);
                let p = |a: f32, r: f32, y: f32| v3(x + a.sin() * r, y, z + a.cos() * r);
                let n = |a: f32| v3(a.sin(), lean, a.cos()).normalize();
                let (u0, u1) = (circ * i as f32 / sides as f32 / tu, circ * (i + 1) as f32 / sides as f32 / tu);
                g.quad_n([p(a0, r0, y0), p(a1, r0, y0), p(a1, r1, y1), p(a0, r1, y1)], [(u0, -y0 / tv), (u1, -y0 / tv), (u1, -y1 / tv), (u0, -y1 / tv)], [n(a0), n(a1), n(a1), n(a0)]);
            }
        }
    }

    /// A heap tipped at (x, z) in the lifted frame: a rough dome `rx` by `rz` across and `h`
    /// high, its foot sunk a metre to meet the ground round it, faced with a tiling texture laid
    /// flat over it (as the ground is) so that it runs on into whatever it is tipped on.
    pub(super) fn heap(&mut self, t: usize, x: f32, z: f32, rx: f32, rz: f32, h: f32, seed: u32) {
        let (tu, tv) = tile_m(t);
        const SIDES: usize = 14;
        const RINGS: usize = 6;
        // each spoke a little longer or shorter, so the heap is not a turned bowl
        let jit: Vec<f32> = (0..SIDES).map(|i| 0.82 + (hash(i as i32, seed as i32, 917) % 100) as f32 * 0.0036).collect();
        let at = |i: usize, j: usize| -> (V3, V3) {
            let a = (i % SIDES) as f32 / SIDES as f32 * TAU;
            let e = j as f32 / RINGS as f32 * PI * 0.5;
            let s = if j == 0 { 1.12 } else { jit[i % SIDES] + (1.0 - jit[i % SIDES]) * (j as f32 / RINGS as f32) };
            let (px, pz) = (a.sin() * e.cos() * rx * s, a.cos() * e.cos() * rz * s);
            let y = if j == 0 { -1.0 } else { e.sin() * h - 0.3 };
            let n = v3(px / (rx * rx), (y + 0.3).max(0.0) / (h * h) + 0.02, pz / (rz * rz)).normalize();
            (v3(x + px, y, z + pz), n)
        };
        let g = self.p.tex(t);
        for j in 0..RINGS {
            for i in 0..SIDES {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                g.quad_n(q.map(|k| k.0), q.map(|k| (k.0.x / tu, k.0.z / tv)), q.map(|k| k.1));
            }
        }
    }

    /// Painted line on the ground from a to b (frame coordinates), `w` wide.
    pub(super) fn gline(&mut self, f: &F, hex: u32, a: (f32, f32), b: (f32, f32), w: f32, y: f32) {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dz).max(1e-3);
        let (nx, nz) = (-dz / l * w * 0.5, dx / l * w * 0.5);
        let lift = self.lift;
        let n = (l / 6.0).ceil().max(1.0) as usize;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (p, q) = ((a.0 + dx * s0, a.1 + dz * s0), (a.0 + dx * s1, a.1 + dz * s1));
            let v = |x: f32, z: f32| {
                let (wx, wz) = f.p(x, z);
                v3(wx, ground_y(wx, wz) + y - lift, wz)
            };
            self.p.col(hex).quad2([v(p.0 - nx, p.1 - nz), v(q.0 - nx, q.1 - nz), v(q.0 + nx, q.1 + nz), v(p.0 + nx, p.1 + nz)], [(0.0, 0.0); 4]);
        }
    }

    /// Rectangle outline painted on the ground.
    pub(super) fn gbox_lines(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, w: f32, y: f32) {
        self.gline(f, hex, (x0, z0), (x1, z0), w, y);
        self.gline(f, hex, (x0, z1), (x1, z1), w, y);
        self.gline(f, hex, (x0, z0), (x0, z1), w, y);
        self.gline(f, hex, (x1, z0), (x1, z1), w, y);
    }

    /// Fence or wall seen from both sides, following the ground, `h` high.
    pub(super) fn fence_run(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h: f32) {
        self.gwall(f, t, a, b, 0.0, h);
        self.gwall(f, t, b, a, 0.0, h);
        let w = 0.12;
        self.gcoll(f, a.0.min(b.0) - w, a.1.min(b.1) - w, a.0.max(b.0) + w, a.1.max(b.1) + w, h, h > 1.6);
    }

    /// Sign-writing: capitals `px` metres to the pixel, centred on local x = `xc`, on a plane at
    /// local z facing the front (-z), in the lifted frame.
    pub(super) fn sign(&mut self, f: &F, text: &str, xc: f32, y: f32, z: f32, px: f32, hex: u32) {
        let n = text.chars().count() as f32;
        let w = n * 6.0 * px - px;
        // a viewer in front reads from local +x to -x
        let mut x = xc + w / 2.0;
        for ch in text.chars() {
            if let Some(rows) = glyph(ch) {
                for (r, bits) in rows.iter().enumerate() {
                    let mut col = 0;
                    while col < 5 {
                        if bits & (0x10 >> col) == 0 {
                            col += 1;
                            continue;
                        }
                        let start = col;
                        while col < 5 && bits & (0x10 >> col) != 0 {
                            col += 1;
                        }
                        let (xa, xb) = (x - start as f32 * px, x - col as f32 * px);
                        let (ya, yb) = (y + (6 - r) as f32 * px, y + (7 - r) as f32 * px);
                        self.p.col(hex).quad2([f.v(xa, ya, z), f.v(xb, ya, z), f.v(xb, yb, z), f.v(xa, yb, z)], [(0.0, 0.0); 4]);
                    }
                }
            }
            x -= 6.0 * px;
        }
    }

    /// A board with a name on it on two posts, standing on the ground at local (x, z) facing the front.
    pub(super) fn name_board(&mut self, f: &F, text: &str, x: f32, z: f32, back: u32, ink: u32) {
        let px = 0.075;
        let w = (text.chars().count() as f32 * 6.0 * px + 0.5).max(1.6);
        let (wx, wz) = f.p(x, z);
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0x3a3d40, x + s * (w / 2.0 - 0.1) - 0.05, z - 0.05, x + s * (w / 2.0 - 0.1) + 0.05, z + 0.05, 0.0, 2.2);
            }
            g.cbox(f, back, x - w / 2.0, z - 0.04, x + w / 2.0, z + 0.04, 1.3, 2.3);
            g.sign(f, text, x, 1.55, z - 0.05, px, ink);
        });
        self.gcoll(f, x - w / 2.0, z - 0.1, x + w / 2.0, z + 0.1, 2.3, false);
    }

    /// One of the shipped models as fixed scenery: every part appended at its pivot.
    pub(super) fn scenery(&mut self, tex: usize, parts: &[crate::meshgen::Model], x: f32, z: f32, yaw: f32) {
        let gy = ground_y(x, z) - self.lift;
        let m = tr(x, gy, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        for part in parts {
            self.p.tex(tex).append(&part.geo, &(m * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
        }
    }

    /// A tall steel column with a rack of floodlights, on the ground at a world point.
    fn floodlight(&mut self, x: f32, z: f32, h: f32, aim: f32) {
        on_ground(self, x, z, |g| {
            g.p.col(0x6a6f74).prism(&tr(x, 0.0, z), 0.32, 0.16, h, 8, false);
            let m = tr(x, h, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), aim).to_homogeneous();
            g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(x, h, z), dir: m.transform_vector(&v3(0.0, -1.0, 0.7)).normalize(), color: 0xf4f6ff, power: 2.5 });
            g.p.col(0x3c4044).cuboid_m(&(m * tr(0.0, 0.2, 0.0)), v3(3.4, 2.2, 0.25), (1.0, 1.0, 1.0));
            for r in 0..2 {
                for k in 0..4 {
                    g.p.lamp(0xfff2d0).cuboid_m(&(m * tr(-1.2 + k as f32 * 0.8, -0.3 + r as f32 * 0.95, 0.16)), v3(0.6, 0.6, 0.1), (1.0, 1.0, 1.0));
                }
            }
            g.c.colliders.push(Collider { min_x: x - 0.35, max_x: x + 0.35, min_z: z - 0.35, max_z: z + 0.35, h, los: false });
        });
    }
}

/// Builds the landmark that has taken a town block.
/// Builds a landmark in its frame `c`: origin at the middle of its 64 m site, its front at local
/// z = -32 (a lattice-square frame or one at any angle).
pub(super) fn build(g: &mut Gen, lm: &Landmark, c: &F) {
    let c = *c;
    match lm.kind {
        Kind::Church => church(g, &c),
        Kind::Market => market(g, &c),
        Kind::BusStation => bus_station(g, &c),
        Kind::Scrapyard => scrapyard(g, &c),
        Kind::Football => football(g, &c),
        Kind::Allotments => allotments(g, &c),
        Kind::Cemetery => cemetery(g, &c),
        Kind::School => school(g, &c),
        Kind::Field => field(g, &c),
        Kind::Pub => pub_cell(g, &c),
        Kind::PostOffice => {
            centre_block(g, &c, Some(F_SHOP_NEWS));
            // the pillar box and a red board over the door
            let (x, z) = c.p(-19.5, -31.0);
            g.prop(PropKind::Postbox, x, z, 0.0, 0xc01c1c);
            let (wx, wz) = c.p(-21.0, -28.5);
            let base = g.level(&sub(&c, -24.0, -28.5), 0.0, 0.0, 48.0, 10.0);
            let _ = (wx, wz);
            g.lifted(base, |g| {
                g.cbox(&c, 0xb01c1c, -24.0, -28.75, -18.0, -28.56, 2.75, 3.45);
                g.sign(&c, "POST OFFICE", -21.0, 2.92, -28.78, 0.07, 0xf2efe2);
            });
        }
        Kind::Chippy => centre_block(g, &c, Some(F_SHOP_CHIPPY)),
        Kind::Shops => shops(g, &c),
        _ => {}
    }
    // its name, where the builder has not written it up itself
    match lm.kind {
        Kind::Pub => {
            // the fascia over the door and windows of the house
            let p = sub(&c, -27.0, -28.0);
            let base = g.level(&p, 0.0, 0.0, 12.0, 10.0);
            g.lifted(base, |g| {
                g.cbox(&p, 0x14201a, 0.4, -0.07, 11.6, 0.0, 3.02, 3.56);
                g.cbox(&p, 0xd9b55a, 0.4, -0.08, 11.6, -0.07, 3.02, 3.05);
                g.cbox(&p, 0xd9b55a, 0.4, -0.08, 11.6, -0.07, 3.53, 3.56);
                let px = (10.6 / (lm.name.chars().count() as f32 * 6.0)).min(0.062);
                g.sign(&p, &lm.name, 6.0, 3.29 - 3.5 * px, -0.09, px, 0xd9b55a);
            });
        }
        Kind::Market | Kind::Chippy | Kind::Shops => {
            let x = if lm.kind == Kind::Market { 16.0 } else { -6.0 };
            g.name_board(&c, &lm.name, x, -30.7, 0x1f3a2c, 0xe8d9a0);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------------------------
// Town
// ---------------------------------------------------------------------------------------------

fn gravestone(g: &mut Gen, f: &F, x: f32, z: f32) {
    let (wx, wz) = f.p(x, z);
    let style = g.rng.idx(7);
    let col = [0x8a8780, 0x6f6c66, 0xa39a84, 0xc9c7c0, 0x2b2c2e, 0x7d7a70][g.rng.idx(6)];
    let (h, lean) = (g.rng.range(0.7, 1.25), g.rng.range(-0.07, 0.07));
    on_ground(g, wx, wz, |g| {
        let m = tr(wx, 0.0, wz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), f.yaw()).to_homogeneous() * UnitQuaternion::from_euler_angles(lean, 0.0, 0.0).to_homogeneous();
        match style {
            0 => {
                // cross on a plinth
                g.p.col(col).cuboid_m(&(m * tr(0.0, 0.15, 0.0)), v3(0.6, 0.3, 0.4), (1.0, 1.0, 1.0));
                g.p.col(col).cuboid_m(&(m * tr(0.0, 0.3 + h * 0.6, 0.0)), v3(0.16, h * 1.2, 0.14), (1.0, 1.0, 1.0));
                g.p.col(col).cuboid_m(&(m * tr(0.0, 0.3 + h * 0.85, 0.0)), v3(0.6, 0.15, 0.14), (1.0, 1.0, 1.0));
            }
            1 => {
                // obelisk
                g.p.col(col).cuboid_m(&(m * tr(0.0, 0.2, 0.0)), v3(0.7, 0.4, 0.7), (1.0, 1.0, 1.0));
                g.p.col(col).prism(&(m * tr(0.0, 0.4, 0.0) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()), 0.3, 0.1, h * 1.7, 4, true);
            }
            _ => {
                // headstone, some with a kerbed plot
                g.p.col(col).cuboid_m(&(m * tr(0.0, h / 2.0, 0.0)), v3(0.62, h, 0.12), (1.0, 1.0, 1.0));
                if style == 2 {
                    g.p.col(col).cuboid_m(&(m * tr(0.0, h, 0.0)), v3(0.4, 0.16, 0.12), (1.0, 1.0, 1.0));
                }
                if style >= 5 {
                    g.p.col(0x77746c).cuboid_m(&(m * tr(0.0, 0.08, 0.95)), v3(0.7, 0.16, 1.8), (1.0, 1.0, 1.0));
                }
            }
        }
        if g.rng.chance(0.18) {
            let fc = [0xd8322e, 0xf2d23c, 0xf2f2ee, 0xe88ab0][g.rng.idx(4)];
            g.p.col(fc).cuboid_m(&(m * tr(0.12, 0.14, 0.22)), v3(0.22, 0.2, 0.2), (1.0, 1.0, 1.0));
        }
        g.c.colliders.push(Collider { min_x: wx - 0.3, max_x: wx + 0.3, min_z: wz - 0.3, max_z: wz + 0.3, h: h.min(1.0), los: false });
    });
}

/// Rows of graves over a rectangle of a frame, a few plots left empty.
fn graves(g: &mut Gen, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, keep: f32) {
    let mut z = z0;
    while z <= z1 {
        let mut x = x0;
        while x <= x1 {
            if g.rng.chance(keep) {
                let (jx, jz) = (g.rng.range(-0.25, 0.25), g.rng.range(-0.2, 0.2));
                gravestone(g, f, x + jx, z + jz);
            }
            x += 2.3;
        }
        z += 3.4;
    }
}

fn church(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.0, -30.0, 30.0, 30.0, 0.12);
    // the churchyard wall, with a gateway on the front
    for (a, b) in [((-29.5, -29.5), (-2.2, -29.5)), ((2.2, -29.5), (29.5, -29.5)), ((-29.5, 29.5), (29.5, 29.5))] {
        g.boundary(c, 5, a.0, a.1, b.0, a.1, true);
    }
    for x in [-29.5f32, 29.5] {
        g.boundary(c, 5, x, -29.5, x, 29.5, true);
    }
    g.top(c, T_PAVE, -1.3, -30.0, 1.3, -5.0, 0.14);
    g.top(c, T_PAVE, -1.3, -6.2, 4.0, -5.0, 0.14);
    let base = g.level(c, -14.0, -5.0, 22.0, 10.0);
    g.lifted(base, |g| {
        // nave, chancel to the (local) east, tower to the west
        g.boxw(c, T_STONE, -8.0, -2.0, 16.0, 10.0, 0.0, 8.0);
        g.gable_roof(c, T_SLATE, T_STONE, -8.0, -2.0, 16.0, 10.0, 8.0, 5.2, 0.3);
        g.boxw(c, T_STONE, 16.0, 0.5, 22.0, 7.5, 0.0, 6.0);
        g.gable_roof(c, T_SLATE, T_STONE, 16.0, 0.5, 22.0, 7.5, 6.0, 3.6, 0.2);
        g.boxw(c, T_STONE, -14.0, 1.0, -8.0, 7.0, 0.0, 19.0);
        g.slab(c, T_FELT, -14.0, 1.0, -8.0, 7.0, 18.6);
        g.cbox(c, 0x77736a, -14.2, 0.8, -7.8, 7.2, 12.0, 12.25);
        // battlements
        for k in 0..4 {
            let t = -13.6 + k as f32 * 1.73;
            g.cbox(c, 0x7d796f, t, 0.75, t + 0.95, 1.2, 19.0, 19.8);
            g.cbox(c, 0x7d796f, t, 6.8, t + 0.95, 7.25, 19.0, 19.8);
            let u = 1.4 + k as f32 * 1.73;
            g.cbox(c, 0x7d796f, -14.25, u, -13.8, u + 0.95, 19.0, 19.8);
            g.cbox(c, 0x7d796f, -8.2, u, -7.75, u + 0.95, 19.0, 19.8);
        }
        // belfry louvres on each face, the clock to the front, a short lead spire
        g.cbox(c, 0x23221f, -11.8, 0.94, -10.2, 1.0, 14.2, 17.2);
        g.cbox(c, 0x23221f, -11.8, 7.0, -10.2, 7.06, 14.2, 17.2);
        g.cbox(c, 0x23221f, -14.06, 3.2, -14.0, 4.8, 14.2, 17.2);
        g.cbox(c, 0x23221f, -8.0, 3.2, -7.94, 4.8, 14.2, 17.2);
        g.cbox(c, 0xe6e1d0, -11.9, 0.9, -10.1, 0.97, 9.4, 11.2);
        g.cbox(c, 0x1c1a18, -11.06, 0.86, -10.94, 0.93, 10.25, 11.0);
        g.cbox(c, 0x1c1a18, -11.5, 0.86, -10.95, 0.93, 10.22, 10.34);
        let (sx, sz) = c.p(-11.0, 4.0);
        let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        g.p.col(0x56606a).prism(&(tr(sx, 18.6, sz) * quarter), 3.4, 0.06, 11.0, 4, false);
        g.p.col(0xc9a23a).prism(&tr(sx, 29.4, sz), 0.03, 0.03, 1.5, 4, false);
        g.p.col(0xc9a23a).cuboid(v3(sx, 30.6, sz), v3(0.7, 0.08, 0.08));
        // porch and door
        g.boxw(c, T_STONE, 1.0, -5.0, 5.0, -2.0, 0.0, 3.0);
        g.gable_roof(c, T_SLATE, T_STONE, 1.0, -5.0, 5.0, -2.0, 3.0, 1.5, 0.15);
        g.cbox(c, 0x3a2618, 2.1, -5.07, 3.9, -5.0, 0.0, 2.4);
        g.cbox(c, 0x8f8a7c, 1.9, -5.05, 4.1, -4.98, 2.4, 2.62);
        // lancet windows down both sides and the east window
        for k in 0..6 {
            let x = -6.2 + k as f32 * 4.0;
            for (z0, z1) in [(-2.07, -2.0), (10.0, 10.07)] {
                if z0 < 0.0 && (0.5..5.5).contains(&x) {
                    continue;
                }
                g.cbox(c, 0x9a9485, x - 0.7, z0 - 0.02, x + 0.7, z1 + 0.02, 2.3, 2.5);
                g.glass(c, 0x1b2540, x - 0.55, z0, x + 0.55, z1, 2.5, 5.9);
                g.cbox(c, 0x9a9485, x - 0.06, z0 - 0.01, x + 0.06, z1 + 0.01, 2.5, 5.9);
                g.glass(c, 0x1b2540, x - 0.3, z0, x + 0.3, z1, 5.9, 6.5);
            }
        }
        g.glass(c, 0x2a2f52, 22.0, 2.6, 22.07, 5.4, 2.0, 5.2);
        g.cbox(c, 0x9a9485, 22.0, 3.93, 22.09, 4.07, 2.0, 5.2);
        g.coll(c, -8.0, -2.0, 16.0, 10.0, 13.0, true);
        g.coll(c, 16.0, 0.5, 22.0, 7.5, 9.0, true);
        g.coll(c, -14.0, 1.0, -8.0, 7.0, 19.0, true);
        g.coll(c, 1.0, -5.0, 5.0, -2.0, 4.0, true);
    });
    // the graveyard, old yews, a seat by the path
    graves(g, c, -26.0, -25.0, -4.0, -8.0, 0.7);
    graves(g, c, 7.0, -25.0, 26.0, -8.0, 0.62);
    graves(g, c, -26.0, 14.0, 26.0, 26.0, 0.55);
    for (x, z, h) in [(-24.0, 22.0, 8.5), (25.0, 9.0, 7.5), (-21.0, -4.0, 7.0), (24.0, -27.0, 9.0)] {
        let (wx, wz) = c.p(x, z);
        g.tree_kind(wx, wz, h, 3);
    }
    let (wx, wz) = c.p(-22.0, 11.0);
    g.tree_kind(wx, wz, 12.0, 0);
    let (bx, bz) = c.p(2.6, -15.0);
    g.prop(PropKind::Bench, bx, bz, c.heading() + PI / 2.0, 0x4a3a2a);
    g.name_board(c, "St Hilda's Church", 6.0, -28.6, 0x1f3a2c, 0xe8d9a0);
}

pub(super) fn stall(g: &mut Gen, c: &F, x: f32, z: f32, col: u32) {
    let (wx, wz) = c.p(x, z);
    let goods = [0xd8762a, 0x6aa84f, 0xc8281e, 0xf2d23c, 0x8a5a2b, 0xdedede, 0x2f5fa8];
    on_ground(g, wx, wz, |g| {
        g.cbox(c, 0x7a5a3a, x - 1.5, z - 0.5, x + 1.5, z + 0.5, 0.76, 0.84);
        g.cbox(c, 0x2c4a30, x - 1.5, z - 0.5, x + 1.5, z - 0.46, 0.2, 0.76);
        for k in 0..5 {
            let (gx, gc) = (x - 1.2 + k as f32 * 0.6, goods[g.rng.idx(7)]);
            let h = g.rng.range(0.12, 0.3);
            g.cbox(c, gc, gx - 0.24, z - 0.36, gx + 0.24, z + 0.36, 0.84, 0.84 + h);
        }
        for (px, pz, top) in [(-1.7f32, -1.25f32, 2.1f32), (1.7, -1.25, 2.1), (-1.7, 1.0, 2.45), (1.7, 1.0, 2.45)] {
            g.cbox(c, 0x8a8f94, x + px - 0.03, z + pz - 0.03, x + px + 0.03, z + pz + 0.03, 0.0, top);
        }
        // striped awning falling to the front, and its valance
        for s in 0..7 {
            let (xa, xb) = (x - 1.75 + s as f32 * 0.5, x - 1.75 + (s + 1) as f32 * 0.5);
            let hex = if s % 2 == 0 { col } else { 0xf0efe8 };
            g.p.col(hex).quad2([c.v(xa, 2.1, z - 1.3), c.v(xb, 2.1, z - 1.3), c.v(xb, 2.48, z + 1.05), c.v(xa, 2.48, z + 1.05)], [(0.0, 0.0); 4]);
            g.p.col(hex).quad2([c.v(xa, 1.85, z - 1.3), c.v(xb, 1.85, z - 1.3), c.v(xb, 2.1, z - 1.3), c.v(xa, 2.1, z - 1.3)], [(0.0, 0.0); 4]);
        }
        g.coll(c, x - 1.5, z - 0.5, x + 1.5, z + 0.5, 0.9, false);
    });
}

fn market(g: &mut Gen, c: &F) {
    g.top(c, T_COBBLE, -31.0, -31.0, 31.0, 21.0, 0.115);
    // shops along the back of the square and down one side of it, so that it is one place
    // closed in by shop fronts with flats over (the traders' vans stand down the other)
    g.parade(&sub(c, -24.0, 20.5), 8, 2, Some(F_SHOP_OFFY), &super::shopfronts::TOWN_SHOPS);
    let (o, ux) = (c.p(0.0, 0.0), c.p(1.0, 0.0));
    let ux = [ux.0 - o.0, ux.1 - o.1];
    let (lx, lz) = c.p(-21.0, -24.0);
    g.parade(&F::facing(lx, lz, ux), 7, 2, None, &super::shopfronts::TOWN_SHOPS);
    // the market cross
    let (mx, mz) = c.p(0.0, -4.0);
    on_ground(g, mx, mz, |g| {
        for (k, r) in [3.0f32, 2.3, 1.6].iter().enumerate() {
            g.p.col(0x8a8578).prism(&tr(mx, 0.1 + k as f32 * 0.32, mz), *r, *r, 0.32, 8, true);
        }
        g.p.col(0x7d786c).prism(&tr(mx, 1.06, mz), 0.36, 0.24, 4.2, 8, false);
        g.p.col(0x8a8578).cuboid(v3(mx, 5.4, mz), v3(0.7, 0.3, 0.7));
        g.p.col(0x8a8578).cuboid(v3(mx, 6.0, mz), v3(0.22, 1.0, 0.22));
        g.p.col(0x8a8578).cuboid(v3(mx, 6.1, mz), v3(0.8, 0.2, 0.2));
        g.c.colliders.push(Collider { min_x: mx - 2.4, max_x: mx + 2.4, min_z: mz - 2.4, max_z: mz + 2.4, h: 1.0, los: false });
    });
    // three rows of stalls either side of the cross
    let cols = [0xc8281e, 0x2f5fa8, 0x2a6a44, 0xd8a81e, 0x7a2a5a];
    for r in 0..3 {
        for k in 0..6 {
            let (x, z) = (-25.0 + k as f32 * 10.0, -22.0 + r as f32 * 13.0);
            // (which stalls are up is by hash: the people at them are placed by the same rule)
            if crate::crowd::market_stall(g.ci, g.cj, r, k) {
                let col = cols[(r * 2 + k) % 5];
                stall(g, c, x, z, col);
            }
        }
    }
    // traders' vans along one side, bins, seats, a phone box
    for k in 0..3 {
        if g.rng.chance(0.7) {
            let (x, z) = c.p(27.5, -20.0 + k as f32 * 11.0);
            g.c.parked.push((x, z, c.heading()));
        }
    }
    let (x, z) = c.p(-17.0, 14.0);
    g.phone_box(x, z);
    for (x, z) in [(-6.0f32, -4.0f32), (6.0, -4.0)] {
        let (wx, wz) = c.p(x, z);
        g.prop(PropKind::Bench, wx, wz, c.heading() + PI / 2.0, 0x4a3a2a);
    }
    let (x, z) = c.p(3.6, -8.0);
    g.prop(PropKind::Bin, x, z, 0.0, 0x33363a);
    let (x, z) = c.p(-12.0, 16.0);
    g.c.pickups.push((x, z));
}

fn bus_station(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -31.0, -31.0, 31.0, 31.0, 0.115);
    // the concourse: a long island under a flat canopy, stands down the front of it. The island
    // follows the ground, which falls a metre along it: its paving 0.2 above the ground, and a
    // kerb round it from the apron up to that (a level slab at the height of its highest corner
    // stood waist-high off the apron at the low end, over people walking at ground level)
    g.top(c, T_PAVE, -26.0, 1.0, 26.0, 9.0, 0.2);
    g.gwall(c, T_CONCRETE, (26.0, 1.0), (-26.0, 1.0), 0.0, 0.2);
    g.gwall(c, T_CONCRETE, (-26.0, 1.0), (-26.0, 9.0), 0.0, 0.2);
    g.gwall(c, T_CONCRETE, (-26.0, 9.0), (26.0, 9.0), 0.0, 0.2);
    g.gwall(c, T_CONCRETE, (26.0, 9.0), (26.0, 1.0), 0.0, 0.2);
    // the canopy is level, at the height of the highest end; its posts stand on the paving
    let base = g.level(c, -26.0, 1.0, 26.0, 9.0);
    for k in 0..7 {
        let x = -24.0 + k as f32 * 8.0;
        for z in [2.0f32, 8.0] {
            let gy = g.gy(c, x, z);
            g.lifted(gy, |g| {
                g.cbox(c, 0x2c4a6a, x - 0.11, z - 0.11, x + 0.11, z + 0.11, 0.2, base + 3.5 - gy);
                g.coll(c, x - 0.15, z - 0.1, x + 0.15, z + 0.1, base + 3.5 - gy, false);
            });
        }
    }
    // glazed screens and seats along the back, stand numbers along the front, each bay on the
    // paving where it stands
    for k in 0..6 {
        let x = -20.0 + k as f32 * 8.0;
        let gy = g.gy(c, x, 7.5);
        g.lifted(gy, |g| {
            g.glass(c, 0x2c3a44, x - 3.2, 7.96, x + 3.2, 8.04, 0.5, 2.6);
            g.cbox(c, 0x6b5236, x - 2.4, 7.2, x + 2.4, 7.6, 0.62, 0.7);
            g.cbox(c, 0x3a3d40, x - 2.3, 7.3, x - 2.2, 7.5, 0.15, 0.62);
            g.cbox(c, 0x3a3d40, x + 2.2, 7.3, x + 2.3, 7.5, 0.15, 0.62);
        });
        let gy = g.gy(c, x, 2.0);
        g.lifted(gy, |g| {
            g.cbox(c, 0xf2d23c, x - 0.35, 1.95, x + 0.35, 2.05, 2.6, 3.2);
            g.cbox(c, 0x3a3d40, x - 0.03, 1.97, x + 0.03, 2.03, 0.15, 2.6);
        });
    }
    g.lifted(base, |g| {
        g.cbox(c, 0xa9a69c, -27.0, -0.5, 27.0, 10.0, 3.5, 3.72);
        g.cbox(c, 0x2c4a6a, -27.05, -0.55, 27.05, -0.45, 3.2, 3.76);
        g.cbox(c, 0x2c4a6a, -27.05, 9.95, 27.05, 10.05, 3.2, 3.76);
        g.sign(c, "SKELBY BUS STATION", 0.0, 3.28, -0.58, 0.058, 0xf2efe2);
        g.coll(c, -23.0, 7.9, 23.0, 8.1, 2.6, false);
    });
    // stands marked on the apron
    for k in 0..7 {
        let x = -24.0 + k as f32 * 8.0;
        g.gline(c, 0xdcdcd4, (x, 0.6), (x - 4.0, -11.0), 0.14, 0.14);
    }
    g.gbox_lines(c, 0xd8b83a, -28.0, -29.0, 28.0, -13.0, 0.12, 0.14);
    // the office and a kiosk at the east end, a clock on a post
    let o = sub(c, 12.0, 14.0);
    let ob = g.level(&o, 0.0, 0.0, 16.0, 10.0);
    g.lifted(ob, |g| {
        g.fac(&o, F_SHOP_NEWS, (6.0, 0.0), (0.0, 0.0), 0.0, 3.6, false);
        g.fac(&o, F_TAXI, (12.0, 0.0), (6.0, 0.0), 0.0, 3.6, false);
        g.wall(&o, T_BRICK_BUFF, (16.0, 0.0), (12.0, 0.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (0.0, 0.0), (0.0, 10.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (0.0, 10.0), (16.0, 10.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (16.0, 10.0), (16.0, 0.0), 0.0, 3.6);
        g.flat_roof(&o, 0x8a877f, 0.0, 0.0, 16.0, 10.0, 3.6, 0.3);
        g.roof_plant(&o, 0.0, 0.0, 16.0, 10.0, 3.6);
        g.coll(&o, 0.0, 0.0, 16.0, 10.0, 3.9, true);
    });
    let (px, pz) = c.p(-28.0, 12.0);
    on_ground(g, px, pz, |g| {
        g.p.col(0x2c4a6a).prism(&tr(px, 0.0, pz), 0.09, 0.07, 4.2, 6, false);
        g.p.col(0x2c4a6a).cuboid(v3(px, 4.6, pz), v3(0.9, 0.9, 0.9));
        for (dx, dz) in [(0.46f32, 0.0f32), (-0.46, 0.0), (0.0, 0.46), (0.0, -0.46)] {
            g.p.col(0xf0efe8).cuboid(v3(px + dx, 4.6, pz + dz), v3(if dx == 0.0 { 0.7 } else { 0.02 }, 0.7, if dz == 0.0 { 0.7 } else { 0.02 }));
        }
        g.c.colliders.push(Collider { min_x: px - 0.15, max_x: px + 0.15, min_z: pz - 0.15, max_z: pz + 0.15, h: 4.0, los: false });
    });
    // a few motors left behind the concourse
    for k in 0..4 {
        let x = -22.0 + k as f32 * 6.0;
        g.gline(c, 0xdcdcd4, (x + 3.0, 19.0), (x + 3.0, 24.5), 0.12, 0.14);
        if g.rng.chance(0.5) {
            let (wx, wz) = c.p(x, 21.5);
            g.c.parked.push((wx, wz, c.heading()));
        }
    }
    for (x, z) in [(-27.0f32, -30.0f32), (27.0, 28.0)] {
        let (wx, wz) = c.p(x, z);
        g.lamp(wx, wz);
    }
    let (x, z) = c.p(-18.0, 12.5);
    g.c.pickups.push((x, z));
}

/// A scrapped car's shell for the scrapyard's stacks: a car model without its wheels, coarsened,
/// in the model's frame (+x ahead, y up from the ground its wheels stood on).
struct Shell {
    /// the car atlas `body` is drawn with
    tex: usize,
    /// what is not paint (`body`, `door_*`): trim, bumpers, the inside
    body: crate::meshgen::Geo,
    /// the painted panels (`body_paint`, `door_*_paint`): drawn in a faded colour of the yard's
    paint: crate::meshgen::Geo,
}

/// The shells of a few cars (sedan, hatch, mini, sports, jeep) for stacking in the scrapyard:
/// the whole car but its wheels and glass, so each has its roof, sills and doors to rest on and be
/// rested on.
fn shells() -> &'static Vec<Shell> {
    static S: std::sync::OnceLock<Vec<Shell>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        [0usize, 5, 6, 1, 7]
            .iter()
            .filter_map(|i| {
                let ms = crate::meshgen::car_models(*i);
                ms.iter().find(|m| m.name == "body")?;
                // one `place` for all the parts, so the coarse panels stay joined to the trim
                let mut place = std::collections::HashMap::new();
                let (mut body, mut paint) = (crate::meshgen::Geo::default(), crate::meshgen::Geo::default());
                for m in ms.iter().filter(|m| m.name == "body" || m.name == "body_paint" || m.name.starts_with("door_")) {
                    let to = if m.name.ends_with("_paint") { &mut paint } else { &mut body };
                    // no glass left in a scrapped car
                    let mut part = crate::meshgen::Geo::default();
                    part.append(&crate::meshgen::split_glass(&m.geo, m.pivot).0, &tr(m.pivot.x, m.pivot.y, m.pivot.z));
                    to.append(&crate::meshgen::coarse(&part, 0.2, 1.0 / 10.0, &mut place), &Matrix4::identity());
                }
                Some(Shell { tex: crate::meshgen::car_tex(*i), body, paint })
            })
            .collect()
    })
}

/// One shell where the scrapyard puts it: `m` takes the shell's model frame to the world.
struct Stacked {
    shell: usize,
    m: Matrix4<f32>,
    /// the faded colour of its panels
    paint: u32,
}

/// The faded and burnt colours of the panels of the yard's scrap.
const SCRAP_PAINT: [u32; 9] = [0x7a2e26, 0x3d5674, 0x6b6e58, 0xb3ad9c, 0x8a5a2e, 0x2b2724, 0x4b634a, 0x96874c, 0x34302c];

/// How the yard's concrete lies: the ground plus the depth of the slab (`scrapyard`'s `top`).
fn scrap_floor(x: f32, z: f32) -> f32 {
    ground_y(x, z) + 0.115
}

/// The lowest and highest y of a shell's vertices under `m`: of the whole shell, and of its
/// painted panels (the roof the next car up rests on; the aerial in `body` pokes into that car).
fn shell_bounds(s: &Shell, m: &Matrix4<f32>) -> (f32, f32) {
    let y = |v: &crate::meshgen::Vertex| m.transform_point(&nalgebra::Point3::from(v.position)).y;
    let bottom = s.body.v.iter().chain(&s.paint.v).map(y).fold(f32::MAX, f32::min);
    let roof = s.paint.v.iter().map(y).fold(f32::MIN, f32::max);
    (bottom, roof)
}

/// How far a shell lies on the one under it (or into the yard's concrete): crushed a little, settled.
const SCRAP_SETTLE: f32 = 0.04;

/// The scrapyard's stacks of scrapped cars, two to four high down both sides and across the back:
/// the bottom shell on the concrete under it, each one above lying on the roof of the one below
/// (by the shells' own bounds), each turned and tipped a little, now and then one crushed flat.
/// Every draw is from where the stack stands (`hash_xz`), not from the order things are built in.
fn scrap_stacks(c: &F) -> Vec<(f32, f32, bool, Vec<Stacked>)> {
    let sh = shells();
    if sh.is_empty() {
        return vec![];
    }
    let mut spots: Vec<(f32, f32, bool)> = vec![];
    for k in 0..5 {
        spots.push((-25.5, -20.0 + k as f32 * 9.5, false));
        spots.push((25.5, -8.0 + k as f32 * 7.2, false));
    }
    for k in 0..5 {
        spots.push((-14.0 + k as f32 * 6.2, 26.0, true));
    }
    let mut out = vec![];
    for (x, z, across) in spots {
        let (wx, wz) = c.p(x, z);
        let h = |salt: u32| crate::math::hash_xz(wx, wz, salt);
        let range = |salt: u32, a: f32, b: f32| a + (b - a) * h(salt);
        let n = 2 + ((h(1) * 3.0) as usize).min(2);
        // a shell lies along the fence it stands by: down the sides along the frame's z, across
        // the back along its x (the model's +x is its length)
        let along = c.yaw() + if across { 0.0 } else { PI / 2.0 };
        let mut cars: Vec<Stacked> = vec![];
        let mut roof = 0.0f32;
        for layer in 0..n {
            let s = 10 + layer as u32 * 16;
            let shell = ((h(s) * sh.len() as f32) as usize).min(sh.len() - 1);
            let yaw = along + if h(s + 1) < 0.5 { PI } else { 0.0 } + range(s + 2, -0.08, 0.08);
            // the odd one crushed flat, the rest squashed under the weight
            let squash = if h(s + 3) < 0.18 { range(s + 4, 0.4, 0.5) } else { range(s + 4, 0.64, 0.8) };
            let (ox, oz) = (range(s + 5, -0.18, 0.18), range(s + 6, -0.18, 0.18));
            let (px, pz) = (wx + ox, wz + oz);
            let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw);
            let mut pitch = range(s + 7, -0.025, 0.025);
            let mut roll = range(s + 8, -0.025, 0.025);
            if layer == 0 {
                // the bottom one follows the concrete's fall under it
                let (a, l) = (rot * Vector3::x(), rot * Vector3::z());
                let (ax, az, lx, lz) = (a.x, a.z, l.x, l.z);
                let f = |a: f32, l: f32| scrap_floor(px + ax * a + lx * l, pz + az * a + lz * l);
                pitch += ((f(1.8, 0.0) - f(-1.8, 0.0)) / 3.6).atan();
                roll += ((f(0.0, -0.75) - f(0.0, 0.75)) / 1.5).atan();
            }
            let tilt = UnitQuaternion::from_euler_angles(roll, 0.0, pitch);
            let shape = (rot * tilt).to_homogeneous() * Matrix4::new_nonuniform_scaling(&v3(1.0, squash, 1.0));
            let at = |y: f32| tr(px, y, pz) * shape;
            let base = if layer == 0 {
                // down on the concrete under its lowest points
                let m = at(0.0);
                let ys: Vec<V3> = sh[shell].body.v.iter().chain(&sh[shell].paint.v).map(|v| m.transform_point(&nalgebra::Point3::from(v.position)).coords).collect();
                let low = ys.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                -ys.iter().filter(|p| p.y < low + 0.25).map(|p| p.y - scrap_floor(p.x, p.z)).fold(f32::MAX, f32::min) - SCRAP_SETTLE
            } else {
                roof - shell_bounds(&sh[shell], &at(0.0)).0 - SCRAP_SETTLE
            };
            let m = at(base);
            roof = shell_bounds(&sh[shell], &m).1;
            let paint = SCRAP_PAINT[((h(s + 9) * SCRAP_PAINT.len() as f32) as usize).min(SCRAP_PAINT.len() - 1)];
            cars.push(Stacked { shell, m, paint });
        }
        out.push((wx, wz, across, cars));
    }
    out
}

fn scrapyard(g: &mut Gen, c: &F) {
    g.top(c, T_CONCRETE, -31.0, -31.0, 31.0, 31.0, 0.115);
    // sheeted fence all round, the gateway on the front under the firm's name
    for (a, b) in [((-30.0, -30.0), (-5.0, -30.0)), ((5.0, -30.0), (30.0, -30.0)), ((30.0, -30.0), (30.0, 30.0)), ((30.0, 30.0), (-30.0, 30.0)), ((-30.0, 30.0), (-30.0, -30.0))] {
        g.fence_run(c, T_CORRUG_RUST, a, b, 2.7);
    }
    let (gx, gz) = c.p(0.0, -30.0);
    on_ground(g, gx, gz, |g| {
        for s in [-1.0f32, 1.0] {
            g.cbox(c, 0x3a3d40, s * 5.0 - 0.15, -30.15, s * 5.0 + 0.15, -29.85, 0.0, 5.2);
        }
        g.cbox(c, 0x1d2a3a, -5.2, -30.1, 5.2, -29.9, 4.0, 5.3);
        g.sign(c, "HARTWELL'S", 0.0, 4.62, -30.12, 0.085, 0xf2d23c);
        g.sign(c, "SCRAP METAL & SPARES", 0.0, 4.12, -30.12, 0.05, 0xf2efe2);
    });
    g.gcoll(c, -5.2, -30.2, -4.8, -29.8, 5.0, false);
    g.gcoll(c, 4.8, -30.2, 5.2, -29.8, 5.0, false);
    // the weighbridge inside the gate and the cabin beside it
    g.top(c, T_CORRUG, -2.0, -26.0, 2.0, -14.0, 0.14);
    g.gbox_lines(c, 0xd8b83a, -2.1, -26.1, 2.1, -13.9, 0.14, 0.16);
    let k = sub(c, 5.5, -27.0);
    let kb = g.level(&k, 0.0, 0.0, 7.0, 3.0);
    g.lifted(kb, |g| {
        g.cbox(&k, 0x6f7f76, 0.0, 0.0, 7.0, 3.0, 0.25, 2.9);
        g.cbox(&k, 0x4d5952, -0.1, -0.1, 7.1, 3.1, 2.9, 3.0);
        g.glass(&k, 0x2c3a44, -0.04, 0.6, 0.0, 2.4, 1.2, 2.2);
        g.cbox(&k, 0x33393a, 2.0, 3.0, 2.9, 3.05, 0.25, 2.3);
        for x in [0.4f32, 6.6] {
            g.cbox(&k, 0x55524c, x - 0.3, 0.2, x + 0.3, 2.8, 0.0, 0.25);
        }
        g.coll(&k, 0.0, 0.0, 7.0, 3.0, 3.0, true);
    });
    // stacks of scrapped cars two to four high down both sides and across the back, each on the
    // roof of the one below (`scrap_stacks`)
    let sh = shells();
    for (wx, wz, across, cars) in scrap_stacks(c) {
        let mut top = scrap_floor(wx, wz);
        for car in &cars {
            let s = &sh[car.shell];
            let m = tr(0.0, -g.lift, 0.0) * car.m;
            g.p.tex(s.tex).append(&s.body, &m);
            let (u, v) = pal_uv(car.paint);
            let mut paint = s.paint.clone();
            for p in &mut paint.v {
                p.tex_coord.x = u;
                p.tex_coord.y = v;
            }
            g.p.solid.append(&paint, &m);
            top = top.max(shell_bounds(s, &car.m).1);
        }
        // (a shell lies along the frame's z unless the stack is turned across)
        let (hx, hz) = if across { (2.3, 1.0) } else { (1.0, 2.3) };
        let (ax, az) = (c.p(1.0, 0.0).0 - c.ox, c.p(1.0, 0.0).1 - c.oz);
        g.c.obbs.push(Obb { cx: wx, cz: wz, ax, az, hx, hz, h: top, los: true });
    }
    // heaps of light iron with white goods on them, and the crane that feeds them
    for (x, z, r) in [(-9.0f32, 8.0f32, 5.5f32), (9.0, 12.0, 4.5), (-12.0, -6.0, 3.6)] {
        let (wx, wz) = c.p(x, z);
        on_ground(g, wx, wz, |g| {
            g.p.solid.ball(v3(wx, 0.0, wz), v3(r, r * 0.42, r * 0.9), 9, 5, pal_uv(0x6b4a32));
            g.p.solid.ball(v3(wx + r * 0.3, r * 0.1, wz - r * 0.2), v3(r * 0.6, r * 0.4, r * 0.6), 7, 4, pal_uv(0x55504a));
            for k in 0..4 {
                let (a, m) = (k as f32 * 1.7 + r, [PropModel::Fridge, PropModel::Washer, PropModel::Cooker, PropModel::Washer][k]);
                let mat = tr(wx + a.cos() * r * 0.55, r * 0.22, wz + a.sin() * r * 0.5) * UnitQuaternion::from_euler_angles(0.5 * a.sin(), a, 0.4 * a.cos()).to_homogeneous();
                for part in crate::meshgen::prop_models(m) {
                    g.p.tex(crate::meshgen::prop_tex(m)).append(&part.geo, &(mat * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
                }
            }
            g.c.colliders.push(Collider { min_x: wx - r * 0.75, max_x: wx + r * 0.75, min_z: wz - r * 0.7, max_z: wz + r * 0.7, h: r * 0.4, los: false });
        });
    }
    let (kx, kz) = c.p(1.0, 2.0);
    on_ground(g, kx, kz, |g| {
        let yaw = c.heading() + 2.2;
        let m = tr(kx, 0.0, kz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        // tracked base, slewing cab, a two-piece jib and the grab
        for s in [-1.0f32, 1.0] {
            g.p.col(0x2a2a2c).cuboid_m(&(m * tr(s * 1.3, 0.45, 0.0)), v3(0.6, 0.9, 4.2), (1.0, 1.0, 1.0));
        }
        g.p.col(0x3a3a3c).cuboid_m(&(m * tr(0.0, 0.8, 0.0)), v3(2.2, 0.5, 2.6), (1.0, 1.0, 1.0));
        g.p.col(0xd8a81e).cuboid_m(&(m * tr(0.0, 1.95, -0.6)), v3(2.6, 1.8, 3.4), (1.0, 1.0, 1.0));
        g.p.gloss(0x2c3a44).cuboid_m(&(m * tr(-0.75, 2.3, 1.12)), v3(1.0, 1.0, 0.06), (1.0, 1.0, 1.0));
        g.p.col(0x33363a).cuboid_m(&(m * tr(0.0, 1.9, -2.5)), v3(2.4, 1.4, 0.6), (1.0, 1.0, 1.0));
        let up = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -0.95).to_homogeneous();
        g.p.col(0xd8a81e).cuboid_m(&(m * tr(0.4, 2.4, 0.8) * up * tr(0.0, 0.0, 4.5)), v3(0.5, 0.6, 9.0), (1.0, 1.0, 1.0));
        let tip = v3(0.4, 2.4 + 9.0 * 0.813, 0.8 + 9.0 * 0.582);
        let down = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.5).to_homogeneous();
        g.p.col(0xd8a81e).cuboid_m(&(m * tr(tip.x, tip.y, tip.z) * down * tr(0.0, 0.0, 3.0)), v3(0.4, 0.45, 6.0), (1.0, 1.0, 1.0));
        let end = v3(tip.x, tip.y - 6.0 * 0.479, tip.z + 6.0 * 0.878);
        g.p.col(0x1c1c1e).cuboid_m(&(m * tr(end.x, end.y - 1.2, end.z)), v3(0.08, 2.4, 0.08), (1.0, 1.0, 1.0));
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            g.p.col(0x2f2f31).cuboid_m(&(m * tr(end.x + a.cos() * 0.5, end.y - 2.9, end.z + a.sin() * 0.5) * UnitQuaternion::from_euler_angles(a.sin() * 0.5, 0.0, -a.cos() * 0.5).to_homogeneous()), v3(0.16, 1.2, 0.16), (1.0, 1.0, 1.0));
        }
        g.c.colliders.push(Collider { min_x: kx - 2.2, max_x: kx + 2.2, min_z: kz - 2.2, max_z: kz + 2.2, h: 3.0, los: true });
    });
    for (x, z, yaw) in [(15.0f32, -20.0f32, 0.0f32), (18.0, -14.0, 1.2)] {
        let (wx, wz) = c.p(x, z);
        on_ground(g, wx, wz, |g| {
            g.model0(PropModel::Skip, wx, wz, yaw);
            g.c.colliders.push(Collider { min_x: wx - 1.7, max_x: wx + 1.7, min_z: wz - 1.7, max_z: wz + 1.7, h: 1.6, los: false });
        });
    }
    let (x, z) = c.p(-18.0, -22.0);
    g.c.parked.push((x, z, c.heading() + PI));
    let (x, z) = c.p(12.0, -8.0);
    g.c.pickups.push((x, z));
}

fn goal_f(g: &mut Gen, f: &F, x: f32, z: f32, back: f32) {
    let (wx, wz) = f.p(x, z);
    on_ground(g, wx, wz, |g| {
        for s in [-1.0f32, 1.0] {
            g.cbox(f, 0xf0f0ec, x - 0.06, z + s * 2.75 - 0.06, x + 0.06, z + s * 2.75 + 0.06, 0.1, 2.3);
            g.cbox(f, 0xd8d8d2, x.min(x + back), z + s * 2.75 - 0.03, x.max(x + back), z + s * 2.75 + 0.03, 2.2, 2.26);
            g.cbox(f, 0xd8d8d2, x + back - 0.03, z + s * 2.75 - 0.03, x + back + 0.03, z + s * 2.75 + 0.03, 0.1, 2.26);
            g.coll(f, x - 0.1, z + s * 2.75 - 0.1, x + 0.1, z + s * 2.75 + 0.1, 2.4, false);
        }
        g.cbox(f, 0xf0f0ec, x - 0.06, z - 2.8, x + 0.06, z + 2.8, 2.24, 2.36);
        g.cbox(f, 0xd8d8d2, x + back - 0.03, z - 2.8, x + back + 0.03, z + 2.8, 2.2, 2.26);
    });
}

/// A football pitch marked out on the grass: long axis along local x, centred on (0, zc).
pub(super) fn pitch(g: &mut Gen, f: &F, zc: f32, hl: f32, hw: f32) {
    let (w, y, line) = (0.12, 0.15, 0xe9e9e2);
    g.gbox_lines(f, line, -hl, zc - hw, hl, zc + hw, w, y);
    g.gline(f, line, (0.0, zc - hw), (0.0, zc + hw), w, y);
    for k in 0..16 {
        let (a, b) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU);
        g.gline(f, line, (a.cos() * 4.6, zc + a.sin() * 4.6), (b.cos() * 4.6, zc + b.sin() * 4.6), w, y);
    }
    for s in [-1.0f32, 1.0] {
        g.gline(f, line, (s * hl, zc - 10.0), (s * (hl - 8.0), zc - 10.0), w, y);
        g.gline(f, line, (s * hl, zc + 10.0), (s * (hl - 8.0), zc + 10.0), w, y);
        g.gline(f, line, (s * (hl - 8.0), zc - 10.0), (s * (hl - 8.0), zc + 10.0), w, y);
        g.gline(f, line, (s * hl, zc - 4.6), (s * (hl - 2.8), zc - 4.6), w, y);
        g.gline(f, line, (s * hl, zc + 4.6), (s * (hl - 2.8), zc + 4.6), w, y);
        g.gline(f, line, (s * (hl - 2.8), zc - 4.6), (s * (hl - 2.8), zc + 4.6), w, y);
        goal_f(g, f, s * hl, zc, s * 1.4);
    }
}

fn football(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, 30.5, 0.12);
    // the ground's wall, with the turnstiles on the front
    for (a, b) in [((-31.0, -31.0), (-4.0, -31.0)), ((4.0, -31.0), (31.0, -31.0)), ((31.0, -31.0), (31.0, 31.0)), ((31.0, 31.0), (-31.0, 31.0)), ((-31.0, 31.0), (-31.0, -31.0))] {
        g.fence_run(c, T_BRICK, a, b, 2.8);
    }
    let zc = 3.0;
    pitch(g, c, zc, 25.0, 15.5);
    // advertising boards round the pitch
    let ads = [0xc8281e, 0xf2efe2, 0x2f5fa8, 0xf2d23c, 0x2a6a44, 0xf2efe2, 0x1c1c1e];
    let base = g.level(c, -28.0, -14.0, 28.0, 20.0);
    g.lifted(base, |g| {
        for k in 0..12 {
            let x = -27.0 + k as f32 * 4.5;
            g.cbox(c, ads[k % 7], x, zc + 17.0, x + 4.4, zc + 17.1, 0.1, 1.0);
            g.cbox(c, ads[(k + 3) % 7], x, zc - 17.1, x + 4.4, zc - 17.0, 0.1, 1.0);
        }
        for s in [-1.0f32, 1.0] {
            for k in 0..7 {
                let z = zc - 15.5 + k as f32 * 4.5;
                g.cbox(c, ads[(k + 1) % 7], s * 27.4 - 0.05, z, s * 27.4 + 0.05, z + 4.4, 0.1, 1.0);
            }
        }
        g.coll(c, -27.0, zc + 16.9, 27.0, zc + 17.2, 1.0, false);
        g.coll(c, -27.0, zc - 17.2, 27.0, zc - 16.9, 1.0, false);
        // the main stand on the front side: steps of terracing under a cantilever roof
        for k in 0..6 {
            let (z0, z1) = (-16.2 - (k + 1) as f32 * 1.6, -16.2 - k as f32 * 1.6);
            g.cbox(c, if k % 2 == 0 { 0x8d8b84 } else { 0x9a988f }, -22.0, z0, 22.0, z1, 0.0, 0.5 + k as f32 * 0.5);
        }
        g.coll(c, -22.0, -25.8, 22.0, -16.2, 3.0, false);
        g.wall(c, T_BRICK, (22.0, -25.8), (-22.0, -25.8), 0.0, 7.0);
        g.wall(c, T_BRICK, (-22.0, -25.8), (22.0, -25.8), 0.0, 7.0);
        for x in [-22.0f32, 22.0] {
            g.wall(c, T_CORRUG, (x, -25.8), (x, -19.0), 3.0, 7.0);
            g.wall(c, T_CORRUG, (x, -19.0), (x, -25.8), 3.0, 7.0);
        }
        g.p.tex(T_CORRUG).quad2([c.v(-22.4, 7.3, -26.2), c.v(22.4, 7.3, -26.2), c.v(22.4, 6.5, -15.6), c.v(-22.4, 6.5, -15.6)], [(0.0, 0.0), (15.0, 0.0), (15.0, 3.6), (0.0, 3.6)]);
        g.cbox(c, 0x1d3a8a, -22.4, -15.75, 22.4, -15.6, 6.1, 6.6);
        g.sign(c, "SKELBY TOWN AFC", 0.0, 6.2, -15.58, 0.05, 0xf2efe2);
        for k in 0..5 {
            let x = -20.0 + k as f32 * 10.0;
            g.cbox(c, 0x1d3a8a, x - 0.1, -25.6, x + 0.1, -25.4, 0.0, 7.0);
        }
        // open terracing with crush barriers on the far side, and a low bank behind each goal
        for k in 0..5 {
            let (z0, z1) = (zc + 17.6 + k as f32 * 1.5, zc + 17.6 + (k + 1) as f32 * 1.5);
            g.cbox(c, if k % 2 == 0 { 0x8d8b84 } else { 0x9a988f }, -26.0, z0, 26.0, z1, 0.0, 0.4 + k as f32 * 0.42);
        }
        for k in 0..6 {
            let x = -22.0 + k as f32 * 8.8;
            g.cbox(c, 0x1d3a8a, x, zc + 20.9, x + 4.0, zc + 20.96, 1.75, 1.85);
            g.cbox(c, 0x1d3a8a, x, zc + 20.9, x + 0.06, zc + 20.96, 0.8, 1.8);
            g.cbox(c, 0x1d3a8a, x + 3.94, zc + 20.9, x + 4.0, zc + 20.96, 0.8, 1.8);
        }
        g.coll(c, -26.0, zc + 17.6, 26.0, zc + 25.1, 2.2, false);
        // dugouts
        for s in [-1.0f32, 1.0] {
            g.cbox(c, 0x1d3a8a, s * 7.0 - 2.2, zc - 18.6, s * 7.0 + 2.2, zc - 17.3, 0.0, 1.9);
            g.cbox(c, 0x15161a, s * 7.0 - 2.0, zc - 17.34, s * 7.0 + 2.0, zc - 17.28, 0.2, 1.7);
        }
        // turnstile block by the gate
        g.cbox(c, 0x1d3a8a, -4.0, -31.1, 4.0, -30.9, 2.8, 3.6);
        g.sign(c, "BECK LANE", 0.0, 2.98, -31.12, 0.07, 0xf2efe2);
        for x in [-2.6f32, 0.0, 2.6] {
            g.cbox(c, 0x7a2a22, x - 0.5, -31.0, x + 0.5, -29.6, 0.0, 2.6);
            g.coll(c, x - 0.5, -31.0, x + 0.5, -29.6, 2.6, false);
        }
    });
    for (x, z) in [(-28.5f32, -28.0f32), (28.5, -28.0), (-28.5, 28.5), (28.5, 28.5)] {
        let (wx, wz) = c.p(x, z);
        let (tx, tz) = c.p(0.0, zc);
        g.floodlight(wx, wz, 22.0, (tx - wx).atan2(tz - wz));
    }
}

pub(super) fn shed_small(g: &mut Gen, f: &F, x: f32, z: f32, w: f32, d: f32, pigeon: bool) {
    let s = sub(f, x, z);
    let base = g.level(&s, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        let y0 = if pigeon { 0.6 } else { 0.0 };
        if pigeon {
            for (px, pz) in [(0.1, 0.1), (w - 0.1, 0.1), (0.1, d - 0.1), (w - 0.1, d - 0.1)] {
                g.cbox(&s, 0x4a3b2c, px - 0.06, pz - 0.06, px + 0.06, pz + 0.06, 0.0, 0.6);
            }
            g.cbox(&s, 0xe9e7df, 0.0, 0.0, w, d, y0, y0 + 2.0);
            let n = (w / 0.5) as usize;
            for k in 0..n {
                if k % 2 == 0 {
                    g.cbox(&s, [0x2a6a44, 0xb8322a, 0x2f5fa8][(x.abs() as usize) % 3], k as f32 * 0.5, -0.02, k as f32 * 0.5 + 0.5, 0.0, y0 + 0.2, y0 + 1.1);
                }
            }
            g.cbox(&s, 0x15161a, 0.3, -0.03, w - 0.3, 0.0, y0 + 1.25, y0 + 1.85);
        } else {
            g.boxw(&s, T_FENCE, 0.0, 0.0, w, d, 0.0, 2.0);
            g.cbox(&s, 0x3a2f24, w * 0.3, -0.03, w * 0.3 + 0.7, 0.0, 0.0, 1.8);
        }
        g.lean_roof(&s, T_FELT, -0.15, -0.15, w + 0.15, d + 0.15, y0 + 2.35, y0 + 2.0);
        g.cbox(&s, 0x33302c, -0.15, -0.15, w + 0.15, d + 0.15, y0 + 1.95, y0 + 2.02);
        g.coll(&s, 0.0, 0.0, w, d, y0 + 2.2, false);
    });
}

fn allotments(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, 30.5, 0.12);
    for (a, b) in [((-30.0, -30.0), (-2.0, -30.0)), ((2.0, -30.0), (30.0, -30.0)), ((-30.0, 30.0), (30.0, 30.0))] {
        g.boundary(c, 1, a.0, a.1, b.0, a.1, true);
    }
    for x in [-30.0f32, 30.0] {
        g.boundary(c, 1, x, -30.0, x, 30.0, true);
    }
    gate(g, c, -2.0, 2.0, -30.0);
    // cinder paths: one up the middle, one across
    g.top(c, T_CONCRETE, -1.1, -30.0, 1.1, 29.0, 0.14);
    g.top(c, T_CONCRETE, -29.0, -1.0, 29.0, 1.0, 0.14);
    let butts = [0x2a4a36, 0x23384a, 0x1c1c1e];
    for q in 0..4 {
        let (sx, sz) = (if q % 2 == 0 { -1.0 } else { 1.0 }, if q < 2 { -1.0 } else { 1.0 });
        for k in 0..3 {
            // a plot: beds of turned earth, a shed at the far end, the odd greenhouse and bean row
            let (x0, z0): (f32, f32) = (sx * (2.4 + k as f32 * 9.0), sz * 2.2);
            let (xa, xb) = (x0.min(x0 + sx * 8.0), x0.max(x0 + sx * 8.0));
            let (za, zb) = (z0.min(z0 + sz * 25.5), z0.max(z0 + sz * 25.5));
            let beds = 2 + g.rng.idx(2);
            for b in 0..beds {
                let (ba, bb) = (za + 1.0 + b as f32 * 19.0 / beds as f32, za + 1.0 + (b + 1) as f32 * 19.0 / beds as f32 - 0.8);
                let (ba, bb) = if sz < 0.0 { (ba + 5.5, bb + 5.5) } else { (ba, bb) };
                let soil = if g.rng.chance(0.7) { T_CROP } else { T_FIELD };
                g.top(c, soil, xa + 0.5, ba, xb - 0.5, bb.min(zb - 0.3), 0.15);
            }
            let far = if sz < 0.0 { za + 0.6 } else { zb - 3.0 };
            let pigeon = g.rng.chance(0.22);
            shed_small(g, c, xa + 0.8, far, if pigeon { 4.0 } else { 2.4 }, if pigeon { 2.4 } else { 1.9 }, pigeon);
            if g.rng.chance(0.45) {
                let (hx, hz) = (xa + 5.0, far + 0.2);
                let (wx, wz) = c.p(hx + 1.0, hz + 1.5);
                on_ground(g, wx, wz, |g| {
                    g.glass(c, 0x9db8b0, hx, hz, hx + 2.0, hz + 3.0, 0.1, 1.7);
                    g.cbox(c, 0xe9e7df, hx - 0.04, hz - 0.04, hx + 2.04, hz + 3.04, 1.7, 1.76);
                    g.cbox(c, 0xe9e7df, hx + 0.94, hz - 0.04, hx + 1.06, hz + 3.04, 2.2, 2.26);
                    g.glass(c, 0x9db8b0, hx + 0.1, hz, hx + 1.9, hz + 3.0, 1.76, 2.2);
                    g.coll(c, hx, hz, hx + 2.0, hz + 3.0, 2.2, false);
                });
            }
            if g.rng.chance(0.6) {
                // bean canes
                let (bx, bz) = (xa + 1.5 + g.rng.range(0.0, 4.0), (za + zb) / 2.0 + g.rng.range(-5.0, 5.0));
                let (wx, wz) = c.p(bx, bz);
                on_ground(g, wx, wz, |g| {
                    for i in 0..6 {
                        let (px, pz) = c.p(bx + i as f32 * 0.45, bz);
                        for l in [-1.0f32, 1.0] {
                            g.p.col(0x9a7a4a).prism(&(tr(px, 0.1, pz + l * 0.3) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -l * 0.16).to_homogeneous()), 0.015, 0.015, 2.0, 4, false);
                        }
                        g.p.solid.ball(v3(px, 0.9, pz), v3(0.28, 0.75, 0.3), 5, 3, pal_uv(0x35602a));
                    }
                });
            }
            let (ux, uz) = c.p(xa + 3.6, far + 0.9);
            on_ground(g, ux, uz, |g| {
                g.p.col(butts[k % 3]).prism(&tr(ux, 0.1, uz), 0.3, 0.26, 0.95, 8, true);
            });
        }
    }
    let (x, z) = c.p(3.0, -27.5);
    g.c.parked.push((x, z, c.heading() + PI));
    g.name_board(c, "Pigeon Bank Allotments", 9.0, -30.6, 0x1f3a2c, 0xe8d9a0);
}

fn cemetery(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, 30.5, 0.12);
    for (a, b) in [((-30.0, -30.0), (-2.4, -30.0)), ((2.4, -30.0), (30.0, -30.0)), ((-30.0, 30.0), (30.0, 30.0))] {
        g.boundary(c, 5, a.0, a.1, b.0, a.1, true);
    }
    for x in [-30.0f32, 30.0] {
        g.boundary(c, 5, x, -30.0, x, 30.0, true);
    }
    // gate piers and iron gates standing open
    for s in [-1.0f32, 1.0] {
        let (wx, wz) = c.p(s * 2.8, -30.0);
        on_ground(g, wx, wz, |g| {
            g.tblock(c, T_STONE, s * 2.8 - 0.45, -30.45, s * 2.8 + 0.45, -29.55, 0.0, 2.5);
            g.cbox(c, 0x8f8a7c, s * 2.8 - 0.55, -30.55, s * 2.8 + 0.55, -29.45, 2.5, 2.7);
            g.coll(c, s * 2.8 - 0.45, -30.45, s * 2.8 + 0.45, -29.55, 2.6, false);
        });
        g.railing(c, (s * 2.4, -29.6), (s * 2.4, -27.2), 1.7, false);
    }
    g.top(c, T_CONCRETE, -1.3, -30.0, 1.3, 8.0, 0.14);
    g.top(c, T_CONCRETE, -28.0, -1.2, 28.0, 1.2, 0.14);
    // the chapel at the head of the path
    let k = sub(c, -4.0, 10.0);
    let base = g.level(&k, 0.0, 0.0, 8.0, 12.0);
    g.lifted(base, |g| {
        g.boxw(&k, T_STONE, 0.0, 0.0, 8.0, 12.0, 0.0, 4.6);
        // the ridge runs back from the door: build the roof in a frame turned a quarter
        let (ox, oz) = k.p(0.0, 12.0);
        let q = k.quarter(ox, oz);
        g.gable_roof(&q, T_SLATE, T_STONE, 0.0, 0.0, 12.0, 8.0, 4.6, 4.2, 0.25);
        g.cbox(&k, 0x3a2618, 3.1, -0.06, 4.9, 0.0, 0.0, 2.5);
        g.cbox(&k, 0x8f8a7c, 2.9, -0.05, 5.1, 0.02, 2.5, 2.75);
        g.glass(&k, 0x1b2540, 3.5, -0.05, 4.5, 0.0, 3.4, 5.6);
        for z in [3.0f32, 6.0, 9.0] {
            g.glass(&k, 0x1b2540, -0.05, z - 0.4, 0.0, z + 0.4, 1.6, 3.6);
            g.glass(&k, 0x1b2540, 8.0, z - 0.4, 8.05, z + 0.4, 1.6, 3.6);
        }
        g.cbox(&k, 0x8a8578, 3.6, 0.0, 4.4, 0.5, 8.6, 10.2);
        g.cbox(&k, 0x23221f, 3.8, -0.02, 4.2, 0.52, 9.1, 9.8);
        g.coll(&k, 0.0, 0.0, 8.0, 12.0, 8.0, true);
    });
    graves(g, c, -27.0, -26.5, -3.5, -4.0, 0.78);
    graves(g, c, 4.0, -26.5, 27.0, -4.0, 0.74);
    graves(g, c, -27.0, 4.5, -7.0, 27.0, 0.66);
    graves(g, c, 7.5, 4.5, 27.0, 27.0, 0.5);
    for (x, z, h, kind) in [(-27.5, -28.0, 8.0, 3), (27.5, -28.0, 8.5, 3), (-27.5, 27.5, 9.0, 3), (27.0, 27.0, 7.5, 3), (-14.0, 2.6, 6.0, 3), (14.0, 2.6, 6.5, 3), (26.0, 16.0, 13.0, 0)] {
        let (wx, wz) = c.p(x, z);
        g.tree_kind(wx, wz, h, kind);
    }
    let (bx, bz) = c.p(2.6, -12.0);
    g.prop(PropKind::Bench, bx, bz, c.heading() + PI / 2.0, 0x4a3a2a);
    g.name_board(c, "Howe Hill Cemetery", 9.5, -30.6, 0x1c1c1e, 0xd9b55a);
}

fn school(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -30.5, -30.5, 30.5, 30.5, 0.115);
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, -25.5, 0.13);
    for (a, b) in [((-30.5, -30.5), (-21.0, -30.5)), ((-15.0, -30.5), (30.5, -30.5)), ((30.5, -30.5), (30.5, 30.5)), ((30.5, 30.5), (-30.5, 30.5)), ((-30.5, 30.5), (-30.5, -30.5))] {
        g.railing(c, a, b, 1.8, true);
    }
    // the teaching block: two storeys of window wall, flat roof
    let m = sub(c, -27.0, -24.0);
    let (w, d, h) = (42.0, 11.0, 6.4);
    let base = g.level(&m, 0.0, 0.0, w + 13.0, 16.0);
    g.lifted(base, |g| {
        for fl in 0..2 {
            let (y0, y1) = (fl as f32 * 3.2, (fl + 1) as f32 * 3.2);
            for b in 0..7 {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let front = if fl == 0 && b == 3 { F_TOWER_BASE } else if (b + fl) % 2 == 0 { F_TOWER_A } else { F_TOWER_B };
                g.fac(&m, front, (x1, 0.0), (x0, 0.0), y0, y1, false);
                g.fac(&m, if (b + fl) % 2 == 0 { F_TOWER_B } else { F_TOWER_A }, (x0, d), (x1, d), y0, y1, false);
            }
        }
        g.wall(&m, T_BRICK_BUFF, (0.0, 0.0), (0.0, d), 0.0, h);
        g.wall(&m, T_BRICK_BUFF, (w, d), (w, 0.0), 0.0, h);
        g.flat_roof(&m, 0x8d8b84, 0.0, 0.0, w, d, h, 0.35);
        g.roof_plant(&m, 0.0, 0.0, w, d, h);
        g.cbox(&m, 0x8d8b84, 17.0, -2.4, 25.0, 0.0, 2.95, 3.12);
        g.cbox(&m, 0x2c4a6a, 7.0, -0.12, 35.0, -0.02, 6.45, 7.15);
        g.sign(&m, "LANGRIGG SCHOOL", 21.0, 6.58, -0.14, 0.066, 0xf2efe2);
        g.coll(&m, 0.0, 0.0, w, d, h + 0.3, true);
        // the hall: taller, blank brick with a strip of high windows, and the boiler chimney
        g.boxw(&m, T_BRICK_BUFF, w, 0.0, w + 13.0, 16.0, 0.0, 8.0);
        g.flat_roof(&m, 0x8d8b84, w, 0.0, w + 13.0, 16.0, 8.0, 0.3);
        g.glass(&m, 0x2c3a44, w + 1.0, -0.05, w + 12.0, 0.0, 5.6, 7.2);
        g.glass(&m, 0x2c3a44, w + 13.0, 1.5, w + 13.05, 14.5, 5.6, 7.2);
        g.coll(&m, w, 0.0, w + 13.0, 16.0, 8.3, true);
        let (sx, sz) = m.p(w + 11.0, 18.0);
        g.p.col(0x7a4a3a).prism(&tr(sx, 0.0, sz), 0.7, 0.5, 13.0, 8, false);
        g.coll(&m, w + 10.3, 17.3, w + 11.7, 18.7, 13.0, false);
    });
    // the yard: a netball court, hopscotch, a goal painted on the hall wall's side, the bike shed
    g.gbox_lines(c, 0xf2d23c, -24.0, -6.0, -4.0, 6.0, 0.1, 0.14);
    g.gline(c, 0xf2d23c, (-14.0, -6.0), (-14.0, 6.0), 0.1, 0.14);
    for k in 0..12 {
        let (a, b) = (k as f32 / 12.0 * TAU, (k + 1) as f32 / 12.0 * TAU);
        g.gline(c, 0xf2d23c, (-14.0 + a.cos() * 1.2, a.sin() * 1.2), (-14.0 + b.cos() * 1.2, b.sin() * 1.2), 0.1, 0.14);
    }
    for s in [-1.0f32, 1.0] {
        let (wx, wz) = c.p(-14.0 + s * 10.4, 0.0);
        let (rx, rz) = c.p(-14.0 + s * 10.1, 0.0);
        on_ground(g, wx, wz, |g| {
            g.p.col(0xe9e7df).prism(&tr(wx, 0.1, wz), 0.05, 0.05, 3.0, 6, false);
            g.p.col(0xd8762a).prism(&tr(rx, 3.0, rz), 0.24, 0.24, 0.04, 8, false);
            g.c.colliders.push(Collider { min_x: wx - 0.1, max_x: wx + 0.1, min_z: wz - 0.1, max_z: wz + 0.1, h: 3.0, los: false });
        });
    }
    for k in 0..6 {
        g.gbox_lines(c, 0xf2efe2, 6.0 + (k % 2) as f32 * 0.35, 8.0 + k as f32 * 0.8, 6.8 + (k % 2) as f32 * 0.35, 8.8 + k as f32 * 0.8, 0.05, 0.14);
    }
    let b = sub(c, 12.0, 24.0);
    let bb = g.level(&b, 0.0, 0.0, 14.0, 3.0);
    g.lifted(bb, |g| {
        for k in 0..4 {
            let x = k as f32 * 4.6;
            g.cbox(&b, 0x2c4a6a, x, 2.8, x + 0.1, 2.9, 0.0, 2.3);
            g.cbox(&b, 0x2c4a6a, x, 0.0, x + 0.1, 0.1, 0.0, 2.0);
        }
        g.lean_roof(&b, T_CORRUG, -0.3, 3.2, 14.2, -0.3, 2.0, 2.35);
        g.p.tex(T_CORRUG).quad([b.v(-0.3, 2.0, -0.3), b.v(14.2, 2.0, -0.3), b.v(14.2, 2.35, 3.2), b.v(-0.3, 2.35, 3.2)], [(0.0, 0.0), (4.8, 0.0), (4.8, 1.2), (0.0, 1.2)]);
        g.coll(&b, 0.0, 2.7, 14.0, 3.0, 2.3, false);
    });
    // two huts for the overflow, by the back fence
    for k in 0..2 {
        let t = sub(c, -27.0 + k as f32 * 13.0, 20.0);
        let tb = g.level(&t, 0.0, 0.0, 11.0, 6.0);
        g.lifted(tb, |g| {
            g.cbox(&t, 0xb9b5a4, 0.0, 0.0, 11.0, 6.0, 0.4, 3.2);
            g.cbox(&t, 0x55524c, -0.2, -0.2, 11.2, 6.2, 3.2, 3.35);
            for x in [1.2f32, 4.4, 7.6] {
                g.glass(&t, 0x2c3a44, x, -0.05, x + 2.2, 0.0, 1.5, 2.7);
            }
            g.cbox(&t, 0x2c4a6a, 10.0, -0.05, 10.8, 0.0, 0.4, 2.5);
            g.cbox(&t, 0x55524c, 0.3, 0.3, 10.7, 5.7, 0.0, 0.4);
            g.coll(&t, 0.0, 0.0, 11.0, 6.0, 3.3, true);
        });
    }
    let (x, z) = c.p(-18.0, -28.0);
    g.tree_kind(x, z, 9.0, 0);
    let (x, z) = c.p(24.0, -28.0);
    g.tree_kind(x, z, 8.0, 1);
}

fn field(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -31.0, -31.0, 31.0, 31.0, 0.12);
    for (a, b) in [((-30.5, -30.5), (-3.0, -30.5)), ((3.0, -30.5), (30.5, -30.5)), ((30.5, -30.5), (30.5, 30.5)), ((30.5, 30.5), (-30.5, 30.5)), ((-30.5, 30.5), (-30.5, -30.5))] {
        g.railing(c, a, b, 1.8, true);
    }
    pitch(g, c, 6.0, 26.0, 16.0);
    // a sprint track down the front: six lanes
    for k in 0..7 {
        let z = -26.0 + k as f32 * 1.22;
        g.gline(c, 0xe9e9e2, (-27.0, z), (27.0, z), 0.07, 0.15);
    }
    for x in [-27.0f32, 27.0] {
        g.gline(c, 0xe9e9e2, (x, -26.0), (x, -18.68), 0.07, 0.15);
    }
    for (x, z, h) in [(-28.0, 27.5, 10.0), (-12.0, 28.0, 12.0), (8.0, 28.0, 9.0), (27.0, 27.0, 11.0)] {
        let (wx, wz) = c.p(x, z);
        g.tree(wx, wz, h);
    }
    let (x, z) = c.p(20.0, -14.0);
    g.c.pickups.push((x, z));
}

fn pub_cell(g: &mut Gen, c: &F) {
    // the house on the front corner, its car park beside it
    g.pub_house(&sub(c, -27.0, -28.0));
    g.top(c, T_TARMAC, -12.0, -30.0, 30.0, -6.0, 0.115);
    for k in 0..6 {
        let x = -9.0 + k as f32 * 6.4;
        g.gline(c, 0xdcdcd4, (x + 3.2, -13.5), (x + 3.2, -7.5), 0.12, 0.14);
        if g.rng.chance(0.55) {
            let (wx, wz) = c.p(x, -10.5);
            g.c.parked.push((wx, wz, c.heading()));
        }
    }
    // beer garden behind the house
    g.top(c, T_GRASS, -30.0, -17.0, -13.0, -3.0, 0.13);
    g.boundary(c, 2, -30.0, -3.0, -13.0, -3.0, true);
    g.boundary(c, 2, -13.0, -17.0, -13.0, -3.0, true);
    for (x, z) in [(-26.0f32, -13.0f32), (-20.0, -12.0), (-23.0, -7.0)] {
        let (wx, wz) = c.p(x, z);
        g.prop(PropKind::Bench, wx, wz, c.heading() + if x < -22.0 { 0.3 } else { PI / 2.0 }, 0x6b5236);
        // parasol
        on_ground(g, wx + 0.9, wz + 0.2, |g| {
            g.p.col(0x8a8f94).prism(&tr(wx + 0.9, 0.0, wz + 0.2), 0.03, 0.03, 2.3, 5, false);
            g.p.col([0x2a6a44, 0xb8322a, 0x1d3a8a][(x.abs() as usize) % 3]).prism(&tr(wx + 0.9, 2.05, wz + 0.2), 1.5, 0.05, 0.5, 8, false);
        });
    }
    // the bowling green and its pavilion: a square of mown turf in a low hedge
    g.top(c, T_GRASS, -30.0, 2.0, 30.0, 30.0, 0.12);
    g.top(c, T_FIELD, -25.0, 6.0, 7.0, 27.0, 0.17);
    g.gbox_lines(c, 0x3b2f22, -25.6, 5.4, 7.6, 27.6, 0.5, 0.15);
    for (a, b) in [((-28.0, 3.0), (10.0, 3.0)), ((-28.0, 29.6), (10.0, 29.6))] {
        g.boundary(c, 1, a.0, a.1, b.0, a.1, true);
    }
    g.boundary(c, 1, -28.0, 3.0, -28.0, 29.6, true);
    let p = sub(c, 13.0, 9.0);
    let pb = g.level(&p, 0.0, 0.0, 14.0, 6.0);
    g.lifted(pb, |g| {
        g.boxw(&p, T_FENCE, 0.0, 0.0, 14.0, 6.0, 0.0, 2.7);
        // faces the green (local -x of the block): veranda posts along that side
        g.gable_roof(&p, T_FELT, T_FENCE, 0.0, -1.6, 14.0, 6.0, 2.7, 1.5, 0.3);
        for k in 0..5 {
            g.cbox(&p, 0xe9e7df, k as f32 * 3.45, -1.6, k as f32 * 3.45 + 0.12, -1.48, 0.0, 2.5);
        }
        g.glass(&p, 0x2c3a44, 1.5, -0.05, 6.0, 0.0, 1.0, 2.1);
        g.cbox(&p, 0x2f4f3a, 8.0, -0.05, 9.0, 0.0, 0.0, 2.1);
        g.coll(&p, 0.0, 0.0, 14.0, 6.0, 3.5, true);
    });
    let (x, z) = c.p(-11.0, -29.0);
    on_ground(g, x, z, |g| {
        // the sign on its post by the road
        g.p.col(0x1a1a1c).prism(&tr(x, 0.0, z), 0.07, 0.07, 4.2, 6, false);
        g.p.col(0x14201a).cuboid_m(&c.mat(-11.0, 3.6, -29.0), v3(1.0, 1.2, 0.08), (1.0, 1.0, 1.0));
        g.p.col(0xd9b55a).cuboid_m(&c.mat(-11.0, 3.6, -29.0), v3(0.7, 0.8, 0.1), (1.0, 1.0, 1.0));
        g.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: 4.0, los: false });
    });
    let (x, z) = c.p(-29.0, -29.5);
    g.phone_box(x, z);
    let (x, z) = c.p(22.0, -20.0);
    g.c.pickups.push((x, z));
}

/// A parade of shops on an estate: the chippy first, flats over, parking in front and a
/// patch of worn grass behind with the bottle banks.
fn shops(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -30.0, -30.0, 30.0, -16.0, 0.115);
    for k in 0..8 {
        let x = -21.0 + k as f32 * 6.0;
        g.gline(c, 0xdcdcd4, (x + 3.0, -29.5), (x + 3.0, -24.0), 0.12, 0.14);
        if g.rng.chance(0.4) {
            let (wx, wz) = c.p(x, -26.7);
            g.c.parked.push((wx, wz, c.heading() + PI));
        }
    }
    g.parade(&sub(c, -24.0, -14.0), 8, 1, Some(F_SHOP_CHIPPY), &super::shopfronts::ESTATE_SHOPS);
    g.top(c, T_GRASS, -30.0, 2.0, 30.0, 30.0, 0.12);
    g.garage_row(&sub(c, -26.0, 20.0), 3, true);
    for (k, col) in [0x2f6a3f, 0x6a4a2a, 0xdedede].iter().enumerate() {
        let (x, z) = c.p(22.0 + k as f32 * 2.6, -1.0);
        on_ground(g, x, z, |g| {
            g.p.col(*col).prism(&tr(x, -0.5, z), 1.1, 0.9, 2.5, 8, true);
            g.c.colliders.push(Collider { min_x: x - 1.0, max_x: x + 1.0, min_z: z - 1.0, max_z: z + 1.0, h: 2.0, los: false });
        });
    }
    let (x, z) = c.p(-28.0, -18.0);
    g.phone_box(x, z);
    let (x, z) = c.p(26.5, -18.5);
    g.prop(PropKind::Postbox, x, z, 0.0, 0xc01c1c);
    for (x, z, h) in [(14.0, 22.0, 9.0), (24.0, 14.0, 7.5)] {
        let (wx, wz) = c.p(x, z);
        g.tree(wx, wz, h);
    }
    let (x, z) = c.p(8.0, 10.0);
    g.c.pickups.push((x, z));
}

// ---------------------------------------------------------------------------------------------
// The pier
// ---------------------------------------------------------------------------------------------

/// The pier: a planked deck on iron legs from the promenade out over the sands, lamps and seats
/// down it and a pavilion of amusements on the head (`world::pier_deck` is its walking surface).
pub(super) fn pier(g: &mut Gen, cz: f32) {
    let (y, half, head) = (PIER_Y, PIER_HALF, PIER_HEAD_HALF);
    let (tu, tv) = tile_m(T_FENCE);
    let plank = |g: &mut Gen, x0: f32, x1: f32, hw: f32, y0: f32, y1: f32| {
        g.p.tex(T_FENCE).quad([v3(x0, y0, cz + hw), v3(x1, y1, cz + hw), v3(x1, y1, cz - hw), v3(x0, y0, cz - hw)], [((cz + hw) / tu, x0 / tv), ((cz + hw) / tu, x1 / tv), ((cz - hw) / tu, x1 / tv), ((cz - hw) / tu, x0 / tv)]);
        g.p.col(0x3d3228).cuboid(v3((x0 + x1) / 2.0, (y0 + y1) / 2.0 - 0.22, cz), v3(x1 - x0, 0.36, 2.0 * hw));
    };
    // the ramp up from the promenade, the neck, the head
    plank(g, BEACH0, BEACH0 + 16.0, half, PAVE_Y, y);
    plank(g, BEACH0 + 16.0, PIER_HEAD, half, y, y);
    plank(g, PIER_HEAD, PIER_END, head, y, y);
    // legs in pairs, braced
    let mut x = BEACH0 + 10.0;
    while x < PIER_END {
        let hw = if x > PIER_HEAD { head } else { half } - 0.5;
        let foot = ground_y(x, cz) - 1.2;
        for s in [-1.0f32, 1.0] {
            g.p.col(0x2c2f33).prism(&tr(x, foot, cz + s * hw), 0.16, 0.14, y - foot - 0.3, 6, false);
        }
        g.p.col(0x2c2f33).cuboid(v3(x, y - 0.9, cz), v3(0.12, 0.12, 2.0 * hw));
        x += 8.0;
    }
    // white railings both sides, and solid to walk into
    let rail = |g: &mut Gen, x0: f32, x1: f32, z: f32, y0: f32, y1: f32| {
        for h in [0.55f32, 1.05] {
            g.p.col(0xf0f0ec).quad2([v3(x0, y0 + h - 0.03, z), v3(x1, y1 + h - 0.03, z), v3(x1, y1 + h + 0.03, z), v3(x0, y0 + h + 0.03, z)], [(0.0, 0.0); 4]);
        }
        let n = ((x1 - x0) / 2.0).round().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            g.p.col(0xf0f0ec).cuboid(v3(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + 0.55, z), v3(0.07, 1.1, 0.07));
        }
        g.c.colliders.push(Collider { min_x: x0, max_x: x1, min_z: z - 0.1, max_z: z + 0.1, h: 4.0, los: false });
    };
    for s in [-1.0f32, 1.0] {
        rail(g, BEACH0 + 0.6, BEACH0 + 16.0, cz + s * half, PAVE_Y, y);
        rail(g, BEACH0 + 16.0, PIER_HEAD, cz + s * half, y, y);
        rail(g, PIER_HEAD, PIER_END, cz + s * head, y, y);
        // across the step where the head widens, and the seaward end
        for (x, z0, z1) in [(PIER_HEAD, half, head)] {
            let (za, zb) = (cz + s * z0, cz + s * z1);
            for h in [0.55f32, 1.05] {
                g.p.col(0xf0f0ec).quad2([v3(x, y + h - 0.03, za), v3(x, y + h - 0.03, zb), v3(x, y + h + 0.03, zb), v3(x, y + h + 0.03, za)], [(0.0, 0.0); 4]);
            }
            g.c.colliders.push(Collider { min_x: x - 0.1, max_x: x + 0.1, min_z: za.min(zb), max_z: za.max(zb), h: 4.0, los: false });
        }
    }
    for h in [0.55f32, 1.05] {
        g.p.col(0xf0f0ec).quad2([v3(PIER_END, y + h - 0.03, cz - head), v3(PIER_END, y + h - 0.03, cz + head), v3(PIER_END, y + h + 0.03, cz + head), v3(PIER_END, y + h + 0.03, cz - head)], [(0.0, 0.0); 4]);
    }
    // the gateway on the promenade: two kiosks, a beam with the name, bollards to keep motors off
    let f = F::new(BEACH0 - 0.6, cz, 3);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = (s * (half + 0.2), s * (half + 3.0));
        g.cbox(&f, 0xf2efe2, x0.min(x1), -1.4, x0.max(x1), 1.4, 0.1, 3.0);
        g.cbox(&f, 0xb8322a, x0.min(x1) - 0.15, -1.55, x0.max(x1) + 0.15, 1.55, 3.0, 3.18);
        let (kx, kz) = f.p((x0 + x1) / 2.0, 0.0);
        g.p.col(0x2c4a6a).prism(&(tr(kx, 3.18, kz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()), 2.2, 0.05, 1.7, 4, false);
        g.cbox(&f, 0x15161a, x0.min(x1) + 0.4, -1.44, x0.max(x1) - 0.4, -1.4, 1.1, 2.3);
        g.coll(&f, x0.min(x1), -1.4, x0.max(x1), 1.4, 3.2, false);
    }
    g.cbox(&f, 0x2c4a6a, -half - 0.2, -0.2, half + 0.2, 0.2, 3.6, 4.5);
    g.sign(&f, "SKELBY PIER", 0.0, 3.82, -0.22, 0.07, 0xf2d23c);
    for s in [-1.0f32, 1.0] {
        let (bx, bz) = f.p(s * 1.2, -1.0);
        g.p.col(0x1c1c1e).prism(&tr(bx, 0.1, bz), 0.12, 0.1, 0.95, 8, true);
        g.c.colliders.push(Collider { min_x: bx - 0.14, max_x: bx + 0.14, min_z: bz - 0.14, max_z: bz + 0.14, h: 1.0, los: false });
    }
    // lamps and seats down the neck
    let mut x = BEACH0 + 22.0;
    let mut k = 0;
    while x < PIER_HEAD - 4.0 {
        let s = if k % 2 == 0 { -1.0 } else { 1.0 };
        let z = cz + s * (half - 0.35);
        g.p.col(0x2c4a6a).prism(&tr(x, y, z), 0.07, 0.05, 3.2, 6, false);
        g.p.lamp.ball(v3(x, y + 3.35, z), v3(0.24, 0.24, 0.24), 8, 5, pal_uv(0xfff0c8));
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(x, y + 3.1, z), dir: v3(0.0, -1.0, 0.0), color: 0xfff0c8, power: 0.3 });
        g.p.col(0x6b5236).cuboid(v3(x + 3.0, y + 0.45, cz - s * (half - 0.5)), v3(1.8, 0.08, 0.45));
        g.p.col(0x6b5236).cuboid(v3(x + 3.0, y + 0.75, cz - s * (half - 0.3)), v3(1.8, 0.4, 0.06));
        g.p.col(0x2c2f33).cuboid(v3(x + 3.0, y + 0.22, cz - s * (half - 0.5)), v3(1.6, 0.44, 0.06));
        x += 11.0;
        k += 1;
    }
    // the pavilion: amusements on the landward front, a pitched roof with a turret at each corner
    let p = F::new(PIER_HEAD + 8.0, cz + 7.0, 2);
    g.lifted(y, |g| {
        let (w, d, h) = (14.0, 20.0, 5.0);
        g.fac(&p, F_ARCADE, (6.0, 0.0), (0.0, 0.0), 0.0, 4.2, false);
        g.fac(&p, F_BINGO, (12.0, 0.0), (6.0, 0.0), 0.0, 4.2, false);
        g.cbox(&p, 0xf2efe2, 12.0, 0.0, 14.0, 0.3, 0.0, 4.2);
        g.cbox(&p, 0xf2efe2, 0.0, 0.0, w, 0.3, 4.2, h);
        g.cbox(&p, 0xf2efe2, 0.0, 0.3, w, d, 0.0, h);
        g.gable_roof(&p, T_SLATE, T_FENCE, 0.0, 0.0, w, d, h, 3.4, 0.4);
        for (x, z) in [(0.0f32, 0.0f32), (w, 0.0), (0.0, d), (w, d)] {
            let (wx, wz) = p.p(x, z);
            g.p.col(0xf2efe2).prism(&tr(wx, 0.0, wz), 1.1, 1.1, h + 1.6, 8, false);
            g.p.col(0x2c4a6a).prism(&tr(wx, h + 1.6, wz), 1.35, 0.04, 2.6, 8, false);
        }
        let (fx, fz) = p.p(w / 2.0, d / 2.0);
        g.p.col(0xdedede).prism(&tr(fx, h + 3.4, fz), 0.05, 0.04, 5.0, 5, false);
        g.p.col(0xb8322a).cuboid(v3(fx, h + 7.9, fz + 0.7), v3(0.04, 0.8, 1.4));
        g.coll(&p, 0.0, 0.0, w, d, h + 3.0, true);
    });
}

// ---------------------------------------------------------------------------------------------
// The moors and the fair
// ---------------------------------------------------------------------------------------------

/// What stands on the middle of a moor cell.
pub(super) fn moor_top(g: &mut Gen, kind: Kind, cx: f32, cz: f32) {
    match kind {
        Kind::Mast => mast(g, cx, cz),
        Kind::Trig => trig(g, cx, cz),
        Kind::EngineHouse => engine_house(g, cx, cz),
        _ => {}
    }
}

pub(crate) const MAST_H: f32 = 74.0;

fn mast(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    // the track up from the lane, the compound and the transmitter hut
    g.top(&f, T_COBBLE, -1.6, -34.0, 1.6, -9.0, 0.06);
    for (a, b) in [((-9.0, -9.0), (-2.0, -9.0)), ((2.0, -9.0), (9.0, -9.0)), ((9.0, -9.0), (9.0, 9.0)), ((9.0, 9.0), (-9.0, 9.0)), ((-9.0, 9.0), (-9.0, -9.0))] {
        g.railing(&f, a, b, 2.2, true);
    }
    let h = sub(&f, 2.5, 2.0);
    let hb = g.level(&h, 0.0, 0.0, 5.5, 4.0);
    g.lifted(hb, |g| {
        g.boxw(&h, T_BRICK_BUFF, 0.0, 0.0, 5.5, 4.0, 0.0, 3.0);
        g.flat_roof(&h, 0x55524c, -0.05, -0.05, 5.55, 4.05, 3.0, 0.12);
        g.cbox(&h, 0x4d5952, 1.0, -0.05, 2.0, 0.0, 0.0, 2.1);
        g.coll(&h, 0.0, 0.0, 5.5, 4.0, 3.0, true);
    });
    on_ground(g, cx, cz, |g| {
        g.p.col(0x8d8b84).cuboid(v3(cx, 0.2, cz), v3(3.0, 0.6, 3.0));
        // the mast in red and white bands, a cluster of aerials near the top, lights
        let n = 10;
        let sec: Vec<(f32, f32, f32, f32)> = (0..=n).map(|k| (0.5 + k as f32 / n as f32 * (MAST_H - 0.5), 0.75, 0.75, 0.0)).collect();
        g.p.solid.tube(&tr(cx, 0.0, cz), &sec, 3, |s, _| Some(pal_uv(if s % 2 == 0 { 0xb8322a } else { 0xe8e6de })), (None, None));
        g.p.col(0xe8e6de).prism(&tr(cx, MAST_H, cz), 0.5, 0.42, 9.0, 8, true);
        for (k, y) in [48.0f32, 54.0, 60.0, 66.0].iter().enumerate() {
            let a = k as f32 * 1.9;
            let m = tr(cx + a.cos() * 1.3, *y, cz + a.sin() * 1.3) * UnitQuaternion::from_euler_angles(0.0, -a + PI / 2.0, PI / 2.0).to_homogeneous();
            g.p.col(0xdcdad2).prism(&m, 0.9, 0.9, 0.5, 10, true);
        }
        for y in [MAST_H * 0.5, MAST_H + 9.2] {
            g.p.glow(0xff3030).cuboid(v3(cx, y, cz), v3(0.5, 0.5, 0.5));
        }
        // stays to three anchors, at two heights
        for k in 0..3 {
            let a = k as f32 / 3.0 * TAU + 0.5;
            let (ax, az) = (cx + a.cos() * 30.0, cz + a.sin() * 30.0);
            let anchor = v3(ax, ground_y(ax, az) - g.lift + 0.3, az);
            g.p.col(0x8d8b84).cuboid(anchor, v3(1.0, 0.8, 1.0));
            for top in [MAST_H * 0.55, MAST_H * 0.95] {
                let (p, q) = (anchor, v3(cx, top, cz));
                let side = v3(-a.sin(), 0.0, a.cos()) * 0.035;
                g.p.col(0x2a2c2e).quad2([p - side, q - side, q + side, p + side], [(0.0, 0.0); 4]);
                g.p.col(0x2a2c2e).quad2([p - v3(0.0, 0.035, 0.0), q - v3(0.0, 0.035, 0.0), q + v3(0.0, 0.035, 0.0), p + v3(0.0, 0.035, 0.0)], [(0.0, 0.0); 4]);
            }
            g.c.colliders.push(Collider { min_x: ax - 0.5, max_x: ax + 0.5, min_z: az - 0.5, max_z: az + 0.5, h: ground_y(ax, az) - g.lift + 0.7, los: false });
        }
        g.c.colliders.push(Collider { min_x: cx - 1.5, max_x: cx + 1.5, min_z: cz - 1.5, max_z: cz + 1.5, h: MAST_H, los: true });
    });
}

fn trig(g: &mut Gen, cx: f32, cz: f32) {
    on_ground(g, cx, cz, |g| {
        let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        g.p.col(0x8d8b84).cuboid(v3(cx, 0.05, cz), v3(1.5, 0.3, 1.5));
        g.p.col(0xdedcd2).prism(&(tr(cx, 0.2, cz) * quarter), 0.42, 0.28, 1.25, 4, true);
        g.p.col(0x7a7f6a).cuboid(v3(cx, 1.47, cz), v3(0.12, 0.04, 0.12));
        g.c.colliders.push(Collider { min_x: cx - 0.4, max_x: cx + 0.4, min_z: cz - 0.4, max_z: cz + 0.4, h: 1.4, los: false });
    });
    // a walkers' cairn beside it and a windbreak of piled stone
    let (kx, kz) = (cx + 6.0, cz - 3.0);
    on_ground(g, kx, kz, |g| {
        for (k, r) in [1.5f32, 1.15, 0.8, 0.45].iter().enumerate() {
            g.p.solid.ball(v3(kx + (k as f32 * 0.13).sin() * 0.2, 0.2 + k as f32 * 0.5, kz), v3(*r, 0.45, *r * 0.9), 7, 4, pal_uv([0x6e6a60, 0x77736a, 0x66625a, 0x7d796f][k]));
        }
        g.c.colliders.push(Collider { min_x: kx - 1.2, max_x: kx + 1.2, min_z: kz - 1.2, max_z: kz + 1.2, h: 1.8, los: false });
    });
    let f = F::new(cx - 7.0, cz + 4.0, 0);
    let b = g.level(&f, -3.0, -0.4, 3.0, 0.4);
    g.lifted(b, |g| {
        g.tblock(&f, T_STONE, -3.0, -0.4, 3.0, 0.4, -0.5, 1.0);
        g.tblock(&f, T_STONE, -3.0, 0.4, -2.2, 3.0, -0.5, 0.9);
        g.coll(&f, -3.0, -0.4, 3.0, 0.4, 1.0, false);
    });
}

fn engine_house(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx - 4.0, cz - 5.5, 0);
    let base = g.level(&f, 0.0, 0.0, 8.0, 11.0);
    g.lifted(base, |g| {
        // roofless shell: thick walls with the tall bob opening in the front and windows in
        // the sides, broken off unevenly at the top
        let t = 1.0;
        let piece = |g: &mut Gen, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32| g.tblock(&f, T_STONE, x0, z0, x1, z1, y0, y1);
        // front (north): two jambs and what is left of the arch
        piece(g, 0.0, 0.0, 2.6, t, -1.0, 12.5);
        piece(g, 5.4, 0.0, 8.0, t, -1.0, 13.6);
        piece(g, 2.6, 0.0, 5.4, t, 9.2, 11.4);
        piece(g, 2.6, 0.0, 5.4, t, -1.0, 1.0);
        // back gable
        piece(g, 0.0, 11.0 - t, 8.0, 11.0, -1.0, 11.0);
        piece(g, 2.0, 11.0 - t, 6.0, 11.0, 11.0, 13.2);
        piece(g, 3.2, 11.0 - t, 4.8, 11.0, 13.2, 14.6);
        // sides with window gaps on two floors
        for (x0, x1, top) in [(0.0, t, 12.0), (8.0 - t, 8.0, 9.4)] {
            piece(g, x0, t, x1, 3.6, -1.0, top);
            piece(g, x0, 5.0, x1, 7.2, -1.0, top - 1.2);
            piece(g, x0, 8.6, x1, 11.0 - t, -1.0, top + 0.6);
            for (z0, z1) in [(3.6, 5.0), (7.2, 8.6)] {
                piece(g, x0, z0, x1, z1, -1.0, 2.2);
                piece(g, x0, z0, x1, z1, 4.6, 6.6);
                piece(g, x0, z0, x1, z1, 8.6, top - 1.6);
            }
        }
        g.cbox(&f, 0x55504a, t, t, 8.0 - t, 11.0 - t, -0.2, 0.25);
        g.coll(&f, 0.0, 0.0, 8.0, t, 12.0, true);
        g.coll(&f, 0.0, 11.0 - t, 8.0, 11.0, 12.0, true);
        g.coll(&f, 0.0, 0.0, t, 11.0, 12.0, true);
        g.coll(&f, 8.0 - t, 0.0, 8.0, 11.0, 10.0, true);
    });
    // the stack beside it, round and tapering, its top course gone
    let (sx, sz) = (cx + 9.0, cz + 2.0);
    on_ground(g, sx, sz, |g| {
        // rubble stone like the house, a square plinth, and the top in brick (as they finished
        // them), with a band of stone below it
        g.tblock(&F::new(sx, sz, 0), T_STONE, -2.1, -2.1, 2.1, 2.1, -1.0, 1.6);
        let stone: Vec<(f32, f32)> = (0..=6).map(|k| (1.6 + k as f32 / 6.0 * 16.4, 1.9 - 0.62 * k as f32 / 6.0)).collect();
        g.shaft(T_STONE, sx, sz, &stone, 14);
        g.shaft(T_STONE, sx, sz, &[(18.0, 1.28), (18.0, 1.4), (18.4, 1.4), (18.4, 1.28)], 14);
        g.shaft(T_BRICK, sx, sz, &[(18.4, 1.28), (21.7, 1.14)], 14);
        g.p.col(0x1c1c1e).prism(&tr(sx, 21.6, sz), 0.8, 0.8, 0.1, 10, true);
        g.c.colliders.push(Collider { min_x: sx - 1.7, max_x: sx + 1.7, min_z: sz - 1.7, max_z: sz + 1.7, h: 22.0, los: true });
    });
    // spoil heaps of shale and stone, a capped shaft in a fence
    for (k, (x, z, r)) in [(cx - 16.0, cz + 10.0, 7.0f32), (cx - 21.0, cz - 2.0, 5.0), (cx + 4.0, cz + 19.0, 6.0)].into_iter().enumerate() {
        on_ground(g, x, z, |g| {
            g.heap(T_BANK, x, z, r, r * 0.85, r * 0.4, k as u32);
            g.c.colliders.push(Collider { min_x: x - r * 0.6, max_x: x + r * 0.6, min_z: z - r * 0.5, max_z: z + r * 0.5, h: r * 0.3, los: false });
        });
    }
    let s = F::new(cx + 3.0, cz - 17.0, 0);
    for (a, b) in [((-3.0, -3.0), (3.0, -3.0)), ((3.0, -3.0), (3.0, 3.0)), ((3.0, 3.0), (-3.0, 3.0)), ((-3.0, 3.0), (-3.0, -3.0))] {
        g.railing(&s, a, b, 1.4, true);
    }
    on_ground(g, cx + 3.0, cz - 17.0, |g| g.p.col(0x8d8b84).cuboid(v3(cx + 3.0, 0.15, cz - 17.0), v3(3.6, 0.3, 3.6)));
}

/// The fair field: wagons drawn up along the back hedge, cobs on a tether line, traps, stalls
/// and a tea tent, motors and trailers by the gate.
pub(super) fn fair(g: &mut Gen, cx: f32, cz: f32) {
    // bow-tops along the north hedge
    for (k, x) in [-18.0f32, -2.0, 15.0].iter().enumerate() {
        let (wx, wz) = (cx + x, cz - 22.0 + (k % 2) as f32 * 2.0);
        on_ground(g, wx, wz, |g| {
            let m = tr(wx + 1.6, 0.0, wz);
            for part in crate::meshgen::vardo_models() {
                g.p.tex(T_VARDO).append(&part.geo, &m);
            }
            let f = F::new(wx, wz, 0);
            g.coll(&f, -0.3, -1.15, 4.4, 1.15, 3.2, true);
            g.coll(&f, 4.2, -2.6, 5.6, -1.0, 1.2, false);
        });
    }
    // cobs tethered in a line down the middle for the dealers to look over
    for k in 0..5 {
        let coat = [0u8, 2, 1, 0, 3][k];
        let (x, z) = (cx - 16.0 + k as f32 * 8.0, cz - 2.0 + (k % 2) as f32 * 1.5);
        g.horse(HorseSpot { x, z, yaw: 0.4 + k as f32 * 1.3, coat, scale: [1.0, 0.92, 1.04, 0.88, 0.97][k], roam: 0.0, home: false, mare: false });
    }
    // two traps stood on their props
    for (x, z, yaw) in [(cx + 22.0, cz - 8.0, 0.3f32), (cx + 19.0, cz + 2.0, -0.5)] {
        on_ground(g, x, z, |g| {
            g.scenery(T_CART, crate::meshgen::cart_models(), x, z, yaw);
            g.c.colliders.push(Collider { min_x: x - 1.2, max_x: x + 1.2, min_z: z - 1.2, max_z: z + 1.2, h: 1.4, los: false });
        });
    }
    // stalls of harness and tack, and the tea tent
    for (k, (x, z)) in [(-20.0f32, 12.0f32), (-13.0, 14.0), (-6.0, 12.5)].iter().enumerate() {
        let (wx, wz) = (cx + x, cz + z);
        on_ground(g, wx, wz, |g| {
            g.model0(PropModel::Stall, wx, wz, k as f32 * 0.2 - 0.2);
            g.c.colliders.push(Collider { min_x: wx - 0.9, max_x: wx + 0.9, min_z: wz - 0.6, max_z: wz + 0.6, h: 1.2, los: false });
        });
    }
    let f = F::new(cx + 8.0, cz + 14.0, 0);
    let tb = g.level(&f, 0.0, 0.0, 9.0, 6.0);
    g.lifted(tb, |g| {
        for s in 0..9 {
            let (xa, xb) = (s as f32, s as f32 + 1.0);
            let hex = if s % 2 == 0 { 0xc8281e } else { 0xf0efe8 };
            g.p.col(hex).quad2([f.v(xa, 2.1, 0.0), f.v(xb, 2.1, 0.0), f.v(xb, 3.3, 3.0), f.v(xa, 3.3, 3.0)], [(0.0, 0.0); 4]);
            g.p.col(hex).quad2([f.v(xa, 3.3, 3.0), f.v(xb, 3.3, 3.0), f.v(xb, 2.1, 6.0), f.v(xa, 2.1, 6.0)], [(0.0, 0.0); 4]);
            g.p.col(hex).quad2([f.v(xa, 0.0, 6.0), f.v(xb, 0.0, 6.0), f.v(xb, 2.1, 6.0), f.v(xa, 2.1, 6.0)], [(0.0, 0.0); 4]);
        }
        for (x, z, h) in [(0.0f32, 0.0f32, 2.1f32), (9.0, 0.0, 2.1), (4.5, 3.0, 3.3), (0.0, 3.0, 3.3), (9.0, 3.0, 3.3)] {
            g.cbox(&f, 0x9a8a6a, x - 0.05, z - 0.05, x + 0.05, z + 0.05, 0.0, h);
        }
        g.cbox(&f, 0x7a5a3a, 1.0, 1.2, 8.0, 2.0, 0.78, 0.86);
        g.coll(&f, 0.0, 5.8, 9.0, 6.0, 2.1, false);
        g.coll(&f, 1.0, 1.2, 8.0, 2.0, 0.9, false);
    });
    // bunting from the tent to a pole, hay for sale, a trough
    g.washing(&WORLD, (cx + 8.0, cz + 14.0), (cx - 4.0, cz + 6.0), 3.0);
    for k in 0..4 {
        let (x, z) = (cx - 24.0 + (k % 2) as f32 * 1.5, cz + 22.0 - k as f32 * 1.4);
        on_ground(g, x, z, |g| g.model0(PropModel::RoundBale, x, z, 0.0));
    }
    g.c.colliders.push(Collider { min_x: cx - 25.0, max_x: cx - 21.6, min_z: cz + 17.0, max_z: cz + 23.0, h: ground_y(cx - 24.0, cz + 20.0) + 1.3, los: false });
    // dealers' motors inside the gate
    for k in 0..4 {
        if g.rng.chance(0.8) {
            g.c.parked.push((cx + 4.0 + k as f32 * 5.0, cz + 25.0, PI / 2.0 + g.rng.range(-0.2, 0.2)));
        }
    }
    g.c.pickups.push((cx + 2.0, cz + 6.0));
}

/// The floor of a folly standing in frame `f`: the highest ground under it.
pub(super) fn folly_base(f: &F) -> f32 {
    let mut h = f32::MIN;
    for i in 0..=4 {
        for j in 0..=4 {
            let (x, z) = f.p(-2.55 + 5.1 * i as f32 / 4.0, -2.55 + 5.1 * j as f32 / 4.0);
            h = h.max(ground_y(x, z));
        }
    }
    h
}

/// The shooting box on The Quarry's south-west shoulder (a `folly`, `core/MAP.md`): a little
/// late-18th-century prospect house, square, of coursed dressed sandstone on a plinth, with a
/// moulded cornice and a square stone ogee dome with a ball finial; a doorway in the front (its
/// `face`, down the hill) and a window in each other wall. As it was in the 1990s: the door and
/// shutters long gone, dark inside, the weather vane bent. Its terrace is a `pitch` area.
pub(super) fn folly(g: &mut Gen, cx: f32, cz: f32, face: [f32; 2]) {
    const H: f32 = 2.25;
    const T: f32 = 0.4;
    const Y0: f32 = 0.45;
    const Y1: f32 = 3.4;
    let f = F::facing(cx, cz, face);
    let base = folly_base(&f);
    g.lifted(base, |g| {
        let st = T_PRISON_STONE;
        // the plinth
        g.tblock(&f, st, -H - 0.3, -H - 0.3, H + 0.3, H + 0.3, -1.2, Y0);
        let inner = H - T;
        // (half-width, sill, head) of the doorway and the windows
        let door = (0.55, Y0, 2.6);
        let win = (0.42, 1.35, 2.45);
        // front (-z): the doorway
        for (x0, x1) in [(-H, -door.0), (door.0, H)] {
            g.tblock(&f, st, x0, -H, x1, -inner, Y0, Y1);
        }
        g.tblock(&f, st, -door.0, -H, door.0, -inner, door.2, Y1);
        // back (+z) and the two sides: a window each
        g.tblock(&f, st, -H, inner, -win.0, H, Y0, Y1);
        g.tblock(&f, st, win.0, inner, H, H, Y0, Y1);
        g.tblock(&f, st, -win.0, inner, win.0, H, Y0, win.1);
        g.tblock(&f, st, -win.0, inner, win.0, H, win.2, Y1);
        for (x0, x1) in [(-H, -inner), (inner, H)] {
            g.tblock(&f, st, x0, -inner, x1, -win.0, Y0, Y1);
            g.tblock(&f, st, x0, win.0, x1, inner, Y0, Y1);
            g.tblock(&f, st, x0, -win.0, x1, win.0, Y0, win.1);
            g.tblock(&f, st, x0, -win.0, x1, win.0, win.2, Y1);
        }
        // the dark inside and its floor of flags
        g.cbox(&f, 0x1a1814, -inner + 0.02, -inner + 0.02, inner - 0.02, inner - 0.02, Y0, Y1 - 0.05);
        g.cbox(&f, 0x6e6658, -inner, -inner, inner, inner, Y0 - 0.05, Y0 + 0.02);
        // the moulded cornice: a band and a projecting course over it
        g.tblock(&f, st, -H - 0.06, -H - 0.06, H + 0.06, H + 0.06, Y1, Y1 + 0.16);
        g.tblock(&f, st, -H - 0.22, -H - 0.22, H + 0.22, H + 0.22, Y1 + 0.16, Y1 + 0.34);
        // the square ogee dome: swelling, then drawn in to a neck (half-widths by height)
        let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        let prof = [(0.0, 2.05), (0.35, 2.08), (0.7, 1.9), (1.0, 1.55), (1.25, 1.1), (1.45, 0.7), (1.65, 0.42), (1.85, 0.24), (2.0, 0.16)];
        let y = Y1 + 0.34;
        for w in prof.windows(2) {
            let ((ya, ra), (yb, rb)) = (w[0], w[1]);
            let m = f.mat(0.0, y + ya, 0.0) * quarter;
            g.p.col(0xa8987a).prism(&m, ra * std::f32::consts::SQRT_2, rb * std::f32::consts::SQRT_2, yb - ya, 4, true);
        }
        // the ball finial on its neck, and what is left of the vane
        let (fx, fz) = f.p(0.0, 0.0);
        g.p.col(0xa8987a).prism(&tr(fx, y + 2.0, fz), 0.1, 0.1, 0.25, 8, true);
        g.p.solid.ball(v3(fx, y + 2.45, fz), v3(0.24, 0.24, 0.24), 8, 6, pal_uv(0xa8987a));
        g.p.col(0x2a2a28).prism(&tr(fx, y + 2.65, fz), 0.02, 0.02, 0.7, 4, true);
        let bent = tr(fx + 0.12, y + 3.25, fz) * UnitQuaternion::from_euler_angles(0.0, 0.6, 0.9).to_homogeneous();
        g.p.col(0x2a2a28).cuboid_m(&bent, v3(0.5, 0.03, 0.12), (1.0, 1.0, 1.0));
        g.coll(&f, -H - 0.3, -H - 0.3, H + 0.3, H + 0.3, Y1 + 2.4, true);
    });
}

#[cfg(test)]
pub(crate) mod tests;
