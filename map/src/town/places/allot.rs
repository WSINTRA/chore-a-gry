//! Pigeon Bank Allotments: twelve plots off a cinder path up the middle and one across, each a
//! shed (or a pigeon loft) and a water butt at its far end, the odd greenhouse, and beds of what a
//! Teesside allotment grew in the late 90s: runner beans up cane A-frames and wigwams, sweet
//! peas, brassicas under netting on hoops, earthed-up potato ridges, rows of onions and leeks, a
//! rhubarb patch, sunflowers, and a bed or two dug over and left; between them carpet laid on the
//! paths, pallet compost bins, an old bath for a trough, a wheelbarrow, a fork stood in the soil.
//!
//! The leaves are alpha-cut cards on one atlas (`tex/allot.rs`, `T_ALLOT`), drawn by distance
//! like the trees (`Parts::veg`): every leaf near to, a few big cards from 85 m, a card a row
//! from 200 m, and the far map's boxes (`far`) past the loaded tiles.
//!
//! What a plot grows is decided by `plan` from where it is (`hash_xz` of its middle and of each
//! bed's), never from its number or the cell's random stream, so the plan, the builder and the
//! far stand-in agree, and nothing else on the tile moves when it changes.
//!
//! Scene 04 (`story/scenes/04-the-old-man.txt`) is staged on the first plot each side of the
//! path inside the gate: the bale, the brazier and the butt stand on a grass patch kept clear
//! there (`STAGE_GRASS`), only low crops grow between it and the gate, and a bean row stands
//! behind it for the close-ups' background (`stage_beds`).
use super::*;
use crate::math::hash_xz;
use crate::meshgen::Geo;
use crate::roads::layout::Place;
use crate::roads::{Net, P};
use crate::tex::allot::*;

/// The allotments: on a site that faces its road at any angle, and no field hedge runs on
/// through their plots.
pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "allotments",
    sign: Some((5, None)),
    build: Some(build),
    far: Some(far),
    clear: Some(clear),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    allotments(g, &at.f);
}

/// The plots' sheds and lofts, and their bean rows and sunflowers, as low boxes.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    for (r, h, hex) in far_boxes(&f) {
        SiteKit::far_box(&mut out.soft, &f, r, h, hex);
    }
}

/// Within the site (and a metre round it): a field hedge does not run on through the plots (one
/// ran up Pigeon Bank's middle path from the gate and across its plots).
fn clear(p: &Place, c: P) -> bool {
    let (dx, dz) = (c[0] - p.x, c[1] - p.z);
    (dx * p.face[0] + dz * p.face[1]).abs() < p.half + 1.0
        && (dz * p.face[0] - dx * p.face[1]).abs() < p.half + 1.0
}

/// The plots' beds run from this far along the plot (from the cross path) to `BEDS_END`.
const BEDS_START: f32 = 0.8;
const BEDS_END: f32 = 19.6;
/// The shed's far edge, along the plot.
const SHED_END: f32 = 24.9;
/// On the staged plots: the grass patch the scene stands on (across, along the plot), where no
/// bed is dug; from `STAGE_LOW` along to the gate end only low crops grow (nothing over `LOW`).
pub(crate) const STAGE_GRASS: (f32, f32, f32, f32) = (0.0, 5.0, 12.0, 22.6);
pub(crate) const STAGE_LOW: f32 = 12.0;
pub(crate) const LOW: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Crop {
    /// Runner beans up an A-frame row of canes.
    Beans,
    /// Runner beans up cane wigwams.
    Wigwams,
    SweetPeas,
    /// Cabbages under netting on hoops.
    Brassicas,
    Potatoes,
    /// Rows of onions and leeks.
    Alliums,
    Rhubarb,
    Sunflowers,
    /// Dug over, nothing in.
    Dug,
}

impl Crop {
    /// How tall it stands (metres above the bed).
    pub(crate) fn height(self) -> f32 {
        match self {
            Crop::Beans | Crop::Wigwams => 2.4,
            Crop::SweetPeas => 1.9,
            Crop::Sunflowers => 2.4,
            Crop::Brassicas => 0.85,
            Crop::Rhubarb => 0.75,
            Crop::Potatoes => 0.65,
            Crop::Alliums => 0.6,
            Crop::Dug => 0.0,
        }
    }
    /// How deep a bed of it is (along the plot).
    fn depth(self) -> f32 {
        match self {
            Crop::Beans => 1.8,
            Crop::Wigwams => 2.0,
            Crop::SweetPeas => 1.8,
            Crop::Brassicas => 2.2,
            Crop::Potatoes => 2.8,
            Crop::Alliums => 2.0,
            Crop::Rhubarb => 2.2,
            Crop::Sunflowers => 1.2,
            Crop::Dug => 2.6,
        }
    }
    fn pick(r: f32) -> Crop {
        const W: [(Crop, f32); 9] = [
            (Crop::Beans, 0.17),
            (Crop::Wigwams, 0.1),
            (Crop::SweetPeas, 0.05),
            (Crop::Brassicas, 0.14),
            (Crop::Potatoes, 0.17),
            (Crop::Alliums, 0.15),
            (Crop::Rhubarb, 0.08),
            (Crop::Sunflowers, 0.05),
            (Crop::Dug, 0.09),
        ];
        let mut a = 0.0;
        for (c, w) in W {
            a += w;
            if r < a {
                return c;
            }
        }
        Crop::Dug
    }
}

/// A bed: from `t0` to `t1` along the plot and `w0` to `w1` across it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bed {
    pub(crate) t0: f32,
    pub(crate) t1: f32,
    pub(crate) w0: f32,
    pub(crate) w1: f32,
    pub(crate) crop: Crop,
}

/// One plot, 8 m across and 25.5 m along, in the site's frame: `sx`, `sz` the quarter it is in
/// and `k` how far out from the middle path. Along it (`t`) runs from the cross path to its far
/// end by the site's fence; across it (`w`) from the middle path outwards.
pub(crate) struct Plot {
    pub(crate) sx: f32,
    pub(crate) sz: f32,
    pub(crate) k: usize,
    /// One of the two plots scene 04 is staged on.
    pub(crate) stage: bool,
    pub(crate) beds: Vec<Bed>,
    pub(crate) pigeon: bool,
    pub(crate) greenhouse: bool,
    /// Across the plot: a pallet compost bin, an old bath, a wheelbarrow (and its turn).
    pub(crate) compost: Option<f32>,
    pub(crate) bath: Option<f32>,
    pub(crate) barrow: Option<(f32, f32)>,
    /// A fork stood in a bed: (w, t).
    pub(crate) fork: Option<(f32, f32)>,
    /// Old carpet on the paths: (t0, t1, w0, w1), and which carpet.
    pub(crate) carpets: Vec<(f32, f32, f32, f32, bool)>,
}

impl Plot {
    pub(crate) fn x(&self, w: f32) -> f32 {
        self.sx * (2.4 + self.k as f32 * 9.0 + w)
    }
    pub(crate) fn z(&self, t: f32) -> f32 {
        self.sz * (2.2 + t)
    }
    /// A rectangle of the plot as one in the site's frame (x0, z0, x1, z1), least first.
    pub(crate) fn rect(&self, w0: f32, w1: f32, t0: f32, t1: f32) -> (f32, f32, f32, f32) {
        let (a, b, c, d) = (self.x(w0), self.x(w1), self.z(t0), self.z(t1));
        (a.min(b), c.min(d), a.max(b), c.max(d))
    }
    pub(crate) fn shed_w(&self) -> f32 {
        if self.pigeon {
            4.0
        } else {
            2.4
        }
    }
    pub(crate) fn shed_d(&self) -> f32 {
        if self.pigeon {
            2.4
        } else {
            1.9
        }
    }
}

