//! The pubs (`places/pub.rs`): the house on the front corner of its site, its car
//! park beside it, the beer garden behind it (`garden.rs`; with the outdoor screen where the pub
//! has one), the bowling green and its pavilion, the sign on its post by the road.
//!
//! The house has a front on every side anyone sees: the bar's windows and door to the road under
//! the fascia with the pub's name, the same to the car park on the side it looks over and to the
//! beer garden at the back, and on the other gable a window up and down and an old painted sign
//! faded into the brick; its windows are lit after dark (`dress::front_light`). Its sign hangs
//! out over the pavement from a bracket on the front, and stands again on a post by the road,
//! each with a painting of its own made up from the name (`painting`).
use super::places::sub;
use super::*;

/// The pubs whose beer garden has the outdoor screen.
pub const SCREENS: &[&str] = &["The Drovers Arms"];

/// The beer garden on a pub's site, in the site's frame (`F::facing`: front at local z = -32,
/// x along it): behind the house (`pub_cell`), fenced round, its gate by the car park.
pub const GARDEN: (f32, f32, f32, f32) = (-30.0, -17.0, -13.0, -3.0);
/// The picnic benches: the middle of each table (its length along x).
pub const TABLES: [(f32, f32); 3] = [(-26.0, -11.5), (-17.6, -11.5), (-21.8, -14.6)];
/// Half the length of a table, and how far from its middle line each bench's seat is.
pub const TABLE_HALF: f32 = 0.9;
pub const BENCH_OFF: f32 = 0.62;
/// The screen: the middle of its face (x, z), the height of its middle, and its width and
/// height (it faces local -z, towards the house and the tables).
pub const SCREEN: (f32, f32, f32) = (-21.8, -3.62, 2.35);
pub const SCREEN_W: f32 = 2.6;
pub const SCREEN_H: f32 = 1.5;

/// Does this pub have the screen?
pub fn has_screen(name: &str) -> bool {
    SCREENS.contains(&name)
}

/// A frame on the wall of a building from `a` to `b` (points of `f`): x along it, the wall's
/// face at z = 0 looking to local -z, outwards when the walls are taken round the building
/// anticlockwise in its frame ((0, 0), (w, 0), (w, d), (0, d)).
fn wall_frame(f: &F, a: (f32, f32), b: (f32, f32)) -> F {
    let (ax, az) = f.p(a.0, a.1);
    let (bx, bz) = f.p(b.0, b.1);
    let l = (bx - ax).hypot(bz - az).max(1e-6);
    F::free(ax, az, (bx - ax) / l, (bz - az) / l)
}

