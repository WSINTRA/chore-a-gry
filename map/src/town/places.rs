//! The kinds of named place (`place <kind> "<name>" x,z` in `network.txt`, `map/MAP.md`): one
//! file each, `places/<kind>.rs`, which says what the kind is (`PlaceKind`, `places/kind.rs`) and
//! holds its builder and its far stand-in, and one line each in `KINDS`. What several sites'
//! builders share is `SiteKit` (`places/kit.rs`); what builders of every sort share (glass,
//! blocks, signs and name boards, painted lines, graves) is here.
//!
//! A site's builder works in its frame (`At::f`): the origin at the middle of the site, the front
//! at local z = -`half`.
use super::*;
use crate::signfont::{self, Face};

mod kind;
mod kit;
pub(in crate::town) use kind::At;
pub(crate) use kind::{place_kind, PlaceKind};
pub(in crate::town) use kit::{Bays, SiteKit, FAR_BRICK, FAR_SLATE, FAR_STONE};
pub(super) use pier::pier;
pub(crate) use pier::{pier_deck, PIER_LANDING_HALF};
pub use pier::{pier_z, PIER_END, PIER_HEAD, PIER_Y};

mod busstation;
mod camp;
mod cemetery;
mod chippy;
mod church;
mod clocks;
mod coursing;
mod enginehouse;
mod fair;
mod farm;
mod field;
mod folly;
mod football;
mod gasworks;
mod gate;
mod green;
pub mod grid;
mod harbour;
mod hide;
mod horses;
mod market;
pub use market::market_stall;
mod mast;
mod newbuild;
mod phonebox;
mod pier;
mod postoffice;
mod power;
mod prison;
mod r#pub;
mod school;
mod scrapyard;
mod shops;
mod spire;
pub(crate) use spire::level_under as spire_level;
pub(super) use spire::on_tile as spire_on_tile;
mod station;
mod supermarket;
mod townhall;
mod trig;
mod viaduct;
mod warehouse;
pub mod wayside;

/// Every kind of named place, a line each; what each is and how it is built is in its own file
/// (`PlaceKind`). A new kind of place is a new file here and a line in this table.
pub(in crate::town) const KINDS: &[&PlaceKind] = &[
    &church::KIND,
    &market::KIND,
    &busstation::KIND,
    &scrapyard::KIND,
    &football::KIND,
    &allot::KIND,
    &cemetery::KIND,
    &school::KIND,
    &field::KIND,
    &r#pub::KIND,
    &postoffice::KIND,
    &chippy::KIND,
    &shops::KIND,
    &supermarket::KIND,
    &power::KIND,
    &gasworks::KIND,
    &warehouse::KIND,
    &prison::KIND,
    &station::KIND,
    &farm::KIND,
    &green::KIND,
    &camp::KIND,
    &PlaceKind {
        name: "bridge",
        ..PlaceKind::PLAIN
    },
    &PlaceKind {
        name: "place",
        ..PlaceKind::PLAIN
    },
    &hide::KIND,
    &PlaceKind {
        name: "docks",
        ..PlaceKind::PLAIN
    },
    &mast::KIND,
    &trig::KIND,
    &enginehouse::KIND,
    &viaduct::KIND,
    &pier::KIND,
    &fair::KIND,
    &coursing::KIND,
    &horses::KIND,
    &PlaceKind {
        name: "amusements",
        ..PlaceKind::PLAIN
    },
    &harbour::KIND,
    &phonebox::KIND,
    &PlaceKind {
        name: "door",
        ..PlaceKind::PLAIN
    },
    &gate::KIND,
    &folly::KIND,
    &clocks::KIND,
    &newbuild::KIND,
    &spire::KIND,
    &wayside::KIND,
    &grid::KIND,
    &townhall::KIND,
];

/// A frame at a point of another frame, facing the same way.
pub(super) fn sub(c: &F, x: f32, z: f32) -> F {
    let (a, b) = c.p(x, z);
    F { ox: a, oz: b, ..*c }
}

impl Gen {
    /// Pane of glass (or anything glossy) as a thin box, in the lifted frame.
    pub(super) fn glass(
        &mut self,
        f: &F,
        hex: u32,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        y0: f32,
        y1: f32,
    ) {
        if f.is_free() {
            let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
            self.p.gloss(hex).cuboid_m(
                &m,
                v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()),
                (1.0, 1.0, 1.0),
            );
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.gloss(hex).cuboid(
            v3((a + c) / 2.0, (y0 + y1) / 2.0, (b + d) / 2.0),
            v3(c - a, y1 - y0, d - b),
        );
    }