/// What each plot of the site in frame `c` grows and has on it.
pub(crate) fn plan(c: &F) -> Vec<Plot> {
    let mut out = vec![];
    for q in 0..4 {
        let (sx, sz) = (
            if q % 2 == 0 { -1.0 } else { 1.0 },
            if q < 2 { -1.0 } else { 1.0 },
        );
        for k in 0..3 {
            let mut p = Plot {
                sx,
                sz,
                k,
                stage: k == 0 && sz < 0.0,
                beds: vec![],
                pigeon: false,
                greenhouse: false,
                compost: None,
                bath: None,
                barrow: None,
                fork: None,
                carpets: vec![],
            };
            let at = move |w: f32, t: f32| c.p(sx * (2.4 + k as f32 * 9.0 + w), sz * (2.2 + t));
            let (mx, mz) = at(4.0, 12.75);
            let r = |salt: u32| hash_xz(mx, mz, salt);
            // a plot that has been let go and dug over, with carpet down to keep the weeds off
            let dug = !p.stage && r(5) < 0.2;
            p.beds = if p.stage {
                stage_beds(&at)
            } else {
                let mut beds = vec![];
                let mut t = BEDS_START;
                while t < BEDS_END - 1.2 {
                    let (bx, bz) = at(4.0, t);
                    let crop = if dug && hash_xz(bx, bz, 13) < 0.8 {
                        Crop::Dug
                    } else {
                        Crop::pick(hash_xz(bx, bz, 11))
                    };
                    let t1 = (t + crop.depth()).min(BEDS_END);
                    let crop = if t1 - t < crop.depth() * 0.7 {
                        Crop::Alliums
                    } else {
                        crop
                    };
                    // two tall beds a plot at most: the rest is what grows low
                    let crop = if crop.height() > 1.0
                        && beds.iter().filter(|b: &&Bed| b.crop.height() > 1.0).count() >= 2
                    {
                        [Crop::Potatoes, Crop::Alliums, Crop::Brassicas]
                            [(hash_xz(bx, bz, 12) * 2.999) as usize]
                    } else {
                        crop
                    };
                    // one netted bed a plot, and not the same crop in two beds running
                    let low = [Crop::Potatoes, Crop::Alliums, Crop::Rhubarb, Crop::Dug];
                    let mut crop = if crop == Crop::Brassicas
                        && beds.iter().any(|b: &Bed| b.crop == Crop::Brassicas)
                    {
                        low[(hash_xz(bx, bz, 14) * 3.999) as usize]
                    } else {
                        crop
                    };
                    if !dug && beds.last().is_some_and(|b: &Bed| b.crop == crop) {
                        crop = low.into_iter().find(|c| *c != crop).unwrap();
                    }
                    let t1 = (t + crop.depth()).min(BEDS_END);
                    beds.push(Bed {
                        t0: t,
                        t1,
                        w0: 0.5,
                        w1: 7.5,
                        crop,
                    });
                    t = t1 + 0.6;
                }
                beds
            };
            // (on a staged plot nothing tall between the scene and the gate, whatever is chosen)
            let stage = p.stage;
            for b in p
                .beds
                .iter_mut()
                .filter(|b| stage && b.t1 > STAGE_LOW && b.crop.height() > LOW)
            {
                b.crop = Crop::Alliums;
            }
            // carpet on some of the paths between the beds (and over a dug bed)
            for (i, b) in p.beds.iter().enumerate() {
                let (bx, bz) = at(4.0, b.t1);
                if hash_xz(bx, bz, 17) < if dug { 0.7 } else { 0.3 } && i + 1 < p.beds.len() {
                    let w0 = 0.3 + hash_xz(bx, bz, 18) * 2.5;
                    p.carpets.push((
                        b.t1 + 0.04,
                        b.t1 + 0.56,
                        w0,
                        (w0 + 2.0 + hash_xz(bx, bz, 19) * 3.0).min(7.7),
                        hash_xz(bx, bz, 20) < 0.5,
                    ));
                }
                if b.crop == Crop::Dug && hash_xz(bx, bz, 21) < 0.4 {
                    p.carpets.push((
                        b.t0 + 0.2,
                        b.t1 - 0.2,
                        b.w0 + 0.4,
                        b.w0 + 2.4,
                        hash_xz(bx, bz, 22) < 0.5,
                    ));
                }
            }
            p.pigeon = !p.stage && r(1) < 0.22;
            p.greenhouse = !p.stage && !p.pigeon && r(2) < 0.45;
            // the strip between the beds and the shed
            p.compost = if p.stage {
                Some(6.4)
            } else {
                (r(3) < 0.55).then_some(1.1)
            };
            p.bath = (!p.stage && r(4) < 0.4).then_some(3.3);
            p.barrow = (!p.stage && r(6) < 0.4).then(|| (5.6 + r(7) * 1.2, r(8) * TAU));
            // the fork: in a dug bed if there is one, else now and then in the last bed
            let last = p
                .beds
                .iter()
                .rev()
                .find(|b| {
                    b.crop == Crop::Dug
                        || (r(9) < 0.3 && b.crop.height() < 1.0 && b.crop != Crop::Brassicas)
                })
                .copied();
            p.fork = last.filter(|b| !(stage && b.t1 > STAGE_LOW)).map(|b| {
                (
                    b.w0 + 1.0 + r(10) * (b.w1 - b.w0 - 2.0),
                    (b.t0 + b.t1) * 0.5,
                )
            });
            out.push(p);
        }
    }
    out
}

/// The beds of a staged plot: whatever the place gives at the cross-path end, a bean row across
/// the plot behind where the old man sits (the close-ups' background), and from `STAGE_LOW` to
/// the gate only a narrow strip of low crops beyond the grass the scene stands on.
fn stage_beds(at: &dyn Fn(f32, f32) -> (f32, f32)) -> Vec<Bed> {
    let low = [
        Crop::Alliums,
        Crop::Potatoes,
        Crop::Brassicas,
        Crop::Rhubarb,
        Crop::Dug,
    ];
    let pick = |t: f32, salt: u32| {
        let (x, z) = at(4.0, t);
        hash_xz(x, z, salt)
    };
    vec![
        Bed {
            t0: 0.8,
            t1: 3.4,
            w0: 0.5,
            w1: 7.5,
            crop: Crop::pick(pick(0.8, 11)),
        },
        Bed {
            t0: 4.0,
            t1: 6.6,
            w0: 0.5,
            w1: 7.5,
            crop: low[(pick(4.0, 11) * 4.999) as usize],
        },
        Bed {
            t0: 7.2,
            t1: 9.0,
            w0: 0.5,
            w1: 7.5,
            crop: if pick(7.2, 11) < 0.5 {
                Crop::Rhubarb
            } else {
                Crop::Alliums
            },
        },
        Bed {
            t0: 9.6,
            t1: 11.4,
            w0: 0.9,
            w1: 7.1,
            crop: Crop::Beans,
        },
        Bed {
            t0: STAGE_LOW,
            t1: 15.6,
            w0: STAGE_GRASS.1 + 0.4,
            w1: 7.6,
            crop: Crop::Alliums,
        },
        Bed {
            t0: 16.2,
            t1: 19.4,
            w0: STAGE_GRASS.1 + 0.4,
            w1: 7.6,
            crop: Crop::Potatoes,
        },
    ]
}

