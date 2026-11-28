//! The houses of the building site, each at its plot's stage (`Stage`): a late-90s volume
//! builder's semis and detached boxes in bright new brick under brown concrete tiles, with
//! white plastic windows. Everything is written in the plot's frame (`Plot::frame`) about the
//! house's floor line: x along the front wall, z back from it, y = 0 at the highest ground
//! under the house.
//!
//! A house that is going up is hollow and is walked into through its doorways: a slab, an inner
//! leaf of pale blocks with the brick skin following a lift behind, openings under concrete
//! lintels, and from the shell on a scaffold of tube and boards round it whose lifts are
//! climbed by its ladders (`super::level_under`). Once tiled it is boarded up, and from glazed
//! on it is solid.
use super::*;
use crate::tex::newbuild as sitetex;

/// How thick a scaffold board is: its top stands this far over its lift.
pub(super) const BOARD: f32 = 0.04;
/// How far the walls go down under the floor line (the ground falls away under a house).
const DOWN: f32 = 0.9;
/// The wall's leaves, in from its outer face: the back of the brick skin and the cavity, and
/// the inside face of the block.
const LEAF: f32 = 0.2;
const THICK: f32 = 0.3;
/// The first floor's deck.
const FLOOR1: f32 = 2.6;
const WHITE: u32 = 0xf2f2ee;
const GLASS: u32 = 0x1c2228;
const TUBE: u32 = 0x9aa0a4;
const TIMBER: u32 = 0xc9ab72;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::town) enum Garage {
    None,
    /// Beside the house on its right, this wide.
    Beside(f32),
    /// Built into its front.
    Built,
}

/// The body of a house type: from `x0` to `x1` along its front and `d` deep, `eaves` high, as
/// one house or a pair, with its garage and whether its front has a gable.
pub(in crate::town) struct Shape {
    pub(super) x0: f32,
    pub(super) x1: f32,
    pub(super) d: f32,
    pub(super) eaves: f32,
    pub(super) halves: usize,
    pub(super) garage: Garage,
    pub(super) gable: bool,
}

impl Shape {
    pub(super) fn of(kind: Type) -> Shape {
        match kind {
            Type::Lapwing => Shape { x0: -5.2, x1: 5.2, d: 7.6, eaves: 4.9, halves: 2, garage: Garage::None, gable: false },
            Type::Skylark => Shape { x0: -6.0, x1: 6.0, d: 8.0, eaves: 5.0, halves: 2, garage: Garage::None, gable: false },
            Type::Kestrel => Shape { x0: -5.2, x1: 2.2, d: 8.0, eaves: 5.0, halves: 1, garage: Garage::Beside(2.9), gable: false },
            Type::Curlew => Shape { x0: -4.8, x1: 4.8, d: 8.6, eaves: 5.1, halves: 1, garage: Garage::Built, gable: true },
        }
    }

    /// Its right-hand end with a garage beside it.
    pub(super) fn gx1(&self) -> f32 {
        self.x1 + if let Garage::Beside(w) = self.garage { w } else { 0.0 }
    }

    /// How far its ridge stands over its eaves: a pitch of 35 degrees.
    fn rise(&self) -> f32 {
        self.d * 0.5 * 0.7
    }

    /// Where along its front the ladder from the ground leans on its scaffold.
    pub(super) fn ladder_x(&self) -> f32 {
        self.x0 + 1.2
    }

    /// Where along its front the scaffold's loading bay stands out.
    pub(super) fn bay_x(&self) -> f32 {
        self.x1 - 1.6
    }