/// A sign painting, twelve pixels across and fourteen down, top row first, made up from the
/// pub's name: a drover and his beast, a wagon and its horse, a miner's lamp and pick, a ship
/// on the slipway, and otherwise a gold crown on red.
pub(super) fn painting(name: &str) -> [[u32; 12]; 14] {
    let n = name.to_lowercase();
    let mut p = [[0u32; 12]; 14];
    let mut fill = |p: &mut [[u32; 12]; 14], r0: usize, r1: usize, c0: usize, c1: usize, col: u32| {
        for row in p.iter_mut().take(r1.min(14)).skip(r0) {
            for px in row.iter_mut().take(c1.min(12)).skip(c0) {
                *px = col;
            }
        }
    };
    // a country sky over a hill and a field
    let country = |p: &mut [[u32; 12]; 14], fill: &mut dyn FnMut(&mut [[u32; 12]; 14], usize, usize, usize, usize, u32)| {
        fill(p, 0, 3, 0, 12, 0x9cc2e0);
        fill(p, 3, 7, 0, 12, 0xb6d2e6);
        fill(p, 6, 8, 0, 12, 0x6f8f5a);
        fill(p, 5, 7, 6, 12, 0x7f9a66);
        fill(p, 8, 14, 0, 12, 0x4f7a34);
    };
    if n.contains("drover") {
        country(&mut p, &mut fill);
        // a red-brown beast, head down to the grass, horns
        fill(&mut p, 8, 10, 1, 6, 0x7a3e22);
        fill(&mut p, 9, 11, 6, 7, 0x7a3e22);
        fill(&mut p, 8, 9, 6, 7, 0xe8e0c8);
        fill(&mut p, 10, 12, 1, 2, 0x4a2614);
        fill(&mut p, 10, 12, 4, 5, 0x4a2614);
        fill(&mut p, 9, 10, 0, 1, 0x4a2614);
        // the drover: hat, face, smock, his stick
        fill(&mut p, 4, 5, 8, 11, 0x2a2420);
        fill(&mut p, 5, 6, 9, 10, 0xe0b08a);
        fill(&mut p, 6, 10, 8, 11, 0x5a6a4a);
        fill(&mut p, 10, 13, 9, 10, 0x2e2a26);
        fill(&mut p, 5, 13, 11, 12, 0x8a6a3a);
    } else if n.contains("wagon") {
        country(&mut p, &mut fill);
        fill(&mut p, 10, 14, 0, 12, 0x8a7a5a);
        // the wagon: canvas tilt, red body, wheels
        fill(&mut p, 4, 7, 5, 11, 0xece4cc);
        fill(&mut p, 7, 10, 5, 11, 0xa02a22);
        fill(&mut p, 10, 12, 5, 7, 0x2a2420);
        fill(&mut p, 10, 12, 9, 11, 0x2a2420);
        // the horse in the shafts
        fill(&mut p, 7, 9, 1, 5, 0x5a3a22);
        fill(&mut p, 5, 8, 0, 2, 0x5a3a22);
        fill(&mut p, 9, 12, 1, 2, 0x3a2414);
        fill(&mut p, 9, 12, 4, 5, 0x3a2414);
    } else if n.contains("miner") {
        fill(&mut p, 0, 14, 0, 12, 0x1e1e24);
        fill(&mut p, 12, 14, 0, 12, 0x3a332a);
        // light round the lamp
        fill(&mut p, 3, 11, 2, 10, 0x3a3222);
        // the pick, across
        for k in 0..10 {
            fill(&mut p, 12 - k, 13 - k, 1 + k, 2 + k, 0x8a6a3a);
        }
        fill(&mut p, 2, 3, 8, 12, 0xa0a6ac);
        fill(&mut p, 3, 4, 11, 12, 0xa0a6ac);
        // the lamp: hook, bonnet, glass, brass
        fill(&mut p, 2, 3, 5, 7, 0x6a5a3a);
        fill(&mut p, 3, 4, 4, 8, 0xb08a3a);
        fill(&mut p, 4, 8, 4, 8, 0xb08a3a);
        fill(&mut p, 5, 8, 5, 7, 0xffe08a);
        fill(&mut p, 8, 10, 4, 8, 0xb08a3a);
    } else if n.contains("ship") || n.contains("launch") || n.contains("coble") {
        fill(&mut p, 0, 9, 0, 12, 0xa8c8e0);
        fill(&mut p, 9, 14, 0, 12, 0x2a5a8a);
        fill(&mut p, 11, 12, 1, 3, 0x9ac4e0);
        fill(&mut p, 12, 13, 7, 9, 0x9ac4e0);
        // the hull on the ways, the masts, the sails, a flag
        fill(&mut p, 8, 10, 2, 10, 0x2a2420);
        fill(&mut p, 10, 11, 3, 9, 0x8a2a22);
        fill(&mut p, 2, 8, 6, 7, 0x5a3a22);
        fill(&mut p, 3, 8, 3, 6, 0xf2ece0);
        fill(&mut p, 3, 7, 7, 10, 0xf2ece0);
        fill(&mut p, 1, 2, 6, 8, 0xc02a22);
    } else {
        fill(&mut p, 0, 14, 0, 12, 0x8a1e22);
        fill(&mut p, 5, 9, 3, 9, 0xd9b55a);
        fill(&mut p, 3, 5, 3, 4, 0xd9b55a);
        fill(&mut p, 3, 5, 5, 7, 0xd9b55a);
        fill(&mut p, 3, 5, 8, 9, 0xd9b55a);
        fill(&mut p, 6, 7, 4, 8, 0xc02a22);
    }
    p
}