/// Where things go on one plot, in the world.
struct Lay<'a> {
    c: &'a F,
    p: &'a Plot,
    lift: f32,
    /// Unit vectors on the map across (w) and along (t) the plot.
    aw: V3,
    at: V3,
}

impl Lay<'_> {
    /// The point `w` across and `t` along the plot, `dy` above the ground.
    fn pt(&self, w: f32, t: f32, dy: f32) -> V3 {
        let (x, z) = self.c.p(self.p.x(w), self.p.z(t));
        v3(x, ground_y(x, z) + dy - self.lift, z)
    }
}

const UP: V3 = V3::new(0.0, 1.0, 0.0);
/// The beds' earth stands this far over the ground (`Gen::top`), and what grows in it on that.
const BED_Y: f32 = 0.15;

/// A random number from a point in the world (its height too) and a salt.
fn rh(p: V3, salt: u32) -> f32 {
    hash_xz(p.x, p.z + p.y * 3.7, salt)
}

/// A two-sided card on the atlas: its foot's middle at `foot`, `right` half its width, `up` its
/// height, lit with one soft normal `n` on both faces.
fn card(g: &mut Geo, foot: V3, right: V3, up: V3, n: V3, cell: (u8, u8), flip: bool) {
    let (u0, v0, u1, v1) = cell_uv(cell);
    let (ua, ub) = if flip { (u1, u0) } else { (u0, u1) };
    let p = [
        foot - right,
        foot + right,
        foot + right + up,
        foot - right + up,
    ];
    let uv = [(ua, v1), (ub, v1), (ub, v0), (ua, v0)];
    let n = n.try_normalize(1e-6).unwrap_or(UP);
    g.quad_n(p, uv, [n; 4]);
    g.quad_n(
        [p[3], p[2], p[1], p[0]],
        [uv[3], uv[2], uv[1], uv[0]],
        [n; 4],
    );
}

/// A round rod from `a` to `b` in one of the atlas's flat colours.
fn rod(g: &mut Geo, a: V3, b: V3, r0: f32, r1: f32, sides: usize, sw: u8) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-4 {
        return;
    }
    let rot = UnitQuaternion::rotation_between(&Vector3::y(), &(d / len))
        .unwrap_or_else(|| UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI));
    let keep = g.uv_fix;
    g.uv_fix = Some(swatch_uv(sw));
    g.prism(
        &(Matrix4::new_translation(&a) * rot.to_homogeneous()),
        r0,
        r1,
        len,
        sides,
        false,
    );
    g.uv_fix = keep;
}

/// A small box at `c`, `s` in size, square to the map, in a flat colour of the atlas.
fn knot(g: &mut Geo, c: V3, s: f32, sw: u8) {
    let keep = g.uv_fix;
    g.uv_fix = Some(swatch_uv(sw));
    g.cuboid(c, v3(s, s * 1.4, s));
    g.uv_fix = keep;
}

/// The leaves up one cane from `foot` to `top`, leaning out along `out` (unit, level): at every
/// level of detail.
fn vine(g: &mut Gen, foot: V3, top: V3, out: V3, cells: [(u8, u8); 3], levels: usize) {
    let along = (top - foot).normalize();
    let side = out
        .cross(&along)
        .try_normalize(1e-6)
        .unwrap_or(v3(1.0, 0.0, 0.0));
    let len = (top - foot).norm();
    for j in 0..levels {
        let f = 0.07 + 0.9 * j as f32 / levels as f32;
        let at = foot + (top - foot) * f;
        let r = |s: u32| rh(at, s);
        let a = (r(1) - 0.5) * 1.6;
        let right = side * a.cos() + out * a.sin();
        let (hw, h) = (0.23 + 0.08 * r(2), len * (0.24 + 0.07 * r(3)));
        // flowers through the middle, pods lower down, plain leaves the rest
        let cell = if r(4) < 0.28 && f > 0.25 {
            cells[1]
        } else if r(4) > 0.84 && f < 0.8 {
            cells[2]
        } else {
            cells[0]
        };
        let n = out + UP * 0.6;
        let base = at - along * h * 0.4 + out * (0.03 + 0.06 * r(5));
        card(
            g.p.veg(0, T_ALLOT),
            base,
            right * hw,
            along * h,
            n,
            cell,
            r(6) > 0.5,
        );
        if r(7) < 0.3 {
            let a2 = a + 1.3;
            card(
                g.p.veg(0, T_ALLOT),
                base + along * h * 0.3,
                (side * a2.cos() + out * a2.sin()) * hw * 0.9,
                along * h * 0.9,
                n,
                cells[0],
                r(8) > 0.5,
            );
        }
    }
    // from 85 m: two bigger cards
    for f in [0.28f32, 0.68] {
        let at = foot + (top - foot) * f;
        let a = (rh(at, 1) - 0.5) * 1.2;
        card(
            g.p.veg(1, T_ALLOT),
            at - along * len * 0.22 + out * 0.05,
            (side * a.cos() + out * a.sin()) * 0.32,
            along * len * 0.48,
            out + UP * 0.6,
            if f > 0.5 { cells[1] } else { cells[0] },
            rh(at, 6) > 0.5,
        );
    }
}

/// Runner beans up an A-frame row: pairs of canes crossed near the top every half metre along
/// the bed, a cane laid along the crossings, each crossing tied with twine.
fn bean_row(g: &mut Gen, l: &Lay, b: &Bed) {
    let tm = (b.t0 + b.t1) * 0.5;
    let n = (((b.w1 - b.w0 - 0.4) / 0.5).floor() as usize).max(1);
    let sp = (b.w1 - b.w0 - 0.4) / n as f32;
    let h = 1.85 + 0.15 * rh(l.pt(b.w0, tm, 0.0), 30);
    for i in 0..=n {
        let w = b.w0 + 0.2 + i as f32 * sp;
        let cross = l.pt(w, tm, BED_Y + h);
        for s in [-1.0f32, 1.0] {
            let foot = l.pt(w, tm + s * 0.34, BED_Y - 0.05);
            let top = foot + (cross - foot) * 1.16;
            rod(g.p.veg(0, T_ALLOT), foot, top, 0.012, 0.009, 3, SW_CANE);
            vine(g, foot, cross, l.at * s, [BEAN, BEAN_FLOWER, BEAN_POD], 6);
        }
        knot(g.p.veg(0, T_ALLOT), cross, 0.035, SW_TWINE);
        // over the top: a tangle of vine that has run past the canes
        let r = |s: u32| rh(cross, s);
        let lean = (l.at * (r(40) - 0.5) * 0.8 + UP).normalize();
        card(
            g.p.veg(0, T_ALLOT),
            cross - lean * 0.1,
            l.aw * 0.22,
            lean * 0.42,
            UP,
            if r(41) < 0.4 { BEAN_FLOWER } else { BEAN },
            r(42) > 0.5,
        );
        // from 200 m: a card a pair, across the row
        card(
            g.p.veg(2, T_ALLOT),
            l.pt(w, tm, BED_Y),
            l.aw * sp * 0.6,
            UP * (h + 0.1),
            l.at + UP * 0.5,
            BEAN,
            i % 2 == 0,
        );
    }
    let (a, z) = (
        l.pt(b.w0 + 0.05, tm, BED_Y + h + 0.02),
        l.pt(b.w1 - 0.05, tm, BED_Y + h + 0.02),
    );
    rod(g.p.veg(0, T_ALLOT), a, z, 0.011, 0.011, 4, SW_CANE);
}