    /// The trap in the upper lift along the front, which the ladder between the lifts comes up
    /// through: from the ladder's foot to its head.
    pub(super) fn trap(&self) -> (f32, f32) {
        let c = (self.x0 + self.x1) * 0.5;
        (c - 0.6, c + 0.6)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Door,
    Window,
    Patio,
    GarageDoor,
}

/// An opening in the front wall or the back: its middle along the wall, its width, its sill and
/// its head.
#[derive(Clone, Copy)]
struct Op {
    back: bool,
    cx: f32,
    w: f32,
    y0: f32,
    y1: f32,
    what: What,
}

const HEAD: f32 = 2.25;
const SILL1: f32 = 3.4;
const HEAD1: f32 = 4.5;

fn openings(sh: &Shape) -> Vec<Op> {
    let op = |back: bool, cx: f32, w: f32, y0: f32, y1: f32, what: What| Op { back, cx, w, y0, y1, what };
    let win = |back: bool, cx: f32, w: f32, up: bool| if up { op(back, cx, w, SILL1, HEAD1, What::Window) } else { op(back, cx, w, 1.1, HEAD, What::Window) };
    let mut v = vec![];
    if sh.halves == 2 {
        let hw = (sh.x1 - sh.x0) * 0.5;
        for (xo, dir) in [(sh.x0, 1.0f32), (sh.x1, -1.0)] {
            v.push(op(false, xo + dir * 1.15, 0.95, SLAB, HEAD, What::Door));
            v.push(win(false, xo + dir * (hw - 1.9), 1.7, false));
            v.push(win(false, xo + dir * 1.3, 1.1, true));
            v.push(win(false, xo + dir * (hw - 1.9), 1.5, true));
            v.push(op(true, xo + dir * (hw - 1.8), 1.8, SLAB, HEAD, What::Patio));
            v.push(win(true, xo + dir * 1.4, 1.1, false));
            v.push(win(true, xo + dir * 1.4, 1.2, true));
            v.push(win(true, xo + dir * (hw - 1.8), 1.2, true));
        }
    } else if sh.garage == Garage::Built {
        v.push(op(false, sh.x0 + 1.6, 2.4, SLAB, HEAD, What::GarageDoor));
        v.push(op(false, sh.x0 + 4.1, 0.95, SLAB, HEAD, What::Door));
        v.push(win(false, sh.x1 - 2.2, 2.0, false));
        v.push(win(false, sh.x0 + 1.6, 1.4, true));
        v.push(win(false, sh.x0 + 4.1, 0.9, true));
        v.push(win(false, sh.x1 - 2.2, 1.6, true));
        v.push(op(true, sh.x0 + 2.4, 1.8, SLAB, HEAD, What::Patio));
        v.push(win(true, sh.x1 - 2.4, 1.4, false));
        for x in [sh.x0 + 2.2, (sh.x0 + sh.x1) * 0.5, sh.x1 - 2.2] {
            v.push(win(true, x, 1.2, true));
        }
    } else {
        let c = (sh.x0 + sh.x1) * 0.5;
        v.push(op(false, c, 0.95, SLAB, HEAD, What::Door));
        for x in [sh.x0 + 1.6, sh.x1 - 1.6] {
            v.push(win(false, x, 1.6, false));
            v.push(win(false, x, 1.3, true));
        }
        v.push(win(false, c, 0.9, true));
        v.push(op(true, sh.x0 + 2.0, 1.8, SLAB, HEAD, What::Patio));
        v.push(win(true, sh.x1 - 1.7, 1.2, false));
        for x in [sh.x0 + 1.8, sh.x1 - 1.8] {
            v.push(win(true, x, 1.2, true));
        }
    }
    v
}

/// A wall's line on the plan, seen from outside with `a` on the left, and the holes in it:
/// (from, to) along it from `a`, (sill, head).
struct Run {
    a: (f32, f32),
    b: (f32, f32),
    holes: Vec<(f32, f32, f32, f32)>,
}

impl Run {
    fn len(&self) -> f32 {
        (self.b.0 - self.a.0).hypot(self.b.1 - self.a.1)
    }
    /// The point `s` along it, `inset` in from its outer face.
    fn at(&self, s: f32, inset: f32) -> (f32, f32) {
        let l = self.len();
        let (dx, dz) = ((self.b.0 - self.a.0) / l, (self.b.1 - self.a.1) / l);
        (self.a.0 + dx * s + dz * inset, self.a.1 + dz * s - dx * inset)
    }
}

/// The four walls of the body, the front first, with the openings of the front and the back.
fn runs(sh: &Shape) -> [Run; 4] {
    let ops = openings(sh);
    let front = ops.iter().filter(|o| !o.back).map(|o| (sh.x1 - o.cx - o.w * 0.5, sh.x1 - o.cx + o.w * 0.5, o.y0, o.y1)).collect();
    let back = ops.iter().filter(|o| o.back).map(|o| (o.cx - o.w * 0.5 - sh.x0, o.cx + o.w * 0.5 - sh.x0, o.y0, o.y1)).collect();
    let mut r = [
        Run { a: (sh.x1, 0.0), b: (sh.x0, 0.0), holes: front },
        Run { a: (sh.x0, sh.d), b: (sh.x1, sh.d), holes: back },
        Run { a: (sh.x0, 0.0), b: (sh.x0, sh.d), holes: vec![] },
        Run { a: (sh.x1, sh.d), b: (sh.x1, 0.0), holes: vec![] },
    ];
    for w in &mut r {
        w.holes.sort_by(|p, q| p.0.total_cmp(&q.0));
    }
    r
}

/// One leaf of a wall: `t` from `y0` to `y1`, `inset` in from the wall's outer face, with the
/// wall's holes cut out of it; `inward`: its face looks into the house.
#[allow(clippy::too_many_arguments)]
fn leaf(g: &mut Gen, f: &F, r: &Run, t: usize, inset: f32, y0: f32, y1: f32, inward: bool, holes: bool) {
    if y1 <= y0 + 1e-3 {
        return;
    }
    let (tu, tv) = tile_m(t);
    let (lo, hi) = (inset, r.len() - inset);
    let mut put = |s0: f32, s1: f32, ya: f32, yb: f32| {
        if s1 <= s0 + 1e-3 || yb <= ya + 1e-3 {
            return;
        }
        let (p, q) = (r.at(s0, inset), r.at(s1, inset));
        let v = [f.v(p.0, ya, p.1), f.v(q.0, ya, q.1), f.v(q.0, yb, q.1), f.v(p.0, yb, p.1)];
        let uv = [(s0 / tu, -ya / tv), (s1 / tu, -ya / tv), (s1 / tu, -yb / tv), (s0 / tu, -yb / tv)];
        if inward {
            g.p.tex(t).quad([v[1], v[0], v[3], v[2]], [uv[1], uv[0], uv[3], uv[2]]);
        } else {
            g.p.tex(t).quad(v, uv);
        }
    };
    let mut cur = lo;
    if holes {
        for &(h0, h1, hy0, hy1) in &r.holes {
            let (h0, h1) = (h0.max(lo), h1.min(hi));
            if h1 <= h0 || hy0 >= y1 || hy1 <= y0 {
                continue;
            }
            put(cur, h0, y0, y1);
            put(h0, h1, y0, hy0.min(y1));
            put(h0, h1, hy1.max(y0), y1);
            cur = h1;
        }
    }
    put(cur, hi, y0, y1);
}

/// A flat piece of a wall's top, a sill or the side of an opening: block, seen from both sides.
fn closer(g: &mut Gen, f: &F, p: [(f32, f32, f32); 4]) {
    let (tu, tv) = tile_m(T_AIRCRETE);
    let v = p.map(|q| f.v(q.0, q.1, q.2));
    let uv = p.map(|q| ((q.0 + q.2) / tu, -q.1 / tv));
    g.p.tex(T_AIRCRETE).quad2(v, uv);
}

/// A wall going up: the brick skin to `hb`, the block leaf behind it to `hi`, the openings cut
/// through both where the wall has reached them, each under a concrete lintel once it is over
/// their heads; their sides and sills, and the wall's top.
fn wall_up(g: &mut Gen, f: &F, r: &Run, hb: f32, hi: f32) {
    leaf(g, f, r, T_BRICK_NEW, 0.0, -DOWN, hb, false, true);
    leaf(g, f, r, T_AIRCRETE, LEAF, hb.min(hi), hi, false, true);
    leaf(g, f, r, T_AIRCRETE, THICK, SLAB, hi, true, true);
    let len = r.len();
    // the tops of the two leaves, left open over an opening the wall has not closed
    let cap = |g: &mut Gen, y: f32, i0: f32, i1: f32| {
        let mut cur = 0.0;
        let piece = |g: &mut Gen, s0: f32, s1: f32| {
            if s1 > s0 + 1e-3 {
                let (a, b, c, d) = (r.at(s0, i0), r.at(s1, i0), r.at(s1, i1), r.at(s0, i1));
                closer(g, f, [(a.0, y, a.1), (b.0, y, b.1), (c.0, y, c.1), (d.0, y, d.1)]);
            }
        };
        for &(h0, h1, hy0, hy1) in &r.holes {
            if hy0 < y && y < hy1 + 0.05 {
                piece(g, cur, h0);
                cur = h1;
            }
        }
        piece(g, cur, len);
    };
    if hb < hi {
        cap(g, hb, 0.0, LEAF);
        cap(g, hi, LEAF, THICK);
    } else {
        cap(g, hi, 0.0, THICK);
    }
    for &(h0, h1, hy0, hy1) in &r.holes {
        let top = hy1.min(hi);
        if top <= hy0 {
            continue;
        }
        for s in [h0, h1] {
            let (p, q) = (r.at(s, 0.0), r.at(s, THICK));
            closer(g, f, [(p.0, hy0, p.1), (q.0, hy0, q.1), (q.0, top, q.1), (p.0, top, p.1)]);
        }
        if hy0 > SLAB + 0.2 {
            let (a, b, c, d) = (r.at(h0, 0.0), r.at(h1, 0.0), r.at(h1, THICK), r.at(h0, THICK));
            closer(g, f, [(a.0, hy0, a.1), (b.0, hy0, b.1), (c.0, hy0, c.1), (d.0, hy0, d.1)]);
        }
        if hi >= hy1 + 0.15 {
            let (a, b) = (r.at(h0 - 0.15, -0.012), r.at(h1 + 0.15, THICK + 0.012));
            g.cbox(f, 0xa9a69c, a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1), hy1, hy1 + 0.15);
        }
    }
}

/// What a wall going up makes solid: its lengths between the doorways, `h` high.
fn wall_solid(g: &mut Gen, f: &F, r: &Run, h: f32) {
    let mut cur = 0.0;
    let piece = |g: &mut Gen, s0: f32, s1: f32| {
        if s1 > s0 + 0.05 {
            let (a, b) = (r.at(s0, 0.0), r.at(s1, THICK));
            g.coll(f, a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1), h, h > 1.6);
        }
    };
    for &(h0, h1, hy0, _) in &r.holes {
        if hy0 <= SLAB + 0.05 && h > hy0 {
            piece(g, cur, h0);
            cur = h1;
        }
    }
    piece(g, cur, r.len());
}

/// A bar from one point of the frame to another, `w` across and `h` deep: a scaffold tube, a
/// rafter, a board on edge.
pub(super) fn bar(g: &mut Gen, f: &F, hex: u32, a: (f32, f32, f32), b: (f32, f32, f32), w: f32, h: f32) {
    let (p, q) = (f.v(a.0, a.1, a.2), f.v(b.0, b.1, b.2));
    let d = q - p;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    // (its length along x: turned about the upright to its heading, then tipped to its slope)
    let yaw = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), (-d.z).atan2(d.x));
    let tip = UnitQuaternion::from_axis_angle(&Vector3::z_axis(), (d.y / len).clamp(-1.0, 1.0).asin());
    let mid = (p + q) * 0.5;
    g.p.col(hex).cuboid_m(&(tr(mid.x, mid.y, mid.z) * (yaw * tip).to_homogeneous()), v3(len, h, w), (1.0, 1.0, 1.0));
}

