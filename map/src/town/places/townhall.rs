//! Skelby Town Hall at the head of Bank Top: a late-Victorian French Gothic hall of soot-dark
//! sandstone, its clock tower on the corner where Bank Top's long straight ends. The building is
//! one baked model, exterior only (`PropModel::TownHall`, `assets/town_hall.py`; its parts are
//! its levels of detail); here it is set on its site and given what must be lettered or lit (the
//! four dials, stopped at 1:37 and lit after dark, the box office's sign and bills:
//! `T_TOWNHALL`), its solid boxes and its stand-in on the far map. Nothing is walked on or into.
//!
//! Numbers are the script's: x east along the front, y back into the site from the hall's front
//! wall, heights over the lowest ground under the building (its east side). In the site's frame
//! (front at z = -`half`) x is minus the script's and z its y + `FRONT`. Keep them in step.
use super::*;
use crate::gfx::{Light, LightKind};
use crate::roads::layout::Place;
use crate::roads::Net;
use crate::tex::townhall as art;
use crate::town::far::{col, speck};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "townhall",
    skyline: true,
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// The hall's front wall in the site's frame.
const FRONT: f32 = -24.0;
/// The tower: its middle, half its side, how high its dials' middles are, their radius and how
/// far they stand off its faces.
const TOWER: (f32, f32) = (24.75, 0.75);
const TH: f32 = 4.25;
const DIAL: (f32, f32, f32) = (32.6, 1.22, 0.07);
/// The box office on the east pavilion's east wall: its front's x, its middle along the wall;
/// its sign and its bills (along, up) with their sizes.
const BOX: (f32, f32) = (22.0, 10.5);
const SIGN: (f32, f32, f32, f32) = (0.0, 2.6, 3.0, 0.5);
const BILLS: [(f32, f32); 3] = [(-2.5, 1.62), (-1.7, 1.62), (1.25, 1.62)];
const BILL: (f32, f32) = (0.6, 0.85);
/// The lamps on the porch stairs' newels.
const LAMPS: [(f32, f32, f32); 2] = [(-10.8, -2.2, 4.3), (6.8, -2.2, 4.3)];