/// Runner beans (or sweet peas) up cane wigwams: canes in a ring drawn in to a tie at the top.
fn wigwams(g: &mut Gen, l: &Lay, b: &Bed, peas: bool) {
    let tm = (b.t0 + b.t1) * 0.5;
    let n = (((b.w1 - b.w0) / 2.3).floor() as usize).max(1);
    let sp = (b.w1 - b.w0) / n as f32;
    let cells = if peas {
        [SWEETPEA; 3]
    } else {
        [BEAN, BEAN_FLOWER, BEAN_POD]
    };
    for i in 0..n {
        let w = b.w0 + sp * (i as f32 + 0.5);
        let c = l.pt(w, tm, BED_Y);
        let r = |s: u32| rh(c, s);
        let (h, rad) = if peas {
            (1.6 + 0.2 * r(50), 0.38)
        } else {
            (2.0 + 0.2 * r(50), 0.5)
        };
        let canes = if peas {
            6
        } else {
            6 + (r(51) * 2.999) as usize
        };
        let apex = c + UP * h;
        for k in 0..canes {
            let a = k as f32 / canes as f32 * TAU + r(52);
            let out = l.aw * a.cos() + l.at * a.sin();
            let foot = c + out * rad - UP * 0.05;
            let top = foot + (apex - foot) * 1.14;
            rod(g.p.veg(0, T_ALLOT), foot, top, 0.012, 0.009, 3, SW_CANE);
            vine(
                g,
                foot,
                apex - out * 0.04,
                out,
                cells,
                if peas { 5 } else { 6 },
            );
        }
        knot(g.p.veg(0, T_ALLOT), apex, 0.04, SW_TWINE);
        for (k, d) in [l.aw, l.at].into_iter().enumerate() {
            card(
                g.p.veg(2, T_ALLOT),
                c,
                d * rad * 1.1,
                UP * h,
                d.cross(&UP) + UP * 0.5,
                cells[0],
                k == 0,
            );
        }
    }
}

/// Cabbages in two rows under a tunnel of netting on hoops of black or blue alkathene pipe.
fn brassicas(g: &mut Gen, l: &Lay, b: &Bed) {
    let tm = (b.t0 + b.t1) * 0.5;
    let (wa, wb) = (b.w0 + 0.3, b.w1 - 0.3);
    let (hw, ht) = (0.62, 0.72);
    let pipe = if rh(l.pt(wa, tm, 0.0), 60) < 0.5 {
        SW_PIPE
    } else {
        SW_PIPE_BLUE
    };
    const SEG: usize = 6;
    let arc = |w: f32, j: usize| {
        let th = PI * j as f32 / SEG as f32;
        l.pt(w, tm - hw * th.cos(), BED_Y - 0.02 + ht * th.sin())
    };
    let hoops = (((wb - wa) / 1.5).ceil() as usize).max(1);
    let hw_of = |i: usize| wa + (wb - wa) * i as f32 / hoops as f32;
    let (u0, v0, u1, v1) = cell_uv(NET);
    for i in 0..=hoops {
        for j in 0..SEG {
            rod(
                g.p.veg(0, T_ALLOT),
                arc(hw_of(i), j),
                arc(hw_of(i), j + 1),
                0.011,
                0.011,
                3,
                pipe,
            );
        }
    }
    // the netting over them: square mesh, a few inches to the square
    let net = g.p.veg(0, T_ALLOT);
    for i in 0..hoops {
        for j in 0..SEG {
            let p = [
                arc(hw_of(i), j),
                arc(hw_of(i + 1), j),
                arc(hw_of(i + 1), j + 1),
                arc(hw_of(i), j + 1),
            ];
            let th = PI * (j as f32 + 0.5) / SEG as f32;
            let n = l.at * -th.cos() + UP * th.sin();
            // (the whole cell to a hoop's length, a third of it to a segment of the arc: a mesh
            // of a couple of inches)
            let (va, vb) = (
                v0 + (v1 - v0) * (j % 3) as f32 * 0.33,
                v0 + (v1 - v0) * ((j % 3) as f32 * 0.33 + 0.33),
            );
            let uv = [(u0, va), (u1, va), (u1, vb), (u0, vb)];
            net.quad_n(p, uv, [n; 4]);
            net.quad_n(
                [p[3], p[2], p[1], p[0]],
                [uv[3], uv[2], uv[1], uv[0]],
                [n; 4],
            );
        }
    }
    // the cabbages: a heart and outer leaves splayed round it
    let per = (((wb - wa - 0.2) / 0.62).floor() as usize).max(1);
    for row in [-0.3f32, 0.3] {
        for i in 0..=per {
            let w = wa + 0.3 + (wb - wa - 0.6) * (i as f32 + 0.25 + row * 0.8) / (per as f32 + 0.5);
            let c = l.pt(w, tm + row, BED_Y + 0.1);
            let r = |s: u32| rh(c, s);
            let s = 0.85 + 0.35 * r(61);
            for lod in [0, 1] {
                g.p.veg(lod, T_ALLOT)
                    .ball(c, v3(0.12, 0.1, 0.12) * s, 5, 2, swatch_uv(SW_CABBAGE));
            }
            for k in 0..4 {
                let a = k as f32 / 4.0 * TAU + r(62) * 1.2;
                let out = l.aw * a.cos() + l.at * a.sin();
                let up = (out * 0.8 + UP * (0.45 + 0.3 * rh(c, 63 + k))).normalize() * 0.3 * s;
                let right = UP.cross(&out).normalize() * 0.15 * s;
                card(
                    g.p.veg(0, T_ALLOT),
                    c - UP * 0.07,
                    right,
                    up,
                    out * 0.3 + UP,
                    CABBAGE,
                    k % 2 == 0,
                );
            }
        }
    }
}

/// Potatoes earthed up in ridges, the haulm bushy along their tops.
fn potatoes(g: &mut Gen, l: &Lay, b: &Bed) {
    let (tu, tv) = tile_m(T_SOIL);
    let mut t = b.t0 + 0.45;
    while t <= b.t1 - 0.35 {
        // the ridge: a low ridge of earth in a few lengths, following the ground
        const N: usize = 4;
        let (half, h) = (0.32, 0.2);
        let soil = g.p.tex(T_SOIL);
        for i in 0..N {
            let (wa, wb) = (
                b.w0 + 0.2 + (b.w1 - b.w0 - 0.4) * i as f32 / N as f32,
                b.w0 + 0.2 + (b.w1 - b.w0 - 0.4) * (i + 1) as f32 / N as f32,
            );
            for s in [-1.0f32, 1.0] {
                let q = [
                    l.pt(wa, t + s * half, BED_Y - 0.02),
                    l.pt(wb, t + s * half, BED_Y - 0.02),
                    l.pt(wb, t, BED_Y + h),
                    l.pt(wa, t, BED_Y + h),
                ];
                // facing out of the ridge, however the plot's frame is mirrored
                let q = if (q[1] - q[0]).cross(&(q[3] - q[0])).dot(&(l.at * s + UP)) > 0.0 {
                    q
                } else {
                    [q[1], q[0], q[3], q[2]]
                };
                soil.quad(q, q.map(|p| (p.x / tu, p.z / tv)));
            }
        }
        let mut w = b.w0 + 0.4;
        let mut k = 0;
        while w < b.w1 - 0.3 {
            let c = l.pt(w, t, BED_Y + h - 0.06);
            let r = |s: u32| rh(c, s);
            let s = 0.8 + 0.4 * r(70);
            let a = r(71) * PI;
            for (j, d) in [a, a + PI * 0.5].into_iter().enumerate() {
                let dir = l.aw * d.cos() + l.at * d.sin();
                card(
                    g.p.veg(0, T_ALLOT),
                    c,
                    dir * 0.27 * s,
                    UP * 0.5 * s,
                    UP + dir.cross(&UP) * 0.4,
                    POTATO,
                    j == 0,
                );
            }
            if k % 2 == 0 {
                card(
                    g.p.veg(1, T_ALLOT),
                    c,
                    l.aw * 0.45,
                    UP * 0.6 * s,
                    UP + l.at * 0.5,
                    POTATO,
                    false,
                );
            }
            w += 0.5;
            k += 1;
        }
        t += 0.8;
    }
}