fn tube(g: &mut Gen, f: &F, a: (f32, f32, f32), b: (f32, f32, f32)) {
    bar(g, f, TUBE, a, b, 0.055, 0.055);
}

/// A draped or level sheet of a tiling texture seen from both sides, its corners in the frame.
pub(super) fn sheet(g: &mut Gen, f: &F, t: usize, p: [(f32, f32, f32); 4], uv: [(f32, f32); 4]) {
    let (tu, tv) = tile_m(t);
    g.p.tex(t).quad2(p.map(|q| f.v(q.0, q.1, q.2)), uv.map(|q| (q.0 / tu, q.1 / tv)));
}

/// A picture from the hoarding's atlas on a board facing local -z at (`x`, `z`), `w` by `h`,
/// its foot `y` up; printed on its back as well with `both`.
#[allow(clippy::too_many_arguments)]
pub(super) fn picture(g: &mut Gen, f: &F, uv: (f32, f32, f32, f32), x: f32, z: f32, y: f32, w: f32, h: f32, both: bool) {
    let (u0, v0, u1, v1) = uv;
    let (xa, xb) = (x + w * 0.5, x - w * 0.5);
    g.p.tex(T_HOARDING).quad([f.v(xa, y, z), f.v(xb, y, z), f.v(xb, y + h, z), f.v(xa, y + h, z)], [(u0, v1), (u1, v1), (u1, v0), (u0, v0)]);
    if both {
        let z = z + 0.03;
        g.p.tex(T_HOARDING).quad([f.v(xb, y, z), f.v(xa, y, z), f.v(xa, y + h, z), f.v(xb, y + h, z)], [(u0, v1), (u1, v1), (u1, v0), (u0, v0)]);
    }
}

/// A house's stand-in on the far map (`super::far`): a box half a metre inside its walls once it
/// is a shell, the roof half a metre under the real one once it is felted (in the felt's grey
/// or the tiles' brown), and for a house lived in a lit window inside its front.
pub(super) fn far(out: &mut FarCell, p: &Plot) {
    if p.stage < Stage::Shell {
        return;
    }
    let (f, sh) = (p.frame(), p.shape());
    let (w, d, h) = (sh.x1 - sh.x0, sh.d, sh.eaves - 0.5);
    super::super::far::col(&mut out.hard, 0xa85a3c).cuboid_m(&f.mat((sh.x0 + sh.x1) * 0.5, p.base + h * 0.5 - 0.5, d * 0.5), v3(w - 1.0, h + 1.0, d - 1.0), (1.0, 1.0, 1.0));
    if p.stage >= Stage::Felt {
        let (ox, oz) = f.p(sh.x0, 0.0);
        let lf = F { ox, oz, ..f };
        let hex = if p.stage == Stage::Felt { 0x4a4b4d } else { 0x6b4a38 };
        super::super::far::far_roof(super::super::far::col(&mut out.hard, hex), &lf, w, d, p.base + sh.eaves - 0.5, sh.rise(), false);
    }
    if p.stage == Stage::Done {
        for o in openings(&sh).iter().filter(|o| lit(p, o)) {
            let (x, z) = f.p(o.cx, if o.back { sh.d - 0.45 } else { 0.45 });
            crate::town::far::speck(&mut out.lit, 0xffc888, v3(x, p.base + (o.y0 + o.y1) * 0.5, z), 0.8);
        }
    }
}

/// Is the light on behind this window of a house that is lived in? One in three or so.
fn lit(p: &Plot, o: &Op) -> bool {
    p.stage == Stage::Done && o.what == What::Window && hash((o.cx * 4.0) as i32 + i32::from(o.back) * 97, (o.y0 * 4.0) as i32, p.key) % 3 == 0
}

/// The house on a plot, at its stage.
pub(super) fn build(g: &mut Gen, p: &Plot) {
    let (f, sh) = (p.frame(), p.shape());
    if p.stage == Stage::Pegs {
        pegs(g, &f, &sh, p);
        return;
    }
    g.lifted(p.base, |g| match p.stage {
        Stage::Footings => footings(g, &f, &sh, p),
        Stage::Slab => {
            slab(g, &f, &sh);
            materials(g, &f, &sh, p, false);
        }
        Stage::Blockwork | Stage::Shell | Stage::Trusses | Stage::Felt | Stage::Tiled => going_up(g, &f, &sh, p),
        _ => finished(g, &f, &sh, p),
    });
}

/// Pegged out: a profile board on two pegs at each end of each wall line, a string line between
/// them, and a peg with a painted top at each corner of the plot.
fn pegs(g: &mut Gen, f: &F, sh: &Shape, p: &Plot) {
    let fr = p.kind.frontage() * 0.5;
    let y = |g: &Gen, x: f32, z: f32| g.gy(f, x, z) - g.lift;
    for (x, z) in [(-fr, -SETBACK), (fr, -SETBACK), (fr, sh.d + BACK), (-fr, sh.d + BACK)] {
        let gy = y(g, x, z);
        g.cbox(f, TIMBER, x - 0.025, z - 0.025, x + 0.025, z + 0.025, gy, gy + 0.55);
        g.cbox(f, 0xd8322e, x - 0.03, z - 0.03, x + 0.03, z + 0.03, gy + 0.55, gy + 0.62);
    }
    // the profiles stand a metre outside the corners, the lines run over the wall lines
    const O: f32 = 1.0;
    for (along_x, c, lo, hi) in [(true, 0.0, sh.x0, sh.x1), (true, sh.d, sh.x0, sh.x1), (false, sh.x0, 0.0, sh.d), (false, sh.x1, 0.0, sh.d)] {
        let at = |s: f32, o: f32| if along_x { (s, c + o) } else { (c + o, s) };
        let mut ends = [(0.0, 0.0, 0.0); 2];
        for (k, s) in [lo - O, hi + O].into_iter().enumerate() {
            let (px, pz) = at(s, 0.0);
            let gy = y(g, px, pz);
            for o in [-0.3f32, 0.3] {
                let (qx, qz) = at(s, o);
                g.cbox(f, TIMBER, qx - 0.025, qz - 0.025, qx + 0.025, qz + 0.025, gy, gy + 0.6);
            }
            let (a, b) = (at(s, -0.38), at(s, 0.38));
            bar(g, f, TIMBER, (a.0, gy + 0.52, a.1), (b.0, gy + 0.52, b.1), 0.02, 0.1);
            ends[k] = (px, gy + 0.56, pz);
        }
        bar(g, f, 0xff6a1a, ends[0], ends[1], 0.018, 0.018);
    }
}

/// The strips of the body's walls on the plan (the party wall of a pair with them): each
/// (x0, z0, x1, z1), `w` wide.
fn wall_strips(sh: &Shape, w: f32) -> Vec<(f32, f32, f32, f32)> {
    let mut v = vec![(sh.x0, 0.0, sh.x1, w), (sh.x0, sh.d - w, sh.x1, sh.d), (sh.x0, w, sh.x0 + w, sh.d - w), (sh.x1 - w, w, sh.x1, sh.d - w)];
    if sh.halves == 2 {
        let c = (sh.x0 + sh.x1) * 0.5;
        v.push((c - w * 0.5, w, c + w * 0.5, sh.d - w));
    }
    v
}

/// Footings: concrete poured in the trenches along the walls' lines, the dense blockwork on it
/// up to the damp course round as much of the house as is done, and the spoil beside it.
fn footings(g: &mut Gen, f: &F, sh: &Shape, p: &Plot) {
    for (x0, z0, x1, z1) in wall_strips(sh, 0.6) {
        g.top(f, T_CONCRETE, x0 - 0.15, z0 - 0.15, x1 + 0.15, z1 + 0.15, 0.03);
    }
    // (the blocklayers start at the back and come round)
    let done = 2 + (p.key >> 4) as usize % 3;
    for (k, (x0, z0, x1, z1)) in wall_strips(sh, THICK).into_iter().enumerate() {
        if [1usize, 2, 0, 3, 4][k.min(4)] < done {
            g.tblock(f, T_BLOCK, x0, z0, x1, z1, -DOWN, SLAB);
            g.coll(f, x0, z0, x1, z1, SLAB, false);
        }
    }
    for (k, (x, z)) in [(sh.x0 - 2.2, sh.d * 0.3), (sh.x0 - 2.0, sh.d * 0.8), (sh.x1 + 2.1, sh.d * 0.55)].into_iter().enumerate() {
        let (wx, wz) = f.p(x, z);
        on_ground(g, wx, wz, |g| g.heap(T_SUBSOIL, wx, wz, 1.5, 1.2, 0.75, p.key.wrapping_add(k as u32)));
    }
    materials(g, f, sh, p, true);
}