    /// Textured block: four walls and a top, in the lifted frame.
    pub(super) fn tblock(
        &mut self,
        f: &F,
        t: usize,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        y0: f32,
        y1: f32,
    ) {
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
                let (a0, a1) = (
                    i as f32 / sides as f32 * TAU,
                    (i + 1) as f32 / sides as f32 * TAU,
                );
                let p = |a: f32, r: f32, y: f32| v3(x + a.sin() * r, y, z + a.cos() * r);
                let n = |a: f32| v3(a.sin(), lean, a.cos()).normalize();
                let (u0, u1) = (
                    circ * i as f32 / sides as f32 / tu,
                    circ * (i + 1) as f32 / sides as f32 / tu,
                );
                g.quad_n(
                    [p(a0, r0, y0), p(a1, r0, y0), p(a1, r1, y1), p(a0, r1, y1)],
                    [
                        (u0, -y0 / tv),
                        (u1, -y0 / tv),
                        (u1, -y1 / tv),
                        (u0, -y1 / tv),
                    ],
                    [n(a0), n(a1), n(a1), n(a0)],
                );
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
        let jit: Vec<f32> = (0..SIDES)
            .map(|i| 0.82 + (hash(i as i32, seed as i32, 917) % 100) as f32 * 0.0036)
            .collect();
        let at = |i: usize, j: usize| -> (V3, V3) {
            let a = (i % SIDES) as f32 / SIDES as f32 * TAU;
            let e = j as f32 / RINGS as f32 * PI * 0.5;
            let s = if j == 0 {
                1.12
            } else {
                jit[i % SIDES] + (1.0 - jit[i % SIDES]) * (j as f32 / RINGS as f32)
            };
            let (px, pz) = (a.sin() * e.cos() * rx * s, a.cos() * e.cos() * rz * s);
            let y = if j == 0 { -1.0 } else { e.sin() * h - 0.3 };
            let n = v3(
                px / (rx * rx),
                (y + 0.3).max(0.0) / (h * h) + 0.02,
                pz / (rz * rz),
            )
            .normalize();
            (v3(x + px, y, z + pz), n)
        };
        let g = self.p.tex(t);
        for j in 0..RINGS {
            for i in 0..SIDES {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                g.quad_n(
                    q.map(|k| k.0),
                    q.map(|k| (k.0.x / tu, k.0.z / tv)),
                    q.map(|k| k.1),
                );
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
            let (p, q) = (
                (a.0 + dx * s0, a.1 + dz * s0),
                (a.0 + dx * s1, a.1 + dz * s1),
            );
            let v = |x: f32, z: f32| {
                let (wx, wz) = f.p(x, z);
                v3(wx, ground_y(wx, wz) + y - lift, wz)
            };
            self.p.col(hex).quad2(
                [
                    v(p.0 - nx, p.1 - nz),
                    v(q.0 - nx, q.1 - nz),
                    v(q.0 + nx, q.1 + nz),
                    v(p.0 + nx, p.1 + nz),
                ],
                [(0.0, 0.0); 4],
            );
        }
    }

    /// Rectangle outline painted on the ground.
    pub(super) fn gbox_lines(
        &mut self,
        f: &F,
        hex: u32,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        w: f32,
        y: f32,
    ) {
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
        self.gcoll(
            f,
            a.0.min(b.0) - w,
            a.1.min(b.1) - w,
            a.0.max(b.0) + w,
            a.1.max(b.1) + w,
            h,
            h > 1.6,
        );
    }

    /// Sign-writing in the sign font (`signfont`, a road-sign sans), centred on local x = `xc`
    /// on a plane at local z facing the front (-z), in the lifted frame. `px` keeps the measure
    /// of the old 5 x 7 lettering: the capitals stand `7 * px` high on the baseline `y`, and a
    /// line with tails (g, p, y) is drawn a little smaller and raised so that it keeps to the
    /// same seven.
    pub(super) fn sign(&mut self, f: &F, text: &str, xc: f32, y: f32, z: f32, px: f32, hex: u32) {
        self.sign_face(f, text, xc, y, z, px, hex, Face::Sans);
    }

    /// `sign` in a given face (`Face::Serif` for a signwriter's name board).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sign_face(
        &mut self,
        f: &F,
        text: &str,
        xc: f32,
        y: f32,
        z: f32,
        px: f32,
        hex: u32,
        face: Face,
    ) {
        let (s, base) = sign_scale(text, px);
        let x0 = xc + signfont::width(text) * s / 2.0;
        let geo = self.p.col(hex);
        // a viewer in front reads from local +x to -x; the quads come counter-clockwise as he
        // sees them, so they face him
        for q in signfont::outline(text, face) {
            geo.quad(
                q.map(|(u, v)| f.v(x0 - u * s, y + base + v * s, z)),
                [(0.0, 0.0); 4],
            );
        }
    }