/// Rows of onions (sets, the tops starting to flop) and leeks blanched up.
fn alliums(g: &mut Gen, l: &Lay, b: &Bed) {
    let mut t = b.t0 + 0.3;
    let mut row = 0;
    while t <= b.t1 - 0.2 {
        let leek = (row + (rh(l.pt(b.w0, t, 0.0), 80) * 2.0) as usize) % 3 == 0;
        let (cell, h, cw) = if leek {
            (LEEK, 0.55, 0.26)
        } else {
            (ONION, 0.28, 0.26)
        };
        let mut w = b.w0 + 0.2 + cw;
        let mut k = 0;
        while w < b.w1 - 0.2 - cw * 0.5 {
            let c = l.pt(w, t, BED_Y - 0.01);
            let n = UP + l.at * 0.3;
            card(
                g.p.veg(0, T_ALLOT),
                c + l.at * 0.035,
                l.aw * cw,
                UP * h,
                n,
                cell,
                k % 2 == 0,
            );
            card(
                g.p.veg(0, T_ALLOT),
                c - l.at * 0.035 + l.aw * cw * 0.5,
                l.aw * cw,
                UP * h * 0.95,
                n,
                cell,
                k % 2 == 1,
            );
            if k % 2 == 0 {
                card(
                    g.p.veg(1, T_ALLOT),
                    c + l.aw * cw,
                    l.aw * cw * 2.0,
                    UP * h,
                    n,
                    cell,
                    false,
                );
            }
            w += cw * 2.0;
            k += 1;
        }
        t += if leek { 0.48 } else { 0.4 };
        row += 1;
    }
}

/// Rhubarb crowns: big crinkled leaves splayed out on red stalks, one now and then forced under
/// an upturned bucket.
fn rhubarb(g: &mut Gen, l: &Lay, b: &Bed) {
    let tm = (b.t0 + b.t1) * 0.5;
    let n = (((b.w1 - b.w0) / 1.7).floor() as usize).max(1);
    let sp = (b.w1 - b.w0) / n as f32;
    for i in 0..n {
        let c = l.pt(
            b.w0 + sp * (i as f32 + 0.5),
            tm + (rh(l.pt(b.w0 + sp * i as f32, tm, 0.0), 90) - 0.5) * 0.4,
            BED_Y,
        );
        let r = |s: u32| rh(c, s);
        let forced = r(91) < 0.25;
        let leaves = if forced {
            4
        } else {
            6 + (r(92) * 2.0) as usize
        };
        for k in 0..leaves {
            let a = k as f32 / leaves as f32 * TAU + r(93);
            let out = l.aw * a.cos() + l.at * a.sin();
            let s = 0.8 + 0.4 * rh(c + out, 94);
            let end = c + out * 0.28 * s + UP * (0.38 + 0.12 * rh(c + out, 95)) * s;
            rod(g.p.veg(0, T_ALLOT), c, end, 0.022, 0.016, 3, SW_RHUBARB);
            let up = (out * 0.85 + UP * (0.35 + 0.3 * rh(c + out, 96))).normalize() * 0.6 * s;
            let right = UP.cross(&out).normalize() * 0.31 * s;
            card(
                g.p.veg(0, T_ALLOT),
                end - up * 0.08,
                right,
                up,
                out * 0.25 + UP,
                RHUBARB,
                k % 2 == 0,
            );
            if k % 2 == 0 {
                card(
                    g.p.veg(1, T_ALLOT),
                    end,
                    right * 1.3,
                    up * 1.2,
                    out * 0.25 + UP,
                    RHUBARB,
                    false,
                );
            }
        }
        if forced {
            let o = (l.aw + l.at).normalize() * 0.05;
            let m = Matrix4::new_translation(&(c + o - UP * 0.02));
            let keep = g.p.veg(0, T_ALLOT).uv_fix;
            let v = g.p.veg(0, T_ALLOT);
            v.uv_fix = Some(swatch_uv(SW_PIPE));
            v.prism(&m, 0.2, 0.15, 0.34, 8, true);
            v.uv_fix = keep;
        }
    }
}

/// A row of sunflowers, their heads turned to the paths and nodding.
fn sunflowers(g: &mut Gen, l: &Lay, b: &Bed) {
    let tm = (b.t0 + b.t1) * 0.5;
    let n = (((b.w1 - b.w0 - 0.4) / 0.8).floor() as usize).clamp(1, 7);
    let sp = (b.w1 - b.w0) / n as f32;
    for i in 0..n {
        let c = l.pt(b.w0 + sp * (i as f32 + 0.5), tm, BED_Y - 0.03);
        let r = |s: u32| rh(c, s);
        let h = 1.5 + 0.8 * r(100);
        let top = c + UP * h + l.aw * (r(101) - 0.5) * 0.2;
        rod(g.p.veg(0, T_ALLOT), c, top, 0.022, 0.014, 5, SW_STEM);
        rod(g.p.veg(1, T_ALLOT), c, top, 0.03, 0.02, 3, SW_STEM);
        for k in 0..4 {
            let f = 0.25 + 0.17 * k as f32;
            let a = k as f32 * 2.4 + r(102);
            let out = l.aw * a.cos() + l.at * a.sin();
            let at = c + (top - c) * f;
            card(
                g.p.veg(0, T_ALLOT),
                at,
                UP.cross(&out).normalize() * 0.15,
                (out * 0.8 + UP * 0.45).normalize() * 0.32,
                out * 0.3 + UP,
                SUN_LEAF,
                k % 2 == 0,
            );
        }
        // the head faces the cross path, turned a little and nodding
        let a = (r(103) - 0.5) * 1.0;
        let face = (-l.at * a.cos() + l.aw * a.sin() - UP * (0.25 + 0.25 * r(104))).normalize();
        let upc = (UP - face * face.y).normalize();
        let right = upc.cross(&face).normalize();
        let size = 0.2 + 0.05 * r(105);
        let foot = top - upc * size + face * 0.04;
        for lod in [0, 1, 2] {
            card(
                g.p.veg(lod, T_ALLOT),
                foot,
                right * size,
                upc * size * 2.0,
                face,
                SUN_HEAD,
                false,
            );
        }
    }
}

/// Weeds along the edge of a bed.
fn weeds(g: &mut Gen, l: &Lay, b: &Bed, t: f32) {
    let mut w = b.w0 + 0.2;
    while w < b.w1 - 0.4 {
        let c = l.pt(w, t, BED_Y - 0.03);
        if rh(c, 110) < 0.6 {
            card(
                g.p.veg(0, T_ALLOT),
                c,
                l.aw * 0.3,
                UP * (0.2 + 0.12 * rh(c, 111)),
                UP + l.at * 0.3,
                WEEDS,
                rh(c, 112) > 0.5,
            );
        }
        w += 0.6;
    }
}