/// The oversite slab on its blockwork, the drains and the service pipes standing up through it.
fn slab(g: &mut Gen, f: &F, sh: &Shape) {
    g.boxw(f, T_BLOCK, sh.x0, 0.0, sh.x1, sh.d, -DOWN, SLAB - 0.02);
    g.slab(f, T_CONCRETE, sh.x0, 0.0, sh.x1, sh.d, SLAB);
    g.cbox(f, 0x2a4a9a, sh.x0 - 0.03, -0.03, sh.x1 + 0.03, sh.d + 0.03, SLAB - 0.04, SLAB - 0.01);
    g.coll(f, sh.x0, 0.0, sh.x1, sh.d, SLAB, false);
    let hw = (sh.x1 - sh.x0) / sh.halves as f32;
    for k in 0..sh.halves {
        let x = sh.x0 + hw * (k as f32 + 0.5);
        let (px, pz) = f.p(x + 0.9, sh.d - 1.1);
        g.p.col(0xb4622e).prism(&tr(px, SLAB, pz), 0.055, 0.055, 0.55, 8, true);
        let (qx, qz) = f.p(x - 1.2, 1.0);
        g.p.col(0x2e2e30).prism(&tr(qx, SLAB, qz), 0.03, 0.03, 0.4, 6, true);
    }
}

/// The pallets by a plot being built: blocks and bricks, shrink-wrapped, two high at most, and
/// with `sand` a heap of it on a board.
fn materials(g: &mut Gen, f: &F, sh: &Shape, p: &Plot, sand: bool) {
    let n = 2 + (p.key >> 6) % 2;
    for k in 0..n {
        let (x, z) = (sh.x0 + 0.8 + k as f32 * 1.5, -3.4 - (k % 2) as f32 * 0.3);
        let (wx, wz) = f.p(x, z);
        let two = (p.key >> (9 + k)) % 2 == 0;
        on_ground(g, wx, wz, |g| {
            let top = if two { 1.9 } else { 1.0 };
            g.cbox(f, 0x8a7350, x - 0.55, z - 0.5, x + 0.55, z + 0.5, 0.0, 0.14);
            g.tblock(f, if k % 2 == 0 { T_AIRCRETE } else { T_BRICK_NEW }, x - 0.5, z - 0.45, x + 0.5, z + 0.45, 0.14, top);
            g.coll(f, x - 0.55, z - 0.5, x + 0.55, z + 0.5, top, false);
        });
    }
    if sand {
        let (wx, wz) = f.p(sh.x1 - 1.0, -3.6);
        on_ground(g, wx, wz, |g| g.heap(T_SAND, wx, wz, 1.1, 0.9, 0.6, p.key ^ 0x51));
    }
}

/// A house going up, from the first lift of blockwork to tiled.
fn going_up(g: &mut Gen, f: &F, sh: &Shape, p: &Plot) {
    let rs = runs(sh);
    let st = p.stage;
    // how high the two leaves stand
    let (hb, hi) = match st {
        Stage::Blockwork => {
            let hi = 1.29 + 0.215 * ((p.key >> 3) % 5) as f32;
            ((hi - 0.9).max(0.45), hi)
        }
        Stage::Shell => (sh.eaves - [0.0, 0.75, 1.5][((p.key >> 3) % 3) as usize], sh.eaves),
        _ => (sh.eaves, sh.eaves),
    };
    slab(g, f, sh);
    for r in &rs {
        wall_up(g, f, r, hb, hi);
        if st < Stage::Tiled {
            wall_solid(g, f, r, hi);
        }
    }
    let c = (sh.x0 + sh.x1) * 0.5;
    if sh.halves == 2 {
        // the party wall
        let (tu, tv) = tile_m(T_AIRCRETE);
        for x in [c - 0.1, c + 0.1] {
            g.p.tex(T_AIRCRETE).quad2([f.v(x, SLAB, THICK), f.v(x, SLAB, sh.d - THICK), f.v(x, hi, sh.d - THICK), f.v(x, hi, THICK)], [(0.0, -SLAB / tv), (sh.d / tu, -SLAB / tv), (sh.d / tu, -hi / tv), (0.0, -hi / tv)]);
        }
        if st < Stage::Tiled {
            g.coll(f, c - 0.1, THICK, c + 0.1, sh.d - THICK, hi, hi > 1.6);
        }
    }
    if st >= Stage::Shell {
        // the first floor's deck on its joists
        sheet(g, f, T_OSB, [(sh.x0 + THICK, FLOOR1, sh.d - THICK), (sh.x1 - THICK, FLOOR1, sh.d - THICK), (sh.x1 - THICK, FLOOR1, THICK), (sh.x0 + THICK, FLOOR1, THICK)], [(sh.x0, sh.d), (sh.x1, sh.d), (sh.x1, 0.0), (sh.x0, 0.0)]);
        scaffold(g, f, sh, p);
    }
    if st >= Stage::Trusses {
        if st == Stage::Trusses {
            trusses(g, f, sh);
        } else {
            gables(g, f, sh, true);
            let felt = st == Stage::Felt;
            roof(g, f, sh, if felt { T_FELT } else { T_INTERLOCK }, true, !felt);
            if felt {
                battens(g, f, sh);
            }
        }
    }
    if st == Stage::Tiled {
        // boarded up downstairs until the windows come
        for r in &rs {
            for &(h0, h1, hy0, hy1) in r.holes.iter().filter(|h| h.3 < FLOOR1) {
                let (a, b) = (r.at(h0 - 0.08, 0.06), r.at(h1 + 0.08, 0.06));
                sheet(g, f, T_OSB, [(a.0, hy0 - 0.08, a.1), (b.0, hy0 - 0.08, b.1), (b.0, hy1 + 0.08, b.1), (a.0, hy1 + 0.08, a.1)], [(h0, -hy0), (h1, -hy0), (h1, -hy1), (h0, -hy1)]);
            }
        }
        g.coll(f, sh.x0, 0.0, sh.x1, sh.d, sh.eaves + sh.rise(), true);
    }
    materials(g, f, sh, p, st == Stage::Blockwork);
}

/// The gable ends' triangles over the eaves, in brick (seen from inside too while the house is
/// open).
fn gables(g: &mut Gen, f: &F, sh: &Shape, both: bool) {
    let (tu, tv) = tile_m(T_BRICK_NEW);
    let (e, top, zc) = (sh.eaves, sh.eaves + sh.rise(), sh.d * 0.5);
    for (x, a, b) in [(sh.x0, 0.0, sh.d), (sh.x1, sh.d, 0.0)] {
        let v = [f.v(x, e, a), f.v(x, e, b), f.v(x, top, zc), f.v(x, top, zc)];
        let uv = [(a / tu, -e / tv), (b / tu, -e / tv), (zc / tu, -top / tv), (zc / tu, -top / tv)];
        if both {
            g.p.tex(T_BRICK_NEW).quad2(v, uv);
        } else {
            g.p.tex(T_BRICK_NEW).quad(v, uv);
        }
    }
}