    /// A board with a name on it on two posts, standing on the ground at local (x, z) facing the front.
    pub(super) fn name_board(&mut self, f: &F, text: &str, x: f32, z: f32, back: u32, ink: u32) {
        let px = 0.075;
        // (the board keeps the 5 x 7 font's measure, which holds the sign font with room over)
        let w = (text.chars().count() as f32 * 6.0 * px + 0.5).max(1.6);
        let (wx, wz) = f.p(x, z);
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(
                    f,
                    0x3a3d40,
                    x + s * (w / 2.0 - 0.1) - 0.05,
                    z - 0.05,
                    x + s * (w / 2.0 - 0.1) + 0.05,
                    z + 0.05,
                    0.0,
                    2.2,
                );
            }
            g.cbox(
                f,
                back,
                x - w / 2.0,
                z - 0.04,
                x + w / 2.0,
                z + 0.04,
                1.3,
                2.3,
            );
            g.sign_face(f, text, x, 1.55, z - 0.05, px, ink, Face::Serif);
        });
        self.gcoll(f, x - w / 2.0, z - 0.1, x + w / 2.0, z + 0.1, 2.3, false);
    }

    /// One of the shipped models as fixed scenery: every part appended at its pivot.
    pub(super) fn scenery(
        &mut self,
        tex: usize,
        parts: &[crate::meshgen::Model],
        x: f32,
        z: f32,
        yaw: f32,
    ) {
        let gy = ground_y(x, z) - self.lift;
        let m = tr(x, gy, z)
            * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        for part in parts {
            self.p.tex(tex).append(
                &part.geo,
                &(m * tr(part.pivot.x, part.pivot.y, part.pivot.z)),
            );
        }
    }
}

/// Metres to the sign font's unit (its capital height) for lettering `px` metres to the old 5 x 7
/// font's pixel, and how far its baseline stands above the line's foot.
fn sign_scale(text: &str, px: f32) -> (f32, f32) {
    if signfont::descends(text) {
        let s = 7.0 * px / (1.0 + signfont::DESCENT);
        (s, signfont::DESCENT * s)
    } else {
        (7.0 * px, 0.0)
    }
}

/// How wide `Gen::sign` letters the text, in metres.
pub(super) fn sign_w(text: &str, px: f32) -> f32 {
    signfont::width(text) * sign_scale(text, px).0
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
        let m = tr(wx, 0.0, wz)
            * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), f.yaw()).to_homogeneous()
            * UnitQuaternion::from_euler_angles(lean, 0.0, 0.0).to_homogeneous();
        match style {
            0 => {
                // cross on a plinth
                g.p.col(col).cuboid_m(
                    &(m * tr(0.0, 0.15, 0.0)),
                    v3(0.6, 0.3, 0.4),
                    (1.0, 1.0, 1.0),
                );
                g.p.col(col).cuboid_m(
                    &(m * tr(0.0, 0.3 + h * 0.6, 0.0)),
                    v3(0.16, h * 1.2, 0.14),
                    (1.0, 1.0, 1.0),
                );
                g.p.col(col).cuboid_m(
                    &(m * tr(0.0, 0.3 + h * 0.85, 0.0)),
                    v3(0.6, 0.15, 0.14),
                    (1.0, 1.0, 1.0),
                );
            }
            1 => {
                // obelisk
                g.p.col(col)
                    .cuboid_m(&(m * tr(0.0, 0.2, 0.0)), v3(0.7, 0.4, 0.7), (1.0, 1.0, 1.0));
                g.p.col(col).prism(
                    &(m * tr(0.0, 0.4, 0.0)
                        * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0)
                            .to_homogeneous()),
                    0.3,
                    0.1,
                    h * 1.7,
                    4,
                    true,
                );
            }
            _ => {
                // headstone, some with a kerbed plot
                g.p.col(col).cuboid_m(
                    &(m * tr(0.0, h / 2.0, 0.0)),
                    v3(0.62, h, 0.12),
                    (1.0, 1.0, 1.0),
                );
                if style == 2 {
                    g.p.col(col).cuboid_m(
                        &(m * tr(0.0, h, 0.0)),
                        v3(0.4, 0.16, 0.12),
                        (1.0, 1.0, 1.0),
                    );
                }
                if style >= 5 {
                    g.p.col(0x77746c).cuboid_m(
                        &(m * tr(0.0, 0.08, 0.95)),
                        v3(0.7, 0.16, 1.8),
                        (1.0, 1.0, 1.0),
                    );
                }
            }
        }
        if g.rng.chance(0.18) {
            let fc = [0xd8322e, 0xf2d23c, 0xf2f2ee, 0xe88ab0][g.rng.idx(4)];
            g.p.col(fc).cuboid_m(
                &(m * tr(0.12, 0.14, 0.22)),
                v3(0.22, 0.2, 0.2),
                (1.0, 1.0, 1.0),
            );
        }
        g.c.colliders.push(Collider {
            min_x: wx - 0.3,
            max_x: wx + 0.3,
            min_z: wz - 0.3,
            max_z: wz + 0.3,
            h: h.min(1.0),
            los: false,
        });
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

pub(crate) mod allot;
#[cfg(test)]
pub(crate) mod tests;