/// Old carpet laid on the soil, in lengths that follow the ground.
fn carpet(g: &mut Gen, l: &Lay, (t0, t1, w0, w1, other): (f32, f32, f32, f32, bool)) {
    let (u0, v0, u1, v1) = cell_uv(if other { CARPET_B } else { CARPET });
    let (along, n) = if w1 - w0 > t1 - t0 {
        (true, ((w1 - w0) / 1.4).ceil() as usize)
    } else {
        (false, ((t1 - t0) / 1.4).ceil() as usize)
    };
    let geo = g.p.tex(T_ALLOT);
    for i in 0..n {
        let (s0, s1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let q = if along {
            let (a, b) = (w0 + (w1 - w0) * s0, w0 + (w1 - w0) * s1);
            [
                l.pt(a, t0, 0.17),
                l.pt(b, t0, 0.17),
                l.pt(b, t1, 0.17),
                l.pt(a, t1, 0.17),
            ]
        } else {
            let (a, b) = (t0 + (t1 - t0) * s0, t0 + (t1 - t0) * s1);
            [
                l.pt(w0, a, 0.17),
                l.pt(w1, a, 0.17),
                l.pt(w1, b, 0.17),
                l.pt(w0, b, 0.17),
            ]
        };
        let (ua, ub) = if i % 2 == 0 { (u0, u1) } else { (u1, u0) };
        let uv = [(ua, v1), (ub, v1), (ub, v0), (ua, v0)];
        // wound up-facing whichever way the plot's frame is mirrored
        let n = (q[1] - q[0]).cross(&(q[3] - q[0]));
        if n.y >= 0.0 {
            geo.quad(q, uv);
        } else {
            geo.quad([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
        }
    }
}

/// A compost bin of three pallets stood on edge, the heap in it.
fn compost(g: &mut Gen, l: &Lay, w: f32) {
    let (t0, t1) = (BEDS_END + 0.3, BEDS_END + 1.5);
    let (w0, w1) = (w - 0.6, w + 0.6);
    let p = l.p;
    let mid = l.pt(w, (t0 + t1) * 0.5, 0.0);
    let c = l.c;
    on_ground(g, mid.x, mid.z, |g| {
        let wood = [0x8a7656, 0x9a8462, 0x7a6a50][(rh(mid, 120) * 2.999) as usize];
        // the back (far side) and the two sides: upright boards with gaps between, nailed to
        // three bearers on the outside
        let walls = [
            (w0, w1, t1 - 0.1, t1, true, (w0, w1, t1, t1 + 0.06)),
            (w0, w0 + 0.1, t0, t1, false, (w0 - 0.06, w0, t0, t1)),
            (w1 - 0.1, w1, t0, t1, false, (w1, w1 + 0.06, t0, t1)),
        ];
        for (a0, a1, b0, b1, across, bearer) in walls {
            for s in 0..5 {
                let (f0, f1) = (0.04 + s as f32 * 0.2, 0.04 + s as f32 * 0.2 + 0.13);
                let (x0, z0, x1, z1) = if across {
                    p.rect(a0 + (a1 - a0) * f0, a0 + (a1 - a0) * f1, b0, b1)
                } else {
                    p.rect(a0, a1, b0 + (b1 - b0) * f0, b0 + (b1 - b0) * f1)
                };
                g.cbox(c, wood, x0, z0, x1, z1, 0.0, 1.0);
            }
            let (x0, z0, x1, z1) = p.rect(bearer.0, bearer.1, bearer.2, bearer.3);
            for y in [0.1f32, 0.5, 0.88] {
                g.cbox(c, 0x6a5a44, x0, z0, x1, z1, y, y + 0.08);
            }
        }
        g.heap(
            T_SOIL,
            mid.x,
            mid.z,
            0.45,
            0.45,
            0.65,
            (rh(mid, 121) * 1000.0) as u32,
        );
    });
    let (x0, z0, x1, z1) = p.rect(w0, w1, t0, t1);
    g.gcoll(c, x0, z0, x1, z1, 1.0, false);
}

/// An old cast-iron bath on its feet, white enamel chipped, full of green water: a trough.
fn bath(g: &mut Gen, l: &Lay, w: f32) {
    let (t0, t1) = (BEDS_END + 0.4, BEDS_END + 1.1);
    let (w0, w1) = (w - 0.8, w + 0.8);
    let p = l.p;
    let c = l.c;
    let mid = l.pt(w, (t0 + t1) * 0.5, 0.0);
    on_ground(g, mid.x, mid.z, |g| {
        const ENAMEL: u32 = 0xe2ded2;
        let (y0, y1) = (0.14, 0.62);
        let e = 0.05;
        for (a, b, cc, d) in [
            (w0, w1, t0, t0 + e),
            (w0, w1, t1 - e, t1),
            (w0, w0 + e, t0, t1),
            (w1 - e, w1, t0, t1),
        ] {
            let (x0, z0, x1, z1) = p.rect(a, b, cc, d);
            g.cbox(c, ENAMEL, x0, z0, x1, z1, y0, y1);
        }
        // the rolled rim, the bottom, and the water
        for (a, b, cc, d) in [
            (w0 - 0.02, w1 + 0.02, t0 - 0.02, t0 + 0.04),
            (w0 - 0.02, w1 + 0.02, t1 - 0.04, t1 + 0.02),
            (w0 - 0.02, w0 + 0.04, t0, t1),
            (w1 - 0.04, w1 + 0.02, t0, t1),
        ] {
            let (x0, z0, x1, z1) = p.rect(a, b, cc, d);
            g.cbox(c, 0xeeeae0, x0, z0, x1, z1, y1, y1 + 0.03);
        }
        let (x0, z0, x1, z1) = p.rect(w0, w1, t0, t1);
        g.cbox(c, 0xd4d0c4, x0, z0, x1, z1, y0, y0 + 0.04);
        let (x0, z0, x1, z1) = p.rect(w0 + e, w1 - e, t0 + e, t1 - e);
        let m = c.mat((x0 + x1) * 0.5, 0.52, (z0 + z1) * 0.5);
        g.p.gloss(0x2c3a2a).cuboid_m(
            &m,
            v3((x1 - x0).abs(), 0.02, (z1 - z0).abs()),
            (1.0, 1.0, 1.0),
        );
        // chips in the enamel, rust showing, and the feet
        for f in [0.2f32, 0.55, 0.8] {
            let (x0, z0, x1, z1) = p.rect(
                w0 + (w1 - w0) * f,
                w0 + (w1 - w0) * f + 0.06,
                t0 - 0.006,
                t0,
            );
            g.cbox(c, 0x5a3a24, x0, z0, x1, z1, 0.35 + f * 0.15, 0.4 + f * 0.15);
        }
        for (a, b) in [
            (w0 + 0.12, t0 + 0.1),
            (w1 - 0.12, t0 + 0.1),
            (w0 + 0.12, t1 - 0.1),
            (w1 - 0.12, t1 - 0.1),
        ] {
            let (x0, z0, x1, z1) = p.rect(a - 0.05, a + 0.05, b - 0.05, b + 0.05);
            g.cbox(c, 0x2a2826, x0, z0, x1, z1, 0.0, y0);
        }
    });
    let (x0, z0, x1, z1) = p.rect(w0, w1, t0, t1);
    g.gcoll(c, x0, z0, x1, z1, 0.62, false);
}

/// A wheelbarrow parked on the strip by the shed, at any angle.
fn barrow(g: &mut Gen, l: &Lay, w: f32, yaw: f32) {
    let o = l.pt(w, BEDS_END + 1.4, 0.0);
    let f = F::free(o.x, o.z, yaw.cos(), yaw.sin());
    on_ground(g, o.x, o.z, |g| {
        let tray = if rh(o, 130) < 0.5 { 0x8c9298 } else { 0x2f6a3a };
        // the pan: a floor and four walls, the front higher
        g.cbox(&f, tray, -0.3, -0.35, 0.3, 0.35, 0.32, 0.35);
        g.cbox(&f, tray, -0.36, -0.42, 0.36, -0.38, 0.33, 0.62);
        g.cbox(&f, tray, -0.36, 0.38, 0.36, 0.42, 0.33, 0.56);
        for s in [-1.0f32, 1.0] {
            g.cbox(
                &f,
                tray,
                s * 0.34 - 0.02,
                -0.4,
                s * 0.34 + 0.02,
                0.4,
                0.33,
                0.58,
            );
            // handles running back, and the legs
            g.cbox(
                &f,
                0x3a3c3e,
                s * 0.26 - 0.02,
                0.0,
                s * 0.26 + 0.02,
                1.15,
                0.3,
                0.34,
            );
            g.cbox(
                &f,
                0x3a3c3e,
                s * 0.26 - 0.02,
                0.5,
                s * 0.26 + 0.02,
                0.54,
                0.0,
                0.32,
            );
            g.cbox(
                &f,
                0x1c1c1c,
                s * 0.26 - 0.022,
                1.0,
                s * 0.26 + 0.022,
                1.15,
                0.29,
                0.35,
            );
        }
        // the wheel at the front
        let m = f.mat(0.0, 0.17, -0.55)
            * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), PI * 0.5).to_homogeneous()
            * tr(0.0, -0.05, 0.0);
        g.p.col(0x1a1a1a).prism(&m, 0.17, 0.17, 0.1, 10, true);
    });
}

/// A garden fork stood in the soil, leaning.
fn fork(g: &mut Gen, l: &Lay, w: f32, t: f32) {
    let o = l.pt(w, t, BED_Y);
    let a = rh(o, 140) * TAU;
    let lean = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a)
        * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.18);
    let m = tr(o.x, 0.0, o.z) * lean.to_homogeneous();
    on_ground(g, o.x, o.z, |g| {
        let base = tr(0.0, BED_Y - 0.12, 0.0);
        for k in 0..4 {
            g.p.col(0x5c6064).cuboid_m(
                &(m * base * tr(-0.09 + k as f32 * 0.06, 0.08, 0.0)),
                v3(0.012, 0.18, 0.014),
                (1.0, 1.0, 1.0),
            );
        }
        g.p.col(0x5c6064).cuboid_m(
            &(m * base * tr(0.0, 0.18, 0.0)),
            v3(0.2, 0.03, 0.025),
            (1.0, 1.0, 1.0),
        );
        g.p.col(0x8a6a40).prism(
            &(m * base * tr(0.0, 0.19, 0.0)),
            0.016,
            0.016,
            0.72,
            6,
            false,
        );
        // the D handle
        for s in [-1.0f32, 1.0] {
            g.p.col(0x8a6a40).cuboid_m(
                &(m * base * tr(s * 0.05, 0.98, 0.0)),
                v3(0.02, 0.16, 0.02),
                (1.0, 1.0, 1.0),
            );
        }
        g.p.col(0x6a4a2a).cuboid_m(
            &(m * base * tr(0.0, 1.06, 0.0)),
            v3(0.12, 0.025, 0.03),
            (1.0, 1.0, 1.0),
        );
    });
}