/// The roof's two slopes in `t` (seen from under them too with `both`), and with `ridge` its
/// ridge tiles.
fn roof(g: &mut Gen, f: &F, sh: &Shape, t: usize, both: bool, ridge: bool) {
    const OVER: f32 = 0.35;
    let (zc, half, rise) = (sh.d * 0.5, sh.d * 0.5, sh.rise());
    let sl = rise / half;
    let (ye, yr) = (sh.eaves - OVER * sl + 0.03, sh.eaves + rise + 0.03);
    let (xa, xb) = (sh.x0 - 0.25, sh.x1 + 0.25);
    let (tu, tv) = tile_m(t);
    let (u0, u1, vl) = (xa / tu, xb / tu, (half + OVER).hypot(rise + OVER * sl) / tv);
    let geo = g.p.tex(t);
    let slopes = [
        ([f.v(xa, yr, zc), f.v(xb, yr, zc), f.v(xb, ye, -OVER), f.v(xa, ye, -OVER)], [(u0, 0.0), (u1, 0.0), (u1, vl), (u0, vl)]),
        ([f.v(xa, ye, sh.d + OVER), f.v(xb, ye, sh.d + OVER), f.v(xb, yr, zc), f.v(xa, yr, zc)], [(u0, vl), (u1, vl), (u1, 0.0), (u0, 0.0)]),
    ];
    for (v, uv) in slopes {
        if both {
            geo.quad2(v, uv);
        } else {
            geo.quad(v, uv);
        }
    }
    if ridge {
        g.cbox(f, 0x5a3d30, xa, zc - 0.13, xb, zc + 0.13, yr - 0.03, yr + 0.09);
    }
}

/// How a bar along the frame's z is tipped to lie up a roof slope of `rise` over `run`.
fn pitch(rise: f32, run: f32) -> Matrix4<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -rise.atan2(run)).to_homogeneous()
}

/// Trussed rafters, 1.2 m apart here (0.6 on a real roof): each a tie, two rafters and two webs.
fn trusses(g: &mut Gen, f: &F, sh: &Shape) {
    let (half, rise) = (sh.d * 0.5, sh.rise());
    let len = half.hypot(rise) + 0.35;
    let n = ((sh.x1 - sh.x0 - 0.3) / 1.2).floor() as usize;
    let step = (sh.x1 - sh.x0 - 0.3) / n as f32;
    for k in 0..=n {
        let x = sh.x0 + 0.15 + step * k as f32;
        bar(g, f, TIMBER, (x, sh.eaves + 0.06, 0.0), (x, sh.eaves + 0.06, sh.d), 0.045, 0.1);
        for (z, s) in [(half * 0.5, 1.0f32), (sh.d - half * 0.5, -1.0)] {
            let m = f.mat(x, sh.eaves + rise * 0.5 + 0.08, z) * pitch(s * rise, half);
            g.p.col(TIMBER).cuboid_m(&m, v3(0.045, 0.1, len), (1.0, 1.0, 1.0));
            bar(g, f, TIMBER, (x, sh.eaves + 0.08, half), (x, sh.eaves + rise * 0.5, z), 0.04, 0.07);
        }
    }
    // the binders along them, and the temporary brace
    for z in [half * 0.6, sh.d - half * 0.6] {
        bar(g, f, TIMBER, (sh.x0 + 0.15, sh.eaves + 0.14, z), (sh.x1 - 0.15, sh.eaves + 0.14, z), 0.07, 0.03);
    }
    bar(g, f, TIMBER, (sh.x0 + 0.2, sh.eaves + 0.2, half * 0.5), (sh.x0 + 3.2, sh.eaves + rise * 0.55, half * 0.75), 0.07, 0.03);
}

/// The tiling battens over the felt.
fn battens(g: &mut Gen, f: &F, sh: &Shape) {
    let (half, rise) = (sh.d * 0.5, sh.rise());
    let n = (half.hypot(rise) / 0.345) as usize;
    for k in 1..n {
        let t = k as f32 / n as f32;
        for (z, s) in [(half * t, 1.0f32), (sh.d - half * t, -1.0)] {
            let m = f.mat((sh.x0 + sh.x1) * 0.5, sh.eaves + rise * t + 0.06, z) * pitch(s * rise, half);
            g.p.col(0xb89a66).cuboid_m(&m, v3(sh.x1 - sh.x0 + 0.5, 0.025, 0.05), (1.0, 1.0, 1.0));
        }
    }
}

/// The points round the body `off` out from its walls, a standard at each: the corners, and
/// along each side no further apart than a bay (the same number on every row, so that the rows
/// pair up). Each with which side it is on.
fn standards(sh: &Shape, off: f32) -> Vec<(f32, f32, usize)> {
    let (x0, z0, x1, z1) = (sh.x0 - off, -off, sh.x1 + off, sh.d + off);
    let sides = [((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, z0))];
    let mut v = vec![];
    for (k, (a, b)) in sides.into_iter().enumerate() {
        let body = if k % 2 == 0 { sh.x1 - sh.x0 } else { sh.d };
        let n = (body / 2.3).ceil().max(1.0) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            v.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, k));
        }
    }
    v
}