impl Gen {
    /// A painting (`painting`) on a board in the plane local z = `z` of `f`, readable from local
    /// -z: its top left (as seen) at local x = `xl`, height `top`, pixels `px` square; each run of
    /// one colour a thin block `thick` through, so that the far side shows it too.
    fn paint_board(&mut self, f: &F, pix: &[[u32; 12]; 14], xl: f32, top: f32, z: f32, px: f32, thick: f32) {
        for (r, row) in pix.iter().enumerate() {
            let mut c = 0;
            while c < 12 {
                let col = row[c];
                let c0 = c;
                while c < 12 && row[c] == col {
                    c += 1;
                }
                // (a viewer in front reads from local +x to -x)
                self.cbox(f, col, xl - c as f32 * px, z - thick * 0.5, xl - c0 as f32 * px, z + thick * 0.5, top - (r + 1) as f32 * px, top - r as f32 * px);
            }
        }
    }

    /// The fascia over a pub's bar windows on a wall (`wall_frame`), from x0 to x1: a dark board
    /// lined in gold with the name in gold capitals.
    fn fascia(&mut self, f: &F, x0: f32, x1: f32, name: &str) {
        self.cbox(f, 0x14201a, x0, -0.07, x1, 0.0, 3.02, 3.56);
        self.cbox(f, 0xd9b55a, x0, -0.08, x1, -0.07, 3.02, 3.05);
        self.cbox(f, 0xd9b55a, x0, -0.08, x1, -0.07, 3.53, 3.56);
        let w = x1 - x0;
        let px = ((w - 1.0) / (name.chars().count() as f32 * 6.0)).min(0.062);
        self.sign(f, name, (x0 + x1) * 0.5, 3.29 - 3.5 * px, -0.09, px, 0xd9b55a);
    }

    /// Brick wall on a wall frame from x0 to x1, y0 to y1.
    fn brick(&mut self, f: &F, x0: f32, x1: f32, y0: f32, y1: f32) {
        self.wall(f, T_BRICK, (x1, 0.0), (x0, 0.0), y0, y1);
    }

    /// Part of a facade slot (`fac`) on a wall frame from x0 to x1, y0 to y1: the slot's u from
    /// `u.0` to `u.1` and v (from its top) from `v.0` to `v.1`, as fractions of it.
    #[allow(clippy::too_many_arguments)]
    fn fac_part(&mut self, f: &F, slot: usize, x0: f32, x1: f32, y0: f32, y1: f32, u: (f32, f32), v: (f32, f32)) {
        let (t, u0, v0, u1, v1) = slot_uv(slot);
        let (ua, ub) = (u0 + (u1 - u0) * u.0, u0 + (u1 - u0) * u.1);
        let (va, vb) = (v0 + (v1 - v0) * v.0, v0 + (v1 - v0) * v.1);
        self.p.tex(t).quad([f.v(x1, y0, 0.0), f.v(x0, y0, 0.0), f.v(x0, y1, 0.0), f.v(x1, y1, 0.0)], [(ua, vb), (ub, vb), (ub, va), (ua, va)]);
    }

    /// A pub's house, 12 m by 10 m and two storeys under a slate roof, its front at local z = 0
    /// (`f`). Named (a landmark pub): a front to every side but the far gable (`pub_sides`).
    pub(super) fn pub_house(&mut self, f: &F, name: Option<&str>) {
        let base = self.level(f, 0.0, 0.0, 12.0, 10.0);
        self.lifted(base, |g| g.pub_house0(f, name));
    }

