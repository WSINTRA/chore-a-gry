//! What the builders of named places' sites have in common (`SiteKit`): the paving round what a
//! builder lays, a works' concrete yard, a railing round the site with the gate in its front,
//! the name board over a front, a row of parking bays with cars in some, and the far map's boxes.
//! Each does exactly what the builders that share it did each for themselves.
use super::*;
use crate::roads::layout::Place;

/// The far map's boxes' colours (`SiteKit::far_box`): stone, brick and slate.
pub(in crate::town) const FAR_STONE: u32 = 0x8a857a;
pub(in crate::town) const FAR_BRICK: u32 = 0x8a5a48;
pub(in crate::town) const FAR_SLATE: u32 = 0x4a4e55;

/// The shared pieces of a site's builder (associated functions only).
pub(in crate::town) struct SiteKit;

/// A row of parking bays across a site's frame (`SiteKit::bays`): `n` bays `w` wide, the first
/// centred at local x `x0`, their lines painted from z `z.0` to `z.1` at `y` over the ground,
/// `line` wide, a car standing in each (at z `car_z`, `heading` on the map) by `chance`. Each
/// bay paints the line on its `edge` side (-1: left, +1: right) before its car is drawn; with
/// the left edge the row is closed by a line after the last bay.
pub(in crate::town) struct Bays {
    pub(in crate::town) x0: f32,
    pub(in crate::town) w: f32,
    pub(in crate::town) n: usize,
    pub(in crate::town) z: (f32, f32),
    pub(in crate::town) y: f32,
    pub(in crate::town) line: f32,
    pub(in crate::town) car_z: f32,
    pub(in crate::town) chance: f32,
    pub(in crate::town) heading: f32,
    pub(in crate::town) edge: f32,
}

impl SiteKit {
    /// Builds a site with `build` and paves it round what that laid (`sitepave`), unless the
    /// kind's site is `unpaved`.
    pub(in crate::town) fn paved(
        g: &mut Gen,
        pl: &Place,
        unpaved: bool,
        build: impl FnOnce(&mut Gen),
    ) {
        // the paved square the builders expect a block to be, with its kerb, laid once the
        // builder has put down its own surfaces and round them
        if !unpaved {
            g.site = Some(super::super::sitepave::SiteClip::new(
                crate::roads::net(),
                pl,
            ));
        }
        build(g);
        if let Some(sc) = g.site.take() {
            g.pave_site(sc);
        }
    }

    /// A works' yard: a concrete square 60 m a side, square to the map, round the place's point.
    pub(in crate::town) fn yard(g: &mut Gen, pl: &Place) {
        let (cx, cz) = (pl.x, pl.z);
        g.top(
            &WORLD,
            T_CONCRETE,
            cx - 30.0,
            cz - 30.0,
            cx + 30.0,
            cz + 30.0,
            0.115,
        );
    }

    /// A fence round the square `half` either way of the frame's origin, the front (local
    /// z = -`half`) open from x `gap.0` to `gap.1` for the gate: `run` draws each length of it
    /// from `a` to `b`, the front either side of the gate, then the right side, the back and the
    /// left side.
    pub(in crate::town) fn perimeter(
        g: &mut Gen,
        half: f32,
        gap: (f32, f32),
        mut run: impl FnMut(&mut Gen, (f32, f32), (f32, f32)),
    ) {
        let s = half;
        for (a, b) in [
            ((-s, -s), (gap.0, -s)),
            ((gap.1, -s), (s, -s)),
            ((s, -s), (s, s)),
            ((s, s), (-s, s)),
            ((-s, s), (-s, -s)),
        ] {
            run(g, a, b);
        }
    }

    /// A stone wall round the square `half` either way of the frame's origin, with a gateway
    /// `gap` either side of the middle of its front: the front either side of the gateway, the
    /// back, then the two sides.
    pub(in crate::town) fn wall(g: &mut Gen, f: &F, half: f32, gap: f32) {
        let s = half;
        for (a, b) in [
            ((-s, -s), (-gap, -s)),
            ((gap, -s), (s, -s)),
            ((-s, s), (s, s)),
        ] {
            g.boundary(f, 5, a.0, a.1, b.0, a.1, true);
        }
        for x in [-s, s] {
            g.boundary(f, 5, x, -s, x, s, true);
        }
    }

    /// The place's name on a board over its front (dark green, cream letters), centred at `x`, `z`.
    pub(in crate::town) fn fascia(g: &mut Gen, f: &F, text: &str, x: f32, z: f32) {
        g.name_board(f, text, x, z, 0x1f3a2c, 0xe8d9a0);
    }

    /// A row of parking bays (`Bays`).
    pub(in crate::town) fn bays(g: &mut Gen, f: &F, b: &Bays) {
        for i in 0..b.n {
            let x = b.x0 + i as f32 * b.w;
            let lx = x + b.edge * b.w * 0.5;
            g.gline(f, 0xdcdcd4, (lx, b.z.0), (lx, b.z.1), b.line, b.y);
            if g.rng.chance(b.chance) {
                let (wx, wz) = f.p(x, b.car_z);
                g.c.parked.push((wx, wz, b.heading));
            }
        }
        if b.edge < 0.0 {
            let lx = b.x0 + b.n as f32 * b.w + b.edge * b.w * 0.5;
            g.gline(f, 0xdcdcd4, (lx, b.z.0), (lx, b.z.1), b.line, b.y);
        }
    }

    /// The far map's boxes for a town-centre block (`centre_block`: the post office, the chippy):
    /// the parade along its front and the row along its back.
    pub(in crate::town) fn centre_far(out: &mut FarCell, pl: &Place) {
        let f = F::facing(pl.x, pl.z, pl.face);
        SiteKit::far_box(
            &mut out.soft,
            &f,
            (-24.0, -28.5, 24.0, -18.5),
            7.5,
            FAR_BRICK,
        );
        SiteKit::far_box(&mut out.soft, &f, (-24.0, 18.5, 24.0, 28.5), 6.6, FAR_BRICK);
    }

    /// A box for the far map in a site's frame from (x0, z0) to (x1, z1), `h` high, set on the
    /// ground at its middle and a little inside the real thing.
    pub(in crate::town) fn far_box(
        g: &mut crate::meshgen::Geo,
        f: &F,
        (x0, z0, x1, z1): (f32, f32, f32, f32),
        h: f32,
        hex: u32,
    ) {
        let (mx, mz) = f.p((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let gy = ground_y(mx, mz);
        g.uv_fix = Some(pal_uv(hex));
        g.cuboid_m(
            &f.mat((x0 + x1) * 0.5, gy + h * 0.5 - 0.6, (z0 + z1) * 0.5),
            v3((x1 - x0 - 1.2).max(0.4), h, (z1 - z0 - 1.2).max(0.4)),
            (1.0, 1.0, 1.0),
        );
    }
}