/// The scaffold round a house: two rows of standards, ledgers and transoms under each boarded
/// lift, guard rails and a toe board outside it, a ladder up to each lift, the loading bay on
/// the front with a pallet of bricks on it, and rakers off the gable ends.
fn scaffold(g: &mut Gen, f: &F, sh: &Shape, p: &Plot) {
    let lifts = p.lifts();
    let Some(&top) = lifts.last() else { return };
    let foot = p.foot - p.base;
    let (inner, outer) = (standards(sh, SCAF_IN), standards(sh, SCAF_OUT));
    for (i, o) in inner.iter().zip(&outer) {
        tube(g, f, (i.0, -DOWN, i.1), (i.0, top + 0.15, i.1));
        tube(g, f, (o.0, -DOWN, o.1), (o.0, top + 1.1, o.1));
        g.coll(f, o.0 - 0.07, o.1 - 0.07, o.0 + 0.07, o.1 + 0.07, top + 1.1, false);
        for l in lifts {
            tube(g, f, (i.0, l - 0.06, i.1), (o.0, l - 0.06, o.1));
        }
    }
    let (t0, t1) = sh.trap();
    for (k, &l) in lifts.iter().enumerate() {
        for (off, rails) in [(SCAF_IN, false), (SCAF_OUT, true)] {
            let (x0, z0, x1, z1) = (sh.x0 - off, -off, sh.x1 + off, sh.d + off);
            for (a, b) in [((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, z0))] {
                tube(g, f, (a.0, l - 0.01, a.1), (b.0, l - 0.01, b.1));
                if rails {
                    tube(g, f, (a.0, l + 0.52, a.1), (b.0, l + 0.52, b.1));
                    tube(g, f, (a.0, l + 1.0, a.1), (b.0, l + 1.0, b.1));
                    bar(g, f, 0xb39a6a, (a.0, l + BOARD + 0.08, a.1), (b.0, l + BOARD + 0.08, b.1), 0.03, 0.16);
                }
            }
        }
        // the boards: along the front (but the trap) and the back, and down the sides
        let y = l + BOARD;
        let (a, b) = (SCAF_IN + 0.04, SCAF_OUT - 0.03);
        let mut fronts = vec![(sh.x0 - b, sh.x1 + b)];
        if k > 0 {
            fronts = vec![(sh.x0 - b, t0), (t1, sh.x1 + b)];
        }
        for (xa, xb) in fronts {
            sheet(g, f, T_BOARD, [(xa, y, -a), (xb, y, -a), (xb, y, -b), (xa, y, -b)], [(xa, a), (xb, a), (xb, b), (xa, b)]);
        }
        sheet(g, f, T_BOARD, [(sh.x0 - b, y, sh.d + b), (sh.x1 + b, y, sh.d + b), (sh.x1 + b, y, sh.d + a), (sh.x0 - b, y, sh.d + a)], [(sh.x0 - b, b), (sh.x1 + b, b), (sh.x1 + b, a), (sh.x0 - b, a)]);
        for (xa, xb) in [(sh.x0 - b, sh.x0 - a), (sh.x1 + a, sh.x1 + b)] {
            sheet(g, f, T_BOARD, [(xa, y, sh.d + a), (xb, y, sh.d + a), (xb, y, -a), (xa, y, -a)], [(sh.d + a, xa), (sh.d + a, xb), (-a, xb), (-a, xa)]);
        }
        // the ladder up to it: from the ground, leant on the front; from the lift under, along it
        let ladder = |g: &mut Gen, from: (f32, f32, f32), to: (f32, f32, f32), across: (f32, f32)| {
            // (it stands a metre over the lift it lands on)
            let d = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
            let over = 0.9 / d.1.max(0.1);
            let to = (to.0 + d.0 * over, to.1 + d.1 * over, to.2 + d.2 * over);
            for s in [-1.0f32, 1.0] {
                let o = (across.0 * 0.21 * s, across.1 * 0.21 * s);
                bar(g, f, 0xb8bcc0, (from.0 + o.0, from.1, from.2 + o.1), (to.0 + o.0, to.1, to.2 + o.1), 0.03, 0.07);
            }
            let rungs = ((to.1 - from.1) / 0.28) as usize;
            for r in 1..rungs {
                let t = r as f32 / rungs as f32;
                let c = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, from.2 + (to.2 - from.2) * t);
                bar(g, f, 0xb8bcc0, (c.0 - across.0 * 0.21, c.1, c.2 - across.1 * 0.21), (c.0 + across.0 * 0.21, c.1, c.2 + across.1 * 0.21), 0.03, 0.03);
            }
        };
        if k == 0 {
            ladder(g, (sh.ladder_x(), foot, -SCAF_OUT - LADDER_RUN), (sh.ladder_x(), y, -SCAF_OUT), (1.0, 0.0));
        } else {
            ladder(g, (t0, lifts[k - 1] + BOARD, -0.85), (t1, y, -0.85), (0.0, 1.0));
        }
    }
    // the loading bay at the top lift
    let (bx, y) = (sh.bay_x(), top + BOARD);
    let (zb, za) = (-SCAF_OUT - BAY_OUT, -SCAF_OUT);
    sheet(g, f, T_BOARD, [(bx - BAY_HALF, y, za), (bx + BAY_HALF, y, za), (bx + BAY_HALF, y, zb), (bx - BAY_HALF, y, zb)], [(bx - BAY_HALF, za), (bx + BAY_HALF, za), (bx + BAY_HALF, zb), (bx - BAY_HALF, zb)]);
    for s in [-1.0f32, 1.0] {
        let x = bx + s * BAY_HALF;
        tube(g, f, (x, foot - 0.3, zb), (x, top + 1.1, zb));
        g.coll(f, x - 0.07, zb - 0.07, x + 0.07, zb + 0.07, top + 1.1, false);
        for h in [-0.01, 0.52, 1.0] {
            tube(g, f, (x, top + h, zb), (x, top + h, za));
        }
        tube(g, f, (x, foot - 0.3, zb), (x, top - 0.1, za));
    }
    tube(g, f, (bx - BAY_HALF, top - 0.01, zb), (bx + BAY_HALF, top - 0.01, zb));
    g.cbox(f, 0x8a7350, bx - 0.55, zb + 0.5, bx + 0.55, zb + 1.5, y, y + 0.14);
    g.tblock(f, T_BRICK_NEW, bx - 0.5, zb + 0.55, bx + 0.5, zb + 1.45, y + 0.14, y + 0.95);
    // the rakers off the gable ends
    for (x, s) in [(sh.x0 - SCAF_OUT, -1.0f32), (sh.x1 + SCAF_OUT, 1.0)] {
        for z in [sh.d * 0.25, sh.d * 0.75] {
            tube(g, f, (x, top, z), (x + s * 2.6, foot - 0.4, z));
        }
    }
}

/// A window stuck on the front wall or the back: a white plastic frame with its sill, two or
/// three lights of dark glass, a top light across each and stuck-on bars; `curtains`: drawn
/// back at its sides.
fn window(g: &mut Gen, f: &F, sh: &Shape, o: &Op, curtains: Option<u32>, lit: bool) {
    // (out of the wall: towards -z on the front, +z on the back)
    let (zf, s) = if o.back { (sh.d, 1.0f32) } else { (0.0, -1.0) };
    let slice = |g: &mut Gen, gloss: bool, hex: u32, x0: f32, x1: f32, y0: f32, y1: f32, a: f32, b: f32| {
        let (za, zb) = (zf + s * a, zf + s * b);
        let m = f.mat((x0 + x1) * 0.5, (y0 + y1) * 0.5, (za + zb) * 0.5);
        let geo = if gloss { g.p.gloss(hex) } else { g.p.col(hex) };
        geo.cuboid_m(&m, v3(x1 - x0, y1 - y0, (zb - za).abs()), (1.0, 1.0, 1.0));
    };
    let (x0, x1) = (o.cx - o.w * 0.5, o.cx + o.w * 0.5);
    slice(g, false, WHITE, x0, x1, o.y0, o.y1, 0.0, 0.035);
    if o.what == What::Window {
        slice(g, false, WHITE, x0 - 0.06, x1 + 0.06, o.y0 - 0.05, o.y0, 0.0, 0.09);
    }
    let lights = if o.w > 1.45 { 3 } else if o.w > 0.95 { 2 } else { 1 };
    let lw = (o.w - 0.1) / lights as f32;
    for k in 0..lights {
        let (a, b) = (x0 + 0.05 + lw * k as f32 + 0.025, x0 + 0.05 + lw * (k + 1) as f32 - 0.025);
        slice(g, true, GLASS, a, b, o.y0 + 0.06, o.y1 - 0.06, 0.035, 0.05);
        if o.what == What::Window {
            // the top light's transom, and the stuck-on bars of the light under it
            let ty = o.y1 - 0.06 - (o.y1 - o.y0) * 0.27;
            slice(g, false, WHITE, a, b, ty - 0.025, ty + 0.025, 0.05, 0.062);
            slice(g, false, WHITE, (a + b) * 0.5 - 0.01, (a + b) * 0.5 + 0.01, o.y0 + 0.06, ty, 0.05, 0.058);
            let my = (o.y0 + 0.06 + ty) * 0.5;
            slice(g, false, WHITE, a, b, my - 0.01, my + 0.01, 0.05, 0.058);
        } else {
            slice(g, false, WHITE, (a + b) * 0.5 - 0.03, (a + b) * 0.5 + 0.03, o.y0 + 0.06, o.y1 - 0.06, 0.05, 0.065);
        }
    }
    if let Some(hex) = curtains {
        for (a, b) in [(x0 + 0.08, x0 + 0.08 + o.w * 0.14), (x1 - 0.08 - o.w * 0.14, x1 - 0.08)] {
            slice(g, false, hex, a, b, o.y0 + 0.07, o.y1 - 0.07, 0.05, 0.056);
        }
    }
    if lit {
        // the blind down and the light on behind it after dark (a lamp's material: it glows
        // when the lamps do), and what it throws out on the ground
        let (za, zb) = (zf + s * 0.05, zf + s * 0.054);
        let m = f.mat(o.cx, (o.y0 + o.y1) * 0.5, (za + zb) * 0.5);
        g.p.lamp(0xf0d8a8).cuboid_m(&m, v3(o.w - 0.16, o.y1 - o.y0 - 0.14, 0.004), (1.0, 1.0, 1.0));
        let out = f.v(o.cx, 0.0, zf + s) - f.v(o.cx, 0.0, zf);
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: f.v(o.cx, (o.y0 + o.y1) * 0.5, zf + s * 0.9), dir: (out + v3(0.0, -0.35, 0.0)).normalize(), color: 0xffc888, power: 0.35 });
    }
}