    fn pub_house0(&mut self, f: &F, name: Option<&str>) {
        let (w, d, h) = (12.0, 10.0, 6.6);
        self.fac(f, F_PUB, (6.0, 0.0), (0.0, 0.0), 0.0, 3.6, false);
        self.fac(f, F_PUB, (12.0, 0.0), (6.0, 0.0), 0.0, 3.6, true);
        self.fac(f, F_SHOP_UP_A, (6.0, 0.0), (0.0, 0.0), 3.6, h, false);
        self.fac(f, F_SHOP_UP_A, (12.0, 0.0), (6.0, 0.0), 3.6, h, true);
        match name {
            Some(name) => self.pub_sides(f, name),
            None => {
                self.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
                self.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, h);
                self.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
                // hanging sign
                self.cbox(f, 0x1a1a1c, 5.95, -1.0, 6.05, 0.0, 4.9, 4.98);
                self.cbox(f, 0x14201a, 5.97, -0.95, 6.03, -0.15, 3.9, 4.85);
                self.cbox(f, 0xd9b55a, 5.96, -0.8, 6.04, -0.3, 4.1, 4.65);
            }
        }
        self.gable_roof(f, T_SLATE, T_BRICK, 0.0, 0.0, w, d, h, 2.8, 0.3);
        self.chimney(f, 0.7, d / 2.0, h + 1.6, h + 4.0, T_BRICK);
        self.chimney(f, w - 0.7, d / 2.0, h + 1.6, h + 4.0, T_BRICK);
        self.coll(f, 0.0, 0.0, w, d, h + 2.8, true);
    }

    /// The sides of a landmark pub's house: the fascia over the front; to the car park (the
    /// gable at local x = 12) and to the beer garden (the back) the bar's windows and a door
    /// under a fascia, rooms over; on the far gable a window on each floor and the ghost of an
    /// old painted sign; and the sign hung out over the front.
    fn pub_sides(&mut self, f: &F, name: &str) {
        let (w, d, h) = (12.0, 10.0, 6.6);
        // the front's fascia over both bays
        let front = wall_frame(f, (0.0, 0.0), (w, 0.0));
        self.fascia(&front, 0.4, w - 0.4, name);
        // to the car park
        let side = wall_frame(f, (w, 0.0), (w, d));
        self.brick(&side, 0.0, 2.0, 0.0, h);
        self.brick(&side, 8.0, d, 0.0, h);
        self.fac(&side, F_PUB, (8.0, 0.0), (2.0, 0.0), 0.0, 3.6, false);
        self.fac(&side, F_SHOP_UP_A, (8.0, 0.0), (2.0, 0.0), 3.6, h, false);
        self.fascia(&side, 2.2, 7.8, name);
        // to the beer garden
        let back = wall_frame(f, (w, d), (0.0, d));
        self.brick(&back, 0.0, 3.0, 0.0, h);
        self.brick(&back, 9.0, w, 0.0, h);
        self.fac(&back, F_PUB, (9.0, 0.0), (3.0, 0.0), 0.0, 3.6, true);
        self.fac(&back, F_SHOP_UP_A, (9.0, 0.0), (3.0, 0.0), 3.6, h, true);
        self.fascia(&back, 3.2, 8.8, "BEER GARDEN");
        // the far gable: a bar window (its tiled dado under it) and a bedroom window over, the
        // rest brick, with an old sign painted on it long ago and faded
        let far = wall_frame(f, (0.0, d), (0.0, 0.0));
        self.brick(&far, 0.0, 4.1, 0.0, h);
        self.brick(&far, 5.9, d, 0.0, h);
        self.brick(&far, 4.1, 5.9, 2.85, 3.95);
        self.fac_part(&far, F_PUB, 4.1, 5.9, 0.0, 2.85, (0.07, 0.37), (0.21, 1.0));
        self.fac_part(&far, F_SHOP_UP_A, 4.1, 5.9, 3.95, 6.3, (0.58, 0.9), (0.15, 0.95));
        self.brick(&far, 4.1, 5.9, 6.3, h);
        super::dress::front_light(&mut self.p, F_PUB, far.v(5.9, 0.0, 0.0), far.v(4.1, 0.0, 0.0), 2.85);
        self.cbox(&far, 0xa8917a, 0.8, -0.006, 3.4, 0.0, 4.55, 4.6);
        self.sign(&far, "FINE ALES", 2.1, 4.75, -0.008, 0.045, 0xb39c84);
        self.sign(&far, "& STOUT", 2.1, 4.2, -0.008, 0.045, 0xb39c84);
        // soot down from the chimney and the damp at the foot of the wall
        self.cbox(&far, 0x4a3a32, 4.7, -0.004, 5.3, 0.0, 6.3, h);
        self.cbox(&far, 0x5a4636, 0.0, -0.004, d, 0.0, 0.0, 0.32);
        // the hanging sign: on a black bracket out from the front between the bays, the board
        // across the pavement, a painting on it and a lamp over it
        self.cbox(f, 0x1a1a1c, 5.97, -1.42, 6.03, 0.0, 4.95, 5.02);
        self.cbox(f, 0x1a1a1c, 5.975, -0.5, 6.025, 0.0, 4.6, 4.66);
        for z in [-0.3f32, -1.25] {
            self.cbox(f, 0x1a1a1c, 5.99, z - 0.01, 6.01, z + 0.01, 4.9, 4.95);
        }
        let board = wall_frame(f, (6.0, 0.0), (6.0, 1.0));
        // (on the board's frame: x along the bracket out from the wall is local -x)
        self.cbox(&board, 0xd9b55a, -1.3, -0.04, -0.25, 0.04, 3.75, 4.9);
        self.paint_board(&board, &painting(name), -0.3, 4.85, 0.0, 0.075, 0.1);
        self.p.lamp(0xffe6b0).cuboid_m(&f.mat(6.0, 5.12, -0.75), v3(0.08, 0.06, 0.3), (1.0, 1.0, 1.0));
        self.cbox(f, 0x1a1a1c, 5.95, -0.95, 6.05, -0.55, 5.15, 5.2);
        let at = f.v(6.0, 4.3, -0.78);
        self.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: at + v3(0.0, 0.9, 0.0), dir: v3(0.0, -1.0, 0.0), color: 0xffd8a0, power: 0.6 });
    }

    /// A picnic bench at local (x, z) of `f`: the table along x, a bench either side, A-frames
    /// under; an ashtray on it and the empties left (by where it stands).
    fn picnic_bench(&mut self, f: &F, x: f32, z: f32) {
        let (wx, wz) = f.p(x, z);
        let wood = 0x7a5a3a;
        let pick = hash((wx * 10.0) as i32, (wz * 10.0) as i32, 963);
        on_ground(self, wx, wz, |g| {
            let l = TABLE_HALF;
            g.cbox(f, wood, x - l, z - 0.36, x + l, z + 0.36, 0.72, 0.77);
            for s in [-1.0f32, 1.0] {
                g.cbox(f, wood, x - l, z + s * BENCH_OFF - 0.13, x + l, z + s * BENCH_OFF + 0.13, 0.42, 0.46);
            }
            for e in [-0.7f32, 0.7] {
                // the legs, splayed out to the benches, and the bar the seats sit on
                for s in [-1.0f32, 1.0] {
                    g.cbox(f, 0x6a4a2e, x + e - 0.03, z + s * 0.32 - 0.04, x + e + 0.03, z + s * 0.32 + 0.04, 0.0, 0.72);
                    g.cbox(f, 0x6a4a2e, x + e - 0.03, z + s * (BENCH_OFF + 0.08) - 0.04, x + e + 0.03, z + s * (BENCH_OFF + 0.08) + 0.04, 0.0, 0.42);
                }
                g.cbox(f, 0x6a4a2e, x + e - 0.03, z - BENCH_OFF - 0.15, x + e + 0.03, z + BENCH_OFF + 0.15, 0.36, 0.42);
            }
            // a tin ashtray, and the empties: a glass or two, a ring of froth and a drop left
            let (ax, az) = f.p(x + 0.35 - (pick % 3) as f32 * 0.3, z + 0.1);
            g.p.col(0x3a3c40).prism(&tr(ax, 0.77, az), 0.065, 0.07, 0.025, 8, true);
            for k in 0..1 + (pick >> 4) % 3 {
                let (ex, ez) = f.p(x - 0.6 + k as f32 * 0.45 + ((pick >> (8 + k)) % 3) as f32 * 0.05, z - 0.12 + (k % 2) as f32 * 0.22);
                g.p.gloss(0xd6e2de).prism(&tr(ex, 0.77, ez), 0.032, 0.038, 0.15, 10, false);
                g.p.col(0x9a6a2a).prism(&tr(ex, 0.775, ez), 0.031, 0.032, 0.012, 8, true);
                g.p.col(0xe8dfc8).prism(&tr(ex, 0.86, ez), 0.035, 0.036, 0.008, 8, false);
            }
            // the parasol through the middle
            let col = [0x2a6a44, 0xb8322a, 0x1d3a8a][(pick >> 12) as usize % 3];
            g.p.col(0x8a8f94).prism(&tr(wx, 0.0, wz), 0.03, 0.03, 2.4, 5, false);
            g.p.col(col).prism(&tr(wx, 2.15, wz), 1.5, 0.05, 0.5, 8, false);
        });
        self.gcoll(f, x - TABLE_HALF, z - 0.24, x + TABLE_HALF, z + 0.24, 0.77, false);
    }

    /// The outdoor screen under its lean-to at the back fence of a beer garden (`SCREEN`):
    /// a big set in a black case on the timber back, a felt roof over on two posts, the
    /// speakers either side. The picture is `render/telly.rs`'s.
    fn garden_screen(&mut self, f: &F) {
        let (sx, sz, sy) = SCREEN;
        let (wx, wz) = f.p(sx, sz);
        on_ground(self, wx, wz, |g| {
            let (hw, hh) = (SCREEN_W * 0.5, SCREEN_H * 0.5);
            // the case and the dark glass the picture is on
            g.cbox(f, 0x121316, sx - hw - 0.07, sz + 0.02, sx + hw + 0.07, sz + 0.16, sy - hh - 0.07, sy + hh + 0.07);
            // (`glass` lays an axis-aligned box: at the site's angle it would stand out over the picture)
            g.cbox(f, 0x07080a, sx - hw, sz, sx + hw, sz + 0.02, sy - hh, sy + hh);
            // the timber back of the lean-to, its posts and roof
            g.cbox(f, 0x6b5236, sx - 2.3, sz + 0.16, sx + 2.3, sz + 0.26, 0.0, 3.4);
            for x in [sx - 2.2, sx + 2.2] {
                g.cbox(f, 0x5a4430, x - 0.07, sz - 1.6, x + 0.07, sz - 1.46, 0.0, 3.2);
            }
            g.cbox(f, 0x2f3b34, sx - 2.45, sz - 1.8, sx + 2.45, sz + 0.3, 3.2, 3.4);
            g.cbox(f, 0x5a4430, sx - 2.45, sz - 1.8, sx + 2.45, sz - 1.65, 3.05, 3.2);
            // speakers, and the shelf under the set
            for x in [sx - hw - 0.32, sx + hw + 0.32] {
                g.cbox(f, 0x1a1b1e, x - 0.14, sz + 0.02, x + 0.14, sz + 0.24, sy - 0.25, sy + 0.25);
            }
            g.cbox(f, 0x4a3a2a, sx - hw - 0.2, sz - 0.25, sx + hw + 0.2, sz + 0.16, sy - hh - 0.2, sy - hh - 0.12);
            // the screen's light on the drinkers after dark
            let at = f.v(sx, sy, sz - 1.0);
            let (dx, dz) = f.p(sx, sz - 1.0);
            let dir = v3(dx - wx, -0.3, dz - wz).normalize();
            g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: at, dir, color: 0x9ad0ff, power: 0.5 });
        });
        for x in [sx - 2.2, sx + 2.2] {
            self.gcoll(f, x - 0.1, sz - 1.62, x + 0.1, sz - 1.44, 3.2, false);
        }
        self.gcoll(f, sx - 2.3, sz - 0.25, sx + 2.3, sz + 0.26, 3.0, true);
    }
}