/// The script's rectangle (x0, y0, x1, y1) in the site's frame.
fn rect((x0, y0, x1, y1): (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    (-x1, y0 + FRONT, -x0, y1 + FRONT)
}

/// The script's point in the world, `base` the height of its z = 0.
fn at(f: &F, base: f32, (x, y, z): (f32, f32, f32)) -> V3 {
    f.v(-x, base + z, y + FRONT)
}

/// The script's level direction (x, y) in the world.
fn dir(f: &F, (x, y): (f32, f32)) -> V3 {
    let (a, b) = f.p(-x, y);
    let (o0, o1) = f.p(0.0, 0.0);
    v3(a - o0, 0.0, b - o1)
}

/// The height of the model's z = 0: the lowest ground under the building.
fn base(f: &F) -> f32 {
    let (x0, z0, x1, z1) = rect((-25.0, -4.0, 29.0, 44.0));
    let mut h = f32::MAX;
    for i in 0..=6 {
        for j in 0..=6 {
            let (x, z) = f.p(x0 + (x1 - x0) * i as f32 / 6.0, z0 + (z1 - z0) * j as f32 / 6.0);
            h = h.min(ground_y(x, z));
        }
    }
    h
}

/// A flat picture on a wall: its middle `c` (the script's point), the wall's outward `n` (the
/// script's level direction), `w` by `h`, showing (u0, v0, u1, v1) of `T_TOWNHALL` the right way
/// round to whoever faces it.
fn card(g: &mut Gen, f: &F, c: (f32, f32, f32), n: (f32, f32), w: f32, h: f32, uv: (f32, f32, f32, f32)) {
    let nw = dir(f, n);
    let right = v3(0.0, 1.0, 0.0).cross(&nw) * (w * 0.5);
    let up = v3(0.0, h * 0.5, 0.0);
    let c = at(f, 0.0, c);
    g.p.tex(crate::tex::T_TOWNHALL).quad(
        [c - right - up, c + right - up, c + right + up, c - right + up],
        [(uv.0, uv.3), (uv.2, uv.3), (uv.2, uv.1), (uv.0, uv.1)],
    );
}

/// A dial on the tower's face looking `n`: a disc of sixteen sides.
fn dial(g: &mut Gen, f: &F, n: (f32, f32)) {
    let nw = dir(f, n);
    let right = v3(0.0, 1.0, 0.0).cross(&nw);
    let c = at(f, 0.0, (TOWER.0 + n.0 * (TH + DIAL.2), TOWER.1 + n.1 * (TH + DIAL.2), DIAL.0));
    let pt = |k: usize| {
        let t = k as f32 * std::f32::consts::TAU / 16.0;
        (c + right * (DIAL.1 * t.sin()) + v3(0.0, DIAL.1 * t.cos(), 0.0), art::dial_uv(t.sin(), t.cos()))
    };
    let mid = (c, art::dial_uv(0.0, 0.0));
    let geo = g.p.tex(crate::tex::T_TOWNHALL);
    for k in (0..16).step_by(2) {
        // (clockwise as it is seen, so wound the other way)
        let (a, b, d) = (pt(k), pt(k + 1), pt(k + 2));
        geo.quad([mid.0, d.0, b.0, a.0], [mid.1, d.1, b.1, a.1]);
    }
}

fn build(g: &mut Gen, _: &Net, at_: &At) {
    let f = &at_.f;
    let base = base(f);
    g.lifted(base, |g| {
        // the model's front is its +z, turned to the frame's -z; its levels of detail are its
        // parts: the masses always, the smaller things by distance like the planting
        let (wx, wz) = f.p(0.0, FRONT);
        let mat = tr(wx, 0.0, wz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), f.yaw() + PI).to_homogeneous();
        let t = crate::meshgen::prop_tex(PropModel::TownHall);
        for part in crate::meshgen::prop_models(PropModel::TownHall) {
            match part.name.as_str() {
                "mid" => {
                    g.p.veg(0, t).append(&part.geo, &mat);
                    g.p.veg(1, t).append(&part.geo, &mat);
                }
                "fine" => g.p.veg(0, t).append(&part.geo, &mat),
                _ => g.p.tex(t).append(&part.geo, &mat),
            }
        }
        for n in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
            dial(g, f, n);
        }
        // the box office: its sign, its bills, a light under its canopy
        let e = (1.0, 0.0);
        card(g, f, (BOX.0 + 0.09, BOX.1 + SIGN.0, SIGN.1), e, SIGN.2, SIGN.3, art::sign_uv());
        for (i, (along, up)) in BILLS.into_iter().enumerate() {
            card(g, f, (BOX.0 + 0.04, BOX.1 + along, up), e, BILL.0, BILL.1, art::bill_uv(i));
        }
        let down = v3(0.0, -1.0, 0.0);
        g.p.lights.push(Light { kind: LightKind::Lamp, pos: at(f, 0.0, (BOX.0 + 0.9, BOX.1, 2.9)), dir: down, color: 0xffe2b0, power: 0.12 });
        g.p.lights.push(Light { kind: LightKind::Spill, pos: at(f, 0.0, (BOX.0 + 0.2, BOX.1, 1.7)), dir: dir(f, e).normalize(), color: 0xffe2b0, power: 0.15 });
        for p in LAMPS {
            g.p.lights.push(Light { kind: LightKind::Lamp, pos: at(f, 0.0, p), dir: down, color: 0xffe9c0, power: 0.25 });
        }
        // solid: the hall and its pavilions, the tower and its steps, the wings and the rear
        // range, the porch and its stairs, the box office, the railings and the boards
        for (r, h, los) in [
            ((-25.0, -0.6, 21.0, 16.6), 14.0, true),
            ((20.5, -3.5, 29.0, 5.0), 36.0, true),
            ((22.7, -5.0, 26.8, -3.5), 0.5, false),
            ((-25.0, 16.6, -13.0, 44.0), 9.5, true),
            ((9.0, 16.6, 21.0, 44.0), 9.5, true),
            ((-13.0, 32.0, 9.0, 44.0), 9.5, true),
            ((-6.1, -4.1, 2.1, 0.0), 8.0, true),
            ((-11.1, -2.5, -6.1, 0.0), 3.0, false),
            ((2.1, -2.5, 7.1, 0.0), 3.0, false),
            ((21.0, 7.5, 22.0, 13.5), 3.0, true),
            ((-17.0, -2.55, -11.1, -2.25), 1.5, false),
            ((7.1, -2.55, 13.0, -2.25), 1.5, false),
            ((-13.3, -3.4, -11.9, -3.2), 1.9, false),
            ((7.9, -3.4, 9.3, -3.2), 1.9, false),
        ] {
            let (x0, z0, x1, z1) = rect(r);
            g.coll(f, x0, z0, x1, z1, h, los);
        }
    });
}