/// A neo-Georgian front door: six panels in a dark gloss colour, a white surround with a flat
/// hood and a little pediment over it, a step.
fn front_door(g: &mut Gen, f: &F, o: &Op, hex: u32) {
    let (x0, x1) = (o.cx - o.w * 0.5, o.cx + o.w * 0.5);
    g.cbox(f, WHITE, x0 - 0.12, -0.05, x1 + 0.12, 0.0, o.y0, o.y1 + 0.1);
    let m = f.mat(o.cx, (o.y0 + o.y1 - 0.3) * 0.5, -0.06);
    g.p.gloss(hex).cuboid_m(&m, v3(o.w - 0.1, o.y1 - 0.3 - o.y0 - 0.04, 0.03), (1.0, 1.0, 1.0));
    // the fanlight, the panels, the letter box
    let m = f.mat(o.cx, o.y1 - 0.15, -0.06);
    g.p.gloss(GLASS).cuboid_m(&m, v3(o.w - 0.16, 0.2, 0.03), (1.0, 1.0, 1.0));
    for (px, py, ph) in [(-0.2f32, 0.35f32, 0.45f32), (0.2, 0.35, 0.45), (-0.2, 1.0, 0.6), (0.2, 1.0, 0.6), (-0.2, 1.6, 0.3), (0.2, 1.6, 0.3)] {
        g.cbox(f, crate::tex::shade(hex, 0.72), o.cx + px - 0.14, -0.08, o.cx + px + 0.14, -0.074, o.y0 + py - ph * 0.5 + 0.05, o.y0 + py + ph * 0.5 + 0.05);
    }
    g.cbox(f, 0xc8a84a, o.cx - 0.1, -0.085, o.cx + 0.1, -0.075, o.y0 + 0.98, o.y0 + 1.03);
    // the hood on its brackets and the pediment
    g.cbox(f, WHITE, x0 - 0.3, -0.55, x1 + 0.3, 0.0, o.y1 + 0.1, o.y1 + 0.18);
    let (pa, pb, pc) = (f.v(x0 - 0.3, o.y1 + 0.18, -0.55), f.v(x1 + 0.3, o.y1 + 0.18, -0.55), f.v(o.cx, o.y1 + 0.5, -0.55));
    g.p.col(WHITE).quad2([pa, pb, pc, pc], [(0.0, 0.0); 4]);
    g.p.col(0xdedcd4).quad2([pa, pc, f.v(o.cx, o.y1 + 0.5, 0.0), f.v(x0 - 0.3, o.y1 + 0.18, 0.0)], [(0.0, 0.0); 4]);
    g.p.col(0xdedcd4).quad2([pc, pb, f.v(x1 + 0.3, o.y1 + 0.18, 0.0), f.v(o.cx, o.y1 + 0.5, 0.0)], [(0.0, 0.0); 4]);
    for x in [x0 - 0.2, x1 + 0.2] {
        g.cbox(f, WHITE, x - 0.04, -0.4, x + 0.04, 0.0, o.y1 - 0.25, o.y1 + 0.1);
    }
    g.cbox(f, 0xa9a69c, x0 - 0.15, -0.5, x1 + 0.15, 0.0, -DOWN, o.y0);
}

/// A white up-and-over garage door on the wall at local z = `z` from `x0` to `x1`.
fn garage_door(g: &mut Gen, f: &F, x0: f32, x1: f32, z: f32, y0: f32, y1: f32) {
    g.cbox(f, WHITE, x0, z - 0.05, x1, z, y0, y1);
    for k in 1..5 {
        let y = y0 + (y1 - y0) * k as f32 / 5.0;
        g.cbox(f, 0xb9b9b4, x0 + 0.05, z - 0.056, x1 - 0.05, z - 0.05, y - 0.012, y + 0.012);
    }
    g.cbox(f, 0x2a2a2c, (x0 + x1) * 0.5 - 0.05, z - 0.07, (x0 + x1) * 0.5 + 0.05, z - 0.05, y0 + 0.75, y0 + 0.8);
}

/// The door colours a buyer chooses from.
const DOORS: [u32; 5] = [0x1f3a2c, 0x1c2a52, 0x6e1c1c, 0x18181a, 0xf2f2ee];
const CURTAINS: [u32; 5] = [0xe8dcc0, 0xc98a8a, 0x8aa0c0, 0xd8c070, 0xdadada];

/// A house with its windows in: glazed, lived in or shown.
fn finished(g: &mut Gen, f: &F, sh: &Shape, p: &Plot) {
    let rs = runs(sh);
    let lived = p.stage >= Stage::Done;
    for r in &rs {
        leaf(g, f, r, T_BRICK_NEW, 0.0, -DOWN, sh.eaves, false, false);
    }
    gables(g, f, sh, false);
    roof(g, f, sh, T_INTERLOCK, false, true);
    // fascias and gutters under the eaves, bargeboards up the gables
    for (z, s) in [(-0.3f32, -1.0f32), (sh.d + 0.3, 1.0)] {
        g.cbox(f, WHITE, sh.x0 - 0.25, z - 0.02, sh.x1 + 0.25, z + 0.02, sh.eaves - 0.36, sh.eaves - 0.18);
        g.cbox(f, 0x2c2c2e, sh.x0 - 0.25, z + s * 0.02 - 0.05, sh.x1 + 0.25, z + s * 0.02 + 0.05, sh.eaves - 0.22, sh.eaves - 0.14);
    }
    let (half, rise) = (sh.d * 0.5, sh.rise());
    for x in [sh.x0 - 0.24, sh.x1 + 0.24] {
        for (z, s) in [(half * 0.5 - 0.17, 1.0f32), (sh.d - half * 0.5 + 0.17, -1.0)] {
            let m = f.mat(x, sh.eaves + rise * 0.5 - 0.2, z) * pitch(s * rise, half);
            g.p.col(WHITE).cuboid_m(&m, v3(0.03, 0.2, half.hypot(rise) + 0.4), (1.0, 1.0, 1.0));
        }
    }
    let door = DOORS[(p.key >> 5) as usize % DOORS.len()];
    for (k, o) in openings(sh).iter().enumerate() {
        let curtains = (lived && o.what == What::Window).then(|| CURTAINS[((p.key >> 7) as usize + k / 4) % CURTAINS.len()]);
        match o.what {
            What::Door => front_door(g, f, o, door),
            What::GarageDoor => garage_door(g, f, o.cx - o.w * 0.5, o.cx + o.w * 0.5, 0.0, o.y0, o.y1),
            _ => window(g, f, sh, o, curtains, lit(p, o)),
        }
    }
    if sh.gable {
        token_gable(g, f, sh);
    }
    let solid_x1 = match sh.garage {
        Garage::Beside(w) => {
            // the garage beside it, set back, under a roof of its own
            let (x0, x1, z0, z1, h) = (sh.x1, sh.x1 + w, 0.6, 6.0, 2.45);
            for (a, b) in [((x1, z0), (x0, z0)), ((x0, z1), (x1, z1)), ((x1, z1), (x1, z0))] {
                g.wall(f, T_BRICK_NEW, a, b, -DOWN, h);
            }
            g.lean_roof(f, T_INTERLOCK, x0, z0 - 0.3, x1 + 0.2, z1 + 0.2, h + 0.9, h + 0.9 - (z1 - z0 + 0.5) * 0.18);
            let (tu, tv) = tile_m(T_BRICK_NEW);
            g.p.tex(T_BRICK_NEW).quad([f.v(x1, h, z0), f.v(x0, h, z0), f.v(x0, h + 0.9, z0), f.v(x1, h + 0.9, z0)], [(x1 / tu, -h / tv), (x0 / tu, -h / tv), (x0 / tu, -(h + 0.9) / tv), (x1 / tu, -(h + 0.9) / tv)]);
            g.p.tex(T_BRICK_NEW).quad([f.v(x1, h, z1), f.v(x1, h, z0), f.v(x1, h + 0.9, z0), f.v(x1, h + 0.9 - (z1 - z0) * 0.18, z1)], [(z1 / tu, -h / tv), (z0 / tu, -h / tv), (z0 / tu, -(h + 0.9) / tv), (z1 / tu, -(h + 0.3) / tv)]);
            garage_door(g, f, x0 + 0.3, x1 - 0.3, z0, SLAB - 0.1, 2.15);
            g.coll(f, x0, z0, x1, z1, h + 0.9, true);
            x1
        }
        _ => sh.x1,
    };
    g.coll(f, sh.x0, 0.0, sh.x1, sh.d, sh.eaves + rise, true);
    if lived {
        garden(g, f, sh, p, solid_x1);
    }
    if p.stage == Stage::Show {
        // the plaque by the door, and the flags on their poles at the front of the lawn
        let c = (sh.x0 + sh.x1) * 0.5;
        picture(g, f, sitetex::sign_uv(sitetex::SIGN_SHOW_HOME), c + 0.98, -0.04, 1.3, 0.5, 0.5, false);
        let fr = p.kind.frontage() * 0.5;
        for (k, x) in [-fr + 1.0, fr - 1.0].into_iter().enumerate() {
            let z = -SHOW_BACK + 1.0;
            let (wx, wz) = f.p(x, z);
            on_ground(g, wx, wz, |g| {
                g.p.col(0xd8d8d4).prism(&tr(wx, 0.0, wz), 0.05, 0.03, 7.6, 8, true);
                let uv = sitetex::sign_uv(if k == 0 { sitetex::SIGN_FLAG } else { sitetex::SIGN_FLAG_SHOW });
                picture(g, f, uv, x - 0.78, z, 5.5, 1.45, 1.9, true);
                g.coll(f, x - 0.08, z - 0.08, x + 0.08, z + 0.08, 7.6, false);
            });
        }
    }
}