/// A plot's shed (or pigeon loft) at its far end, its door to the plot, a water butt beside it,
/// and the odd greenhouse.
fn shed_end(g: &mut Gen, l: &Lay) {
    let (p, c) = (l.p, l.c);
    let (sw, sd) = (p.shed_w(), p.shed_d());
    let (x0, z0, x1, z1) = p.rect(7.2 - sw, 7.2, SHED_END - sd, SHED_END);
    if p.sz > 0.0 {
        // the plot lies towards -z of it: the door's own side
        shed_small(g, c, x0, z0, x1 - x0, z1 - z0, p.pigeon);
    } else {
        // turned about, its origin at the far corner (`F::turned` turns its local x too)
        shed_small(
            g,
            &sub(c, x1, z1).turned(),
            0.0,
            0.0,
            x1 - x0,
            z1 - z0,
            p.pigeon,
        );
    }
    let butt = l.pt(7.2 - sw - 0.45, SHED_END - 0.6, 0.0);
    let col = [0x2a4a36, 0x23384a, 0x1c1c1e][(rh(butt, 150) * 2.999) as usize];
    on_ground(g, butt.x, butt.z, |g| {
        g.p.col(0x8a5a48)
            .cuboid(v3(butt.x, 0.06, butt.z), v3(0.5, 0.12, 0.5));
        // a moulded plastic butt (V51: it was a plain ten-sided drum): tapering to its foot,
        // ribbed round every fifteen centimetres, the lid's rim proud of the top, a brass tap
        // low down on the plot's side
        g.p.col(col)
            .prism(&tr(butt.x, 0.12, butt.z), 0.27, 0.3, 0.95, 18, true);
        for k in 0..6 {
            let y = 0.2 + k as f32 * 0.15;
            let r = 0.272 + 0.03 * (y - 0.12) / 0.95;
            g.p.col(col).prism(
                &tr(butt.x, y, butt.z),
                r + 0.018,
                r + 0.018,
                0.045,
                18,
                false,
            );
        }
        g.p.col(col)
            .prism(&tr(butt.x, 1.05, butt.z), 0.325, 0.325, 0.05, 18, true);
        g.p.col(col)
            .prism(&tr(butt.x, 1.1, butt.z), 0.29, 0.05, 0.05, 18, false);
        let tap = l.pt(7.2 - sw - 0.45, SHED_END - 0.6 - 0.29, 0.0);
        g.p.col(0xb08a3a)
            .cuboid(v3(tap.x, 0.3, tap.z), v3(0.05, 0.05, 0.05));
    });
    if p.greenhouse {
        let (hx0, hz0, hx1, hz1) = p.rect(0.6, 2.6, SHED_END - 3.0, SHED_END);
        let (wx, wz) = c.p((hx0 + hx1) * 0.5, (hz0 + hz1) * 0.5);
        on_ground(g, wx, wz, |g| {
            g.glass(c, 0x9db8b0, hx0, hz0, hx1, hz1, 0.1, 1.7);
            g.cbox(
                c,
                0xe9e7df,
                hx0 - 0.04,
                hz0 - 0.04,
                hx1 + 0.04,
                hz1 + 0.04,
                1.7,
                1.76,
            );
            let xm = (hx0 + hx1) * 0.5;
            let zm = (hz0 + hz1) * 0.5;
            if (hx1 - hx0) < (hz1 - hz0) {
                g.cbox(
                    c,
                    0xe9e7df,
                    xm - 0.06,
                    hz0 - 0.04,
                    xm + 0.06,
                    hz1 + 0.04,
                    2.2,
                    2.26,
                );
                g.glass(c, 0x9db8b0, hx0 + 0.1, hz0, hx1 - 0.1, hz1, 1.76, 2.2);
            } else {
                g.cbox(
                    c,
                    0xe9e7df,
                    hx0 - 0.04,
                    zm - 0.06,
                    hx1 + 0.04,
                    zm + 0.06,
                    2.2,
                    2.26,
                );
                g.glass(c, 0x9db8b0, hx0, hz0 + 0.1, hx1, hz1 - 0.1, 1.76, 2.2);
            }
            g.coll(c, hx0, hz0, hx1, hz1, 2.2, false);
        });
    }
}