/// The beer garden behind a pub's house (`garden.rs`), in the site's frame `c`: grass in a timber
/// fence, the gate by the car park and the house's back door the ways in (nobody walks through
/// it), the picnic benches under their parasols, and the screen if the pub has one.
fn beer_garden(g: &mut Gen, c: &F, screen: bool) {
    let (x0, z0, x1, z1) = GARDEN;
    g.top(c, T_GRASS, x0, z0, x1, z1, 0.13);
    g.boundary(c, 2, x0, z1, x1, z1, true);
    g.boundary(c, 2, x1, z0 + 2.4, x1, z1, true);
    g.boundary(c, 2, x0, z0, x0, z1, true);
    g.boundary(c, 2, x0, z0, -27.0, z0, true);
    for (x, z) in TABLES {
        g.picnic_bench(c, x, z);
    }
    if screen {
        g.garden_screen(c);
    }
}

/// A pub on its site (`c`: front at local z = -32): the house on the front corner with its car
/// park beside it, the beer garden behind the house, the bowling green and its pavilion at the
/// back, the sign by the road.
pub(super) fn pub_cell(g: &mut Gen, c: &F, name: &str) {
    g.pub_house(&sub(c, -27.0, -28.0), Some(name));
    g.top(c, T_TARMAC, -12.0, -30.0, 30.0, -6.0, 0.115);
    SiteKit::bays(g, c, &Bays { x0: -9.0, w: 6.4, n: 6, z: (-13.5, -7.5), y: 0.14, line: 0.12, car_z: -10.5, chance: 0.55, heading: c.heading(), edge: 1.0 });
    beer_garden(g, c, has_screen(name));
    // the bowling green and its pavilion: a square of mown turf in a low hedge
    g.top(c, T_GRASS, -30.0, 2.0, 30.0, 30.0, 0.12);
    // (stood on at its own height: `footing`'s `Asker::Feet`, from the same `BOWLING_GREEN`)
    let ((x0, z0, x1, z1), y) = (crate::roads::sites::BOWLING_GREEN.rect, crate::roads::sites::BOWLING_GREEN.y);
    g.top(c, T_FIELD, x0, z0, x1, z1, y);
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
        g.cbox(&p, 0x2c3a44, 1.5, -0.05, 6.0, 0.0, 1.0, 2.1);
        g.cbox(&p, 0x2f4f3a, 8.0, -0.05, 9.0, 0.0, 0.0, 2.1);
        g.coll(&p, 0.0, 0.0, 14.0, 6.0, 3.5, true);
    });
    // the sign on its post by the road, the painting on it to the road and the car park
    let (x, z) = c.p(-11.0, -29.0);
    on_ground(g, x, z, |g| {
        g.p.col(0x1a1a1c).prism(&tr(x, 0.0, z), 0.07, 0.07, 4.2, 6, false);
        g.p.col(0x14201a).cuboid_m(&c.mat(-11.0, 3.6, -29.0), v3(1.0, 1.2, 0.08), (1.0, 1.0, 1.0));
        g.cbox(c, 0xd9b55a, -11.5, -29.05, -10.5, -28.95, 3.0, 4.2);
        g.paint_board(c, &painting(name), -11.0 + 0.45, 4.125, -29.0, 0.075, 0.12);
        g.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: 4.0, los: false });
    });
    let (x, z) = c.p(-29.0, -29.5);
    g.phone_box(x, z);
    let (x, z) = c.p(22.0, -20.0);
    g.c.pickups.push((x, z));
}