/// The Curlew's gable over the right of its front: black boards on cream render, under a roof
/// of its own running back into the main one.
fn token_gable(g: &mut Gen, f: &F, sh: &Shape) {
    let (gx, gw) = (sh.x1 - 2.2, 2.2);
    let gh = gw * 0.75;
    let (e, zr) = (sh.eaves - 0.1, gh / 0.7);
    let pt = |x: f32, y: f32, z: f32| f.v(x, y, z);
    g.p.col(0xe9e2cf).quad([pt(gx + gw, e, -0.02), pt(gx - gw, e, -0.02), pt(gx, e + gh, -0.02), pt(gx, e + gh, -0.02)], [(0.0, 0.0); 4]);
    let dark = 0x2a2420;
    g.cbox(f, dark, gx - gw, -0.05, gx + gw, -0.02, e - 0.08, e + 0.08);
    for dx in [-1.1f32, 0.0, 1.1] {
        let top = e + gh * (1.0 - dx.abs() / gw) - 0.05;
        g.cbox(f, dark, gx + dx - 0.07, -0.05, gx + dx + 0.07, -0.02, e, top);
    }
    let (tu, tv) = tile_m(T_INTERLOCK);
    for s in [-1.0f32, 1.0] {
        let (a, b, c) = (pt(gx + s * (gw + 0.25), e - 0.19, -0.3), pt(gx, e + gh + 0.03, -0.3), pt(gx, e + gh + 0.03, zr));
        let uv = [(0.0, gw.hypot(gh) / tv), (0.0, 0.0), (zr / tu, 0.0), (zr / tu, 0.0)];
        g.p.tex(T_INTERLOCK).quad2([a, b, c, c], uv);
        // the bargeboard up its front edge
        bar(g, f, dark, (gx + s * (gw + 0.25), e - 0.24, -0.31), (gx, e + gh - 0.02, -0.31), 0.03, 0.18);
    }
}

/// The turf, the block-paved drive, the path and the patio, the garden fences, and on some a
/// "SOLD" board on the lawn and the buyers' car on the drive.
fn garden(g: &mut Gen, f: &F, sh: &Shape, p: &Plot, solid_x1: f32) {
    let fr = p.kind.frontage() * 0.5;
    let show = p.stage == Stage::Show;
    let gd = if show { SHOW_BACK } else { SETBACK };
    // the drives: in front of the garage, or of each half of a pair
    let drives: Vec<(f32, f32, f32)> = match sh.garage {
        Garage::Beside(w) => vec![(sh.x1 + 0.15, sh.x1 + w - 0.15, 0.6)],
        Garage::Built => vec![(sh.x0 + 0.35, sh.x0 + 2.85, 0.0)],
        Garage::None => vec![(sh.x0 + 0.1, sh.x0 + 2.7, -0.3), (sh.x1 - 2.7, sh.x1 - 0.1, -0.3)],
    };
    // the front: the drives, and turf between and beside them (laid in pieces, none over another)
    let mut x = -fr;
    for &(a, b, z1) in &drives {
        g.top(f, T_GRASS, x, -gd, a, 0.0, 0.03);
        g.top(f, T_COBBLE, a, -gd, b, z1, 0.035);
        x = b;
    }
    g.top(f, T_GRASS, x, -gd, fr, 0.0, 0.03);
    // the sides and the back
    g.top(f, T_GRASS, -fr, 0.0, sh.x0, sh.d, 0.03);
    g.top(f, T_GRASS, solid_x1, 0.0, fr, sh.d, 0.03);
    g.top(f, T_GRASS, -fr, sh.d, fr, sh.d + BACK, 0.03);
    // the path along the front to the door, and the patio, at the house's floor line
    for o in openings(sh).iter().filter(|o| o.what == What::Door) {
        let near = drives.iter().map(|d| if o.cx < d.0 { d.0 } else { d.1 }).min_by(|a, b| (a - o.cx).abs().total_cmp(&(b - o.cx).abs())).unwrap();
        g.slab(f, T_PAVE, near.min(o.cx - 0.6), -1.35, near.max(o.cx + 0.6), -0.5, 0.05);
    }
    g.slab(f, T_PAVE, sh.x0 + 0.4, sh.d, sh.x1 - 0.4, sh.d + 2.2, 0.05);
    // the fences: down the left and across the back, down the right unless the next garden's
    // fence stands there, and between the two gardens of a pair
    let s = super::site();
    let (nx, nz) = f.p(fr + 0.6, sh.d + BACK * 0.5);
    let neighbour = s.is_some_and(|s| s.plots.iter().any(|o| o.stage >= Stage::Done && !std::ptr::eq(o, p) && o.holds([nx, nz])));
    g.boundary(f, 3, -fr + 0.1, 1.2, -fr + 0.1, sh.d + BACK, true);
    g.boundary(f, 3, -fr + 0.1, sh.d + BACK, fr - 0.1, sh.d + BACK, true);
    if !neighbour {
        g.boundary(f, 3, fr - 0.1, 1.2, fr - 0.1, sh.d + BACK, true);
    }
    if sh.halves == 2 {
        let c = (sh.x0 + sh.x1) * 0.5;
        g.boundary(f, 3, c, sh.d, c, sh.d + BACK, true);
    }
    if show {
        return;
    }
    if p.key % 3 != 0 {
        let (x, z) = (drives[0].0 - 1.2, -gd + 0.9);
        let (wx, wz) = f.p(x, z);
        on_ground(g, wx, wz, |g| {
            g.cbox(f, 0xe8e6de, x - 0.04, z - 0.04, x + 0.04, z + 0.04, 0.0, 2.3);
            picture(g, f, sitetex::sign_uv(sitetex::SIGN_SOLD), x + 0.42, z - 0.05, 1.5, 0.76, 0.76, true);
        });
    }
    for (k, &(a, b, _)) in drives.iter().enumerate() {
        if (p.key >> (11 + k)) % 3 == 0 {
            let (wx, wz) = f.p((a + b) * 0.5, -gd * 0.5 - 0.3);
            g.c.parked.push((wx, wz, f.heading()));
        }
    }
}