pub(super) fn allotments(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, 30.5, 0.12);
    for (a, b) in [
        ((-30.0, -30.0), (-2.0, -30.0)),
        ((2.0, -30.0), (30.0, -30.0)),
        ((-30.0, 30.0), (30.0, 30.0)),
    ] {
        g.boundary(c, 1, a.0, a.1, b.0, a.1, true);
    }
    for x in [-30.0f32, 30.0] {
        g.boundary(c, 1, x, -30.0, x, 30.0, true);
    }
    gate(g, c, -2.0, 2.0, -30.0);
    // cinder paths: one up the middle, one across
    g.top(c, T_CONCRETE, -1.1, -30.0, 1.1, 29.0, 0.14);
    g.top(c, T_CONCRETE, -29.0, -1.0, 29.0, 1.0, 0.14);
    let (o, ox, oz) = (c.p(0.0, 0.0), c.p(1.0, 0.0), c.p(0.0, 1.0));
    let (ex, ez) = (
        v3(ox.0 - o.0, 0.0, ox.1 - o.1),
        v3(oz.0 - o.0, 0.0, oz.1 - o.1),
    );
    for p in plan(c) {
        let l = Lay {
            c,
            p: &p,
            lift: g.lift,
            aw: ex * p.sx,
            at: ez * p.sz,
        };
        for b in &p.beds {
            let (x0, z0, x1, z1) = p.rect(b.w0, b.w1, b.t0, b.t1);
            g.top(c, T_SOIL, x0, z0, x1, z1, BED_Y);
            match b.crop {
                Crop::Beans => bean_row(g, &l, b),
                Crop::Wigwams => wigwams(g, &l, b, false),
                Crop::SweetPeas => wigwams(g, &l, b, true),
                Crop::Brassicas => brassicas(g, &l, b),
                Crop::Potatoes => potatoes(g, &l, b),
                Crop::Alliums => alliums(g, &l, b),
                Crop::Rhubarb => rhubarb(g, &l, b),
                Crop::Sunflowers => sunflowers(g, &l, b),
                Crop::Dug => {}
            }
            if b.crop != Crop::Dug && rh(l.pt(b.w0, b.t0, 0.0), 113) < 0.5 {
                weeds(g, &l, b, b.t0 + 0.06);
            }
            if b.crop.height() > 1.0 {
                // canes and a wall of leaves: walked round, and a camera comes in front of them
                g.gcoll(
                    c,
                    x0,
                    z0 + 0.6,
                    x1,
                    z1 - 0.6,
                    b.crop.height().min(2.0),
                    false,
                );
            }
        }
        for cp in &p.carpets {
            carpet(g, &l, *cp);
        }
        shed_end(g, &l);
        if let Some(w) = p.compost {
            compost(g, &l, w);
        }
        if let Some(w) = p.bath {
            bath(g, &l, w);
        }
        if let Some((w, yaw)) = p.barrow {
            barrow(g, &l, w, yaw);
        }
        if let Some((w, t)) = p.fork {
            fork(g, &l, w, t);
        }
    }
    let (x, z) = c.p(3.0, -27.5);
    g.c.parked.push((x, z, c.heading() + PI));
    SiteKit::fascia(g, c, "Pigeon Bank Allotments", 9.0, -30.6);
}

/// The far map's stand-in: each plot's shed and its tall rows as boxes (`far`).
pub(crate) fn far_boxes(c: &F) -> Vec<((f32, f32, f32, f32), f32, u32)> {
    let mut out = vec![];
    for p in plan(c) {
        out.push((
            p.rect(
                7.2 - p.shed_w() - 0.6,
                7.8,
                SHED_END - p.shed_d() - 0.6,
                SHED_END + 0.6,
            ),
            2.3,
            if p.pigeon { 0xd8d6ce } else { 0x6a5440 },
        ));
        for b in p.beds.iter().filter(|b| b.crop.height() > 1.0) {
            let tm = (b.t0 + b.t1) * 0.5;
            out.push((
                p.rect(b.w0 - 0.4, b.w1 + 0.4, tm - 0.9, tm + 0.9),
                b.crop.height() * 0.8,
                0x34502a,
            ));
        }
    }
    out
}

fn shed_small(g: &mut Gen, f: &F, x: f32, z: f32, w: f32, d: f32, pigeon: bool) {
    let s = sub(f, x, z);
    let base = g.level(&s, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        let y0 = if pigeon { 0.6 } else { 0.0 };
        if pigeon {
            for (px, pz) in [
                (0.1, 0.1),
                (w - 0.1, 0.1),
                (0.1, d - 0.1),
                (w - 0.1, d - 0.1),
            ] {
                g.cbox(
                    &s,
                    0x4a3b2c,
                    px - 0.06,
                    pz - 0.06,
                    px + 0.06,
                    pz + 0.06,
                    0.0,
                    0.6,
                );
            }
            g.cbox(&s, 0xe9e7df, 0.0, 0.0, w, d, y0, y0 + 2.0);
            let n = (w / 0.5) as usize;
            for k in 0..n {
                if k % 2 == 0 {
                    g.cbox(
                        &s,
                        [0x2a6a44, 0xb8322a, 0x2f5fa8][(s.ox.abs() as usize) % 3],
                        k as f32 * 0.5,
                        -0.02,
                        k as f32 * 0.5 + 0.5,
                        0.0,
                        y0 + 0.2,
                        y0 + 1.1,
                    );
                }
            }
            g.cbox(&s, 0x15161a, 0.3, -0.03, w - 0.3, 0.0, y0 + 1.25, y0 + 1.85);
        } else {
            g.boxw(&s, T_FENCE, 0.0, 0.0, w, d, 0.0, 2.0);
            g.cbox(&s, 0x3a2f24, w * 0.3, -0.03, w * 0.3 + 0.7, 0.0, 0.0, 1.8);
            // a hasp and staple on the door's edge, and a brass padlock through it
            let lx = w * 0.3 + 0.62;
            g.cbox(
                &s,
                0x4a4c4e,
                lx - 0.12,
                -0.045,
                lx + 0.05,
                -0.03,
                1.02,
                1.07,
            );
            g.cbox(
                &s,
                0xb08a2c,
                lx - 0.03,
                -0.075,
                lx + 0.03,
                -0.045,
                0.93,
                1.0,
            );
            g.cbox(
                &s,
                0x9a9ca0,
                lx - 0.02,
                -0.068,
                lx + 0.02,
                -0.052,
                1.0,
                1.04,
            );
        }
        g.lean_roof(
            &s,
            T_FELT,
            -0.15,
            -0.15,
            w + 0.15,
            d + 0.15,
            y0 + 2.35,
            y0 + 2.0,
        );
        g.cbox(
            &s,
            0x33302c,
            -0.15,
            -0.15,
            w + 0.15,
            d + 0.15,
            y0 + 1.95,
            y0 + 2.02,
        );
        g.coll(&s, 0.0, 0.0, w, d, y0 + 2.2, false);
    });
}