const FAR_SOOT: u32 = 0x352f29;
const FAR_ROOF: u32 = 0x4b524e;

/// The masses as boxes a little inside the real ones, where the real tile is not; the tower's
/// shaft and spire always (it shows from the moor road), its dials pale by day and lit by night.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    let base = base(&f);
    let block = |g: &mut crate::meshgen::Geo, r: (f32, f32, f32, f32), h: f32, hex: u32| {
        let (x0, z0, x1, z1) = rect(r);
        col(g, hex).cuboid_m(&f.mat((x0 + x1) * 0.5, base + h * 0.5 - 0.3, (z0 + z1) * 0.5), v3(x1 - x0 - 1.2, h, z1 - z0 - 1.2), (1.0, 1.0, 1.0));
    };
    for (r, h, hex) in [
        // the hall and its roof, the pavilions and theirs
        ((-17.0, 0.0, 13.0, 16.0), 13.0, FAR_SOOT),
        ((-16.5, 3.5, 12.5, 12.5), 19.5, FAR_ROOF),
        ((-25.0, -0.6, -17.0, 16.6), 14.0, FAR_SOOT),
        ((-24.0, 2.0, -18.0, 14.0), 20.5, FAR_ROOF),
        ((13.0, -0.6, 21.0, 16.6), 14.0, FAR_SOOT),
        ((14.0, 2.0, 20.0, 14.0), 20.5, FAR_ROOF),
        // the wings and the rear range, to half their roofs' height
        ((-25.0, 16.6, -13.0, 44.0), 11.0, FAR_SOOT),
        ((9.0, 16.6, 21.0, 44.0), 11.0, FAR_SOOT),
        ((-13.0, 32.0, 9.0, 44.0), 11.0, FAR_SOOT),
    ] {
        block(&mut out.soft, r, h, hex);
    }
    block(&mut out.hard, (TOWER.0 - TH, TOWER.1 - TH, TOWER.0 + TH, TOWER.1 + TH), 35.0, FAR_SOOT);
    let (sx, sz) = (-TOWER.0, TOWER.1 + FRONT);
    let spire = f.mat(sx, base + 34.6, sz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
    col(&mut out.hard, FAR_SOOT).prism(&spire, 4.0, 0.25, 8.8, 4, false);
    for n in [(0.0f32, -1.0f32), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
        let c = at(&f, base, (TOWER.0 + n.0 * (TH - 0.55), TOWER.1 + n.1 * (TH - 0.55), DIAL.0));
        let (wide, deep) = (2.1, 0.3);
        let s = if n.0 == 0.0 { v3(wide, wide, deep) } else { v3(deep, wide, wide) };
        col(&mut out.hard, 0xcfcab8).cuboid_m(&f.mat(-(TOWER.0 + n.0 * (TH - 0.55)), c.y, TOWER.1 + n.1 * (TH - 0.55) + FRONT), s, (1.0, 1.0, 1.0));
        // (only where the real tile is not: a speck would cover the real dial)
        speck(&mut out.lit_soft, 0xffe9b0, at(&f, base, (TOWER.0 + n.0 * (TH + 0.1), TOWER.1 + n.1 * (TH + 0.1), DIAL.0)), 1.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The town hall stands where it was put: its tower closes Bank Top's straight (the street's
    /// line, carried on north, passes through the tower), and all of the building is on its site.
    #[test]
    fn the_tower_ends_bank_top() {
        let n = crate::roads::net();
        let pl = n.layout.places.iter().find(|p| p.kind == "townhall").expect("no town hall in network.txt");
        let f = F::facing(pl.x, pl.z, pl.face);
        let t = at(&f, 0.0, (TOWER.0, TOWER.1, 0.0));
        // Bank Top: (-330, -240) to (-326, -400) to the junction at (-320, -552)
        let (a, b) = ((-326.0f32, -400.0f32), (-320.0f32, -552.0f32));
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dz);
        let off = ((t.x - a.0) * dz - (t.z - a.1) * dx) / l;
        let along = ((t.x - a.0) * dx + (t.z - a.1) * dz) / l;
        assert!(off.abs() < TH + 1.0, "the tower is {off:.1} m off Bank Top's line");
        assert!(along > l + 8.0 && along < l + 40.0, "the tower is {:.1} m past the junction", along - l);
        let half = KIND.site().half;
        let (x0, z0, x1, z1) = rect((-25.0, -5.0, 29.0, 44.0));
        assert!(x0 >= -half && x1 <= half && z0 >= -half && z1 <= half, "the building is off its site");
    }
}
