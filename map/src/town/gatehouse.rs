//! HMP North Sands' gatehouse on the Coast Road: the first thing the game shows (scene 01 opens
//! at its gate). A Victorian gaol gatehouse of no prison in particular, still in use in the late
//! 1990s: a castellated block of sandstone ashlar standing forward of the perimeter wall, a deep
//! round arch with the vehicle gates set back in it, square turrets at its front corners, lower
//! lodge wings either side (the visitors' door in the left one), small barred windows, a plinth,
//! a string course over the arch and a cornice under the battlements.
//!
//! The masonry is built here in the photographic prison stone (`T_PRISON_STONE`), so it runs on
//! from the perimeter wall without a seam; everything on it that is not plain walling is the
//! Blender-built `PropModel::PrisonGate` (`assets/prison_gate.py`): the arch's voussoirs and
//! imposts, the gates (their leaves and the wicket are parts of their own, shut), window bars and
//! sills, the visitors' door, the intercoms, CCTV, the floodlight, the official sign board and a
//! bin. The yellow lines on the forecourt and the lamps' light are added here.
//!
//! Numbers are in the site's frame (`graph::build_site`: x along the front, z into the site, the
//! site's front at z = -32 looking to the road); the model is placed with its origin on the
//! ground in the middle of the gatehouse's front face (`GF`). Keep them in step with the script.
use super::*;

/// The gatehouse's front face and back; the main block's half width.
pub(super) const GF: f32 = -29.6;
const GB: f32 = -20.0;
const HW: f32 = 8.0;
/// The roof (behind the parapet), the parapet's coping, the merlons' height over it.
const ROOF: f32 = 9.0;
const TOP: f32 = 9.5;
const MER: f32 = 0.8;
/// The arch: half its span, the springing, how far back the gates stand.
const AR: f32 = 2.2;
const YS: f32 = 3.6;
const GD: f32 = 2.4;
/// The corner turrets (x from the middle, z), their height to the battlements.
const TX: (f32, f32) = (6.1, 8.25);
const TZ: (f32, f32) = (-29.95, -27.85);
const TTOP: f32 = 10.6;
/// The lodge wings either side (x from the middle, z), their height.
const WX: (f32, f32) = (8.0, 14.0);
const WZ: (f32, f32) = (-28.4, -22.0);
const WTOP: f32 = 6.0;
/// How deep a window or door opening is: the model puts the glass or the door at the back.
const REVEAL: f32 = 0.25;
/// The visitors' door in the +x wing (middle, width, height).
const DOOR: (f32, f32, f32) = (11.0, 1.1, 2.3);
const YELLOW: u32 = 0xd8b83a;

/// An opening in a face: (along0, along1, y0, y1, lined): lined round with stone `REVEAL` deep
/// and closed in the dark behind (a window or a door), or left as it is (the arch).
type Hole = (f32, f32, f32, f32, bool);

/// Builds the gatehouse on the prison's site; `f` is the site's frame.
pub(super) fn gatehouse(g: &mut Gen, f: &F) {
    let base = g.level(f, -WX.1, TZ.0, WX.1, GB);
    g.lifted(base, |g| {
        let s = Stone { f: *f };
        masonry(g, &s);
        // the details (assets/prison_gate.py): its front is its +z, turned to the frame's -z
        let (wx, wz) = f.p(0.0, GF);
        g.model0(PropModel::PrisonGate, wx, wz, f.yaw() + PI);
        lamps(g, f);
        // solid: the piers either side of the arch and the block behind the gates (the arch is
        // open to its gates, so he can stand at the wicket), the turrets, the wings
        g.coll(f, -HW, GF, -AR, GB, TOP + MER, true);
        g.coll(f, AR, GF, HW, GB, TOP + MER, true);
        g.coll(f, -AR, GF + GD, AR, GB, TOP + MER, true);
        for sx in [-1.0f32, 1.0] {
            let (a, b) = (sx * TX.0, sx * TX.1);
            g.coll(f, a.min(b), TZ.0, a.max(b), TZ.1, TTOP + 0.8, true);
            let (a, b) = (sx * WX.0, sx * WX.1);
            g.coll(f, a.min(b), WZ.0, a.max(b), WZ.1, WTOP, true);
        }
        // the sign board's posts and the bin
        g.coll(f, -12.5, -31.2, -10.5, -30.9, 2.3, false);
        g.coll(f, 12.6, -29.3, 13.2, -28.7, 1.0, false);
    });
    lines(g, f);
}

/// Stone faces in the frame, textured from points fixed in the world so that faces in line run
/// on and every face of the building agrees with the perimeter wall's coursing.
struct Stone {
    f: F,
}

impl Stone {
    /// A direction in the frame (x, y, z) as a world vector.
    fn dir(&self, n: (f32, f32, f32)) -> V3 {
        let (a, b) = self.f.p(n.0, n.2);
        let (o0, o1) = self.f.p(0.0, 0.0);
        v3(a - o0, n.1, b - o1)
    }
    fn uv(&self, p: V3, n: V3) -> (f32, f32) {
        let (tu, tv) = tile_m(T_PRISON_STONE);
        if n.y.abs() > 0.7 {
            return (p.x / tu, p.z / tv);
        }
        // along the face: the horizontal at right angles to its normal, rising to the right as
        // seen from in front
        let h = (n.x * n.x + n.z * n.z).sqrt().max(1e-6);
        let (ax, az) = (n.z / h, -n.x / h);
        ((p.x * ax + p.z * az) / tu, -p.y / tv)
    }
    /// A quad (frame points (x, y, z)) facing `n` (a frame direction), wound to face it.
    fn quad(&self, g: &mut Gen, q: [(f32, f32, f32); 4], n: (f32, f32, f32)) {
        let w = q.map(|p| self.f.v(p.0, p.1, p.2));
        let nw = self.dir(n);
        let uv = w.map(|p| self.uv(p, nw));
        quad_facing(g.p.tex(T_PRISON_STONE), w, uv, nw);
    }
    /// A box of stone: its four sides and its top, and its underside when `under` (a band that
    /// stands out from the wall and is seen from below).
    #[allow(clippy::too_many_arguments)]
    fn block(&self, g: &mut Gen, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32, under: bool) {
        let s = self;
        s.quad(g, [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0)], (0.0, 0.0, -1.0));
        s.quad(g, [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], (0.0, 0.0, 1.0));
        s.quad(g, [(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], (-1.0, 0.0, 0.0));
        s.quad(g, [(x1, y0, z0), (x1, y0, z1), (x1, y1, z1), (x1, y1, z0)], (1.0, 0.0, 0.0));
        s.quad(g, [(x0, y1, z0), (x1, y1, z0), (x1, y1, z1), (x0, y1, z1)], (0.0, 1.0, 0.0));
        if under {
            s.quad(g, [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)], (0.0, -1.0, 0.0));
        }
    }
    /// A wall face in the plane z = `c` (`xside` false: from x = a0 to a1) or x = `c` (`xside`:
    /// from z = a0 to a1), facing `out` (+1 or -1 along that axis), from y0 to y1, with openings:
    /// each is lined round with stone `REVEAL` deep and closed behind in the dark.
    #[allow(clippy::too_many_arguments)]
    fn face(&self, g: &mut Gen, xside: bool, c: f32, out: f32, a0: f32, a1: f32, y0: f32, y1: f32, holes: &[Hole]) {
        let pt = |a: f32, y: f32, d: f32| if xside { (c - out * d, y, a) } else { (a, y, c - out * d) };
        let n = if xside { (out, 0.0, 0.0) } else { (0.0, 0.0, out) };
        let mut cuts_a = vec![a0, a1];
        let mut cuts_y = vec![y0, y1];
        for h in holes {
            cuts_a.extend([h.0, h.1]);
            cuts_y.extend([h.2, h.3]);
        }
        let sort = |v: &mut Vec<f32>, lo: f32, hi: f32| {
            v.retain(|x| *x >= lo && *x <= hi);
            v.sort_by(f32::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        };
        sort(&mut cuts_a, a0, a1);
        sort(&mut cuts_y, y0, y1);
        // row by row, the runs of solid cells as one quad each
        for j in 0..cuts_y.len() - 1 {
            let (ya, yb) = (cuts_y[j], cuts_y[j + 1]);
            let ym = (ya + yb) * 0.5;
            let mut run: Option<f32> = None;
            for i in 0..cuts_a.len() - 1 {
                let am = (cuts_a[i] + cuts_a[i + 1]) * 0.5;
                let open = holes.iter().any(|h| am > h.0 && am < h.1 && ym > h.2 && ym < h.3);
                match (open, run) {
                    (false, None) => run = Some(cuts_a[i]),
                    (true, Some(s)) => {
                        self.quad(g, [pt(s, ya, 0.0), pt(cuts_a[i], ya, 0.0), pt(cuts_a[i], yb, 0.0), pt(s, yb, 0.0)], n);
                        run = None;
                    }
                    _ => {}
                }
            }
            if let Some(s) = run {
                self.quad(g, [pt(s, ya, 0.0), pt(a1, ya, 0.0), pt(a1, yb, 0.0), pt(s, yb, 0.0)], n);
            }
        }
        // the reveals and the dark behind
        let inward = |d: (f32, f32, f32)| if xside { (0.0, d.1, d.0) } else { d };
        for h in holes.iter().filter(|h| h.4) {
            let (ha, hb, hy0, hy1, _) = *h;
            let d = REVEAL;
            // the jambs, facing into the opening (along the face's own a axis)
            let (ja, jb) = if xside { ((0.0, 0.0, 1.0), (0.0, 0.0, -1.0)) } else { ((1.0, 0.0, 0.0), (-1.0, 0.0, 0.0)) };
            self.quad(g, [pt(ha, hy0, 0.0), pt(ha, hy0, d), pt(ha, hy1, d), pt(ha, hy1, 0.0)], ja);
            self.quad(g, [pt(hb, hy0, 0.0), pt(hb, hy0, d), pt(hb, hy1, d), pt(hb, hy1, 0.0)], jb);
            self.quad(g, [pt(ha, hy1, 0.0), pt(hb, hy1, 0.0), pt(hb, hy1, d), pt(ha, hy1, d)], inward((0.0, -1.0, 0.0)));
            if hy0 > 0.05 {
                self.quad(g, [pt(ha, hy0, 0.0), pt(hb, hy0, 0.0), pt(hb, hy0, d), pt(ha, hy0, d)], inward((0.0, 1.0, 0.0)));
            }
            let back = [pt(ha, hy0, d + 0.02), pt(hb, hy0, d + 0.02), pt(hb, hy1, d + 0.02), pt(ha, hy1, d + 0.02)].map(|p| self.f.v(p.0, p.1, p.2));
            quad_facing(g.p.col(0x0e0f10), back, [(0.0, 0.0); 4], self.dir(n));
        }
    }
}

/// A quad wound so that it faces `want`.
fn quad_facing(geo: &mut crate::meshgen::Geo, q: [V3; 4], uv: [(f32, f32); 4], want: V3) {
    let n = (q[1] - q[0]).cross(&(q[2] - q[0]));
    let n = if n.norm() < 1e-9 { (q[2] - q[0]).cross(&(q[3] - q[0])) } else { n };
    if n.dot(&want) >= 0.0 {
        geo.quad(q, uv);
    } else {
        geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }
}

fn masonry(g: &mut Gen, s: &Stone) {
    let (crown, n_arc) = (YS + AR, 16);
    // ---- the main block. Its front, between the turrets: the arch, two windows low down beside
    // it and four over the string course
    let mut holes: Vec<Hole> = vec![(-AR, AR, 0.0, crown, false)];
    for x in [-4.4f32, 4.4] {
        holes.push((x - 0.35, x + 0.35, 1.5, 2.6, true));
    }
    for x in [-4.4f32, -1.6, 1.6, 4.4] {
        holes.push((x - 0.4, x + 0.4, 7.2, 8.2, true));
    }
    s.face(g, false, GF, -1.0, -TX.0, TX.0, 0.0, TOP, &holes);
    // the spandrels over the arch's curve, up to its box's top
    let arc = |i: usize| {
        let t = PI * i as f32 / n_arc as f32;
        (AR * t.cos(), YS + AR * t.sin(), t)
    };
    for i in 0..n_arc {
        let ((xa, ya, _), (xb, yb, _)) = (arc(i), arc(i + 1));
        s.quad(g, [(xa, ya, GF), (xb, yb, GF), (xb, crown, GF), (xa, crown, GF)], (0.0, 0.0, -1.0));
    }
    // the arch: its reveals up to the springing and its barrel back past the gates (so that
    // nothing shows through the gap round the leaves), and the dark behind them
    let back_z = GF + GD + 0.25;
    for sx in [-1.0f32, 1.0] {
        let x = sx * AR;
        s.quad(g, [(x, 0.0, GF), (x, 0.0, back_z), (x, YS, back_z), (x, YS, GF)], (-sx, 0.0, 0.0));
    }
    let (tu, tv) = tile_m(T_PRISON_STONE);
    for i in 0..n_arc {
        let ((xa, ya, ta), (xb, yb, tb)) = (arc(i), arc(i + 1));
        let tm = (ta + tb) * 0.5;
        let n = (-tm.cos(), -tm.sin(), 0.0);
        let q = [(xa, ya, GF), (xb, yb, GF), (xb, yb, back_z), (xa, ya, back_z)];
        let w = q.map(|p| s.f.v(p.0, p.1, p.2));
        let d = back_z - GF;
        let uv = [(ta * AR / tu, 0.0), (tb * AR / tu, 0.0), (tb * AR / tu, d / tv), (ta * AR / tu, d / tv)];
        quad_facing(g.p.tex(T_PRISON_STONE), w, uv, s.dir(n));
    }
    let back = [(-AR, 0.0), (AR, 0.0), (AR, crown), (-AR, crown)].map(|(x, y)| s.f.v(x, y, back_z + 0.01));
    quad_facing(g.p.col(0x0e0f10), back, [(0.0, 0.0); 4], s.dir((0.0, 0.0, -1.0)));
    // its sides (a window high in each, over the wings) and back
    for sx in [-1.0f32, 1.0] {
        s.face(g, true, sx * HW, sx, TZ.1, GB, 0.0, TOP, &[(-24.4, -23.6, 7.2, 8.2, true)]);
    }
    s.face(g, false, GB, 1.0, -HW, HW, 0.0, TOP, &[]);
    // the plinth along the front (not across the arch) and the string course over the arch
    for sx in [-1.0f32, 1.0] {
        let (a, b) = (sx * AR, sx * TX.0);
        s.block(g, a.min(b), GF - 0.08, a.max(b), GF, -0.3, 0.55, false);
    }
    s.block(g, -TX.0, GF - 0.1, TX.0, GF, 6.75, 6.95, true);
    // the cornice under the battlements, round the front and sides
    s.block(g, -TX.0, GF - 0.15, TX.0, GF, 8.5, 8.72, true);
    for sx in [-1.0f32, 1.0] {
        let (a, b) = (sx * HW, sx * (HW + 0.15));
        s.block(g, a.min(b), TZ.1, a.max(b), GB, 8.5, 8.72, true);
    }
    // the parapet: its inner faces, its coping, the merlons along it, the roof inside
    let t = 0.4;
    let (ix0, ix1, iz0, iz1) = (-HW + t, HW - t, GF + t, GB - t);
    s.quad(g, [(ix0, ROOF, iz0), (ix1, ROOF, iz0), (ix1, TOP, iz0), (ix0, TOP, iz0)], (0.0, 0.0, 1.0));
    s.quad(g, [(ix0, ROOF, iz1), (ix1, ROOF, iz1), (ix1, TOP, iz1), (ix0, TOP, iz1)], (0.0, 0.0, -1.0));
    s.quad(g, [(ix0, ROOF, iz0), (ix0, ROOF, iz1), (ix0, TOP, iz1), (ix0, TOP, iz0)], (1.0, 0.0, 0.0));
    s.quad(g, [(ix1, ROOF, iz0), (ix1, ROOF, iz1), (ix1, TOP, iz1), (ix1, TOP, iz0)], (-1.0, 0.0, 0.0));
    for (x0, z0, x1, z1) in [(-HW, GF, HW, iz0), (-HW, iz1, HW, GB), (-HW, iz0, ix0, iz1), (ix1, iz0, HW, iz1)] {
        s.quad(g, [(x0, TOP, z0), (x1, TOP, z0), (x1, TOP, z1), (x0, TOP, z1)], (0.0, 1.0, 0.0));
    }
    g.slab(&s.f, T_FELT, ix0, iz0, ix1, iz1, ROOF);
    // merlons: 0.9 wide with 0.7 between, the front's centred on the arch
    let merlons = |len: f32| {
        let n = ((len + 0.7) / 1.6).floor().max(1.0) as usize;
        let lead = (len - (n as f32 * 1.6 - 0.7)) * 0.5;
        (0..n).map(move |k| lead + k as f32 * 1.6).collect::<Vec<f32>>()
    };
    for a in merlons(2.0 * TX.0) {
        let x = -TX.0 + a;
        s.block(g, x, GF, x + 0.9, GF + t, TOP, TOP + MER, false);
    }
    for a in merlons(GB - TZ.1 - t) {
        let z = TZ.1 + a;
        for sx in [-1.0f32, 1.0] {
            let (p, q) = (sx * HW, sx * (HW - t));
            s.block(g, p.min(q), z, p.max(q), z + 0.9, TOP, TOP + MER, false);
        }
    }
    for a in merlons(2.0 * HW) {
        let x = -HW + a;
        s.block(g, x, GB - t, x + 0.9, GB, TOP, TOP + MER, false);
    }
    // ---- the turrets: two slit windows up each front, a corbelled band, battlements
    for sx in [-1.0f32, 1.0] {
        let (a, b) = (sx * TX.0, sx * TX.1);
        let (x0, x1) = (a.min(b), a.max(b));
        let xm = sx * 7.175;
        s.face(g, false, TZ.0, -1.0, x0, x1, 0.0, TTOP, &[(xm - 0.11, xm + 0.11, 4.0, 5.0, true), (xm - 0.11, xm + 0.11, 8.6, 9.6, true)]);
        s.quad(g, [(x0, 0.0, TZ.0), (x0, 0.0, GF), (x0, TTOP, GF), (x0, TTOP, TZ.0)], (-1.0, 0.0, 0.0));
        s.quad(g, [(x1, 0.0, TZ.0), (x1, 0.0, GF), (x1, TTOP, GF), (x1, TTOP, TZ.0)], (1.0, 0.0, 0.0));
        let (xo, xi) = if sx > 0.0 { (x1, x0) } else { (x0, x1) };
        // the outer side, all the way back, and the back over the main block's roof
        s.quad(g, [(xo, 0.0, GF), (xo, 0.0, TZ.1), (xo, TTOP, TZ.1), (xo, TTOP, GF)], (sx, 0.0, 0.0));
        s.quad(g, [(x0, TOP, TZ.1), (x1, TOP, TZ.1), (x1, TTOP, TZ.1), (x0, TTOP, TZ.1)], (0.0, 0.0, 1.0));
        s.quad(g, [(xi, TOP, GF), (xi, TOP, TZ.1), (xi, TTOP, TZ.1), (xi, TTOP, GF)], (-sx, 0.0, 0.0));
        s.block(g, x0 - 0.08, TZ.0 - 0.08, x1 + 0.08, TZ.0, -0.3, 0.55, false);
        s.block(g, x0 - 0.1, TZ.0 - 0.1, x1 + 0.1, TZ.0, 6.75, 6.95, true);
        // the corbel band all round, the roof, the merlons at the corners and mid-sides
        s.block(g, x0 - 0.14, TZ.0 - 0.14, x1 + 0.14, TZ.1 + 0.14, TTOP - 0.45, TTOP, true);
        g.slab(&s.f, T_FELT, x0, TZ.0, x1, TZ.1, TTOP);
        let m = 0.55;
        for (mx, mz) in [(x0, TZ.0), (x1 - m, TZ.0), (x0, TZ.1 - m), (x1 - m, TZ.1 - m)] {
            s.block(g, mx, mz, mx + m, mz + m, TTOP, TTOP + 0.85, false);
        }
    }
    // ---- the lodge wings: a window in each, the visitors' door in the +x one; a band and a
    // coping at the top, a felt roof behind
    for sx in [-1.0f32, 1.0] {
        let (a, b) = (sx * WX.0, sx * WX.1);
        let (x0, x1) = (a.min(b), a.max(b));
        let mut holes: Vec<Hole> = vec![];
        if sx > 0.0 {
            holes.push((DOOR.0 - DOOR.1 * 0.5, DOOR.0 + DOOR.1 * 0.5, 0.0, DOOR.2, true));
            holes.push((12.7, 13.5, 1.9, 3.1, true));
        } else {
            holes.push((-11.55, -10.65, 1.9, 3.1, true));
        }
        s.face(g, false, WZ.0, -1.0, x0, x1, 0.0, WTOP, &holes);
        let xo = if sx > 0.0 { x1 } else { x0 };
        s.quad(g, [(xo, 0.0, WZ.0), (xo, 0.0, WZ.1), (xo, WTOP, WZ.1), (xo, WTOP, WZ.0)], (sx, 0.0, 0.0));
        s.quad(g, [(x0, 0.0, WZ.1), (x1, 0.0, WZ.1), (x1, WTOP, WZ.1), (x0, WTOP, WZ.1)], (0.0, 0.0, 1.0));
        // the plinth (broken by the door), the band, the coping
        let pl = if sx > 0.0 { vec![(x0, DOOR.0 - DOOR.1 * 0.5 - 0.2), (DOOR.0 + DOOR.1 * 0.5 + 0.2, x1 + 0.08)] } else { vec![(x0 - 0.08, x1)] };
        for (p, q) in pl {
            s.block(g, p, WZ.0 - 0.08, q, WZ.0, -0.3, 0.55, false);
        }
        let (bx0, bx1) = if sx > 0.0 { (x0, x1 + 0.1) } else { (x0 - 0.1, x1) };
        s.block(g, bx0, WZ.0 - 0.1, bx1, WZ.1 + 0.1, WTOP - 0.6, WTOP - 0.45, true);
        s.block(g, bx0, WZ.0 - 0.06, bx1, WZ.1 + 0.06, WTOP, WTOP + 0.18, true);
        g.slab(&s.f, T_FELT, x0, WZ.0, x1, WZ.1, WTOP + 0.18);
    }
}

/// The floodlight over the gate and the bulkhead lamp over the visitors' door: their lenses lit
/// after dark and the light they throw.
fn lamps(g: &mut Gen, f: &F) {
    use crate::gfx::{Light, LightKind};
    let tilt = 35f32.to_radians();
    // the flood (prison_gate.py `flood`): its lens faces forward and down
    let c = (0.0, 7.05, GF - 0.42);
    let (n, up) = ((0.0, -tilt.sin(), -tilt.cos()), (0.0, tilt.cos(), -tilt.sin()));
    let at = |a: f32, b: f32| f.v(c.0 + a, c.1 + n.1 * 0.108 + up.1 * b, c.2 + n.2 * 0.108 + up.2 * b);
    let q = [at(0.19, -0.13), at(-0.19, -0.13), at(-0.19, 0.13), at(0.19, 0.13)];
    let s = Stone { f: *f };
    quad_facing(g.p.lamp(0xfff4e6), q, [(0.0, 0.0); 4], s.dir(n));
    let dir = s.dir((0.0, -0.8, -0.6)).normalize();
    g.p.lights.push(Light { kind: LightKind::Lamp, pos: f.v(c.0, c.1 - 0.3, c.2 - 0.3), dir, color: 0xfff0dc, power: 1.0 });
    // the bulkhead over the door
    let (x, z, y) = (DOOR.0, WZ.0 - 0.108, DOOR.2 + 0.96);
    let q = [f.v(x + 0.115, y - 0.075, z), f.v(x - 0.115, y - 0.075, z), f.v(x - 0.115, y + 0.075, z), f.v(x + 0.115, y + 0.075, z)];
    quad_facing(g.p.lamp(0xffd9a0), q, [(0.0, 0.0); 4], s.dir((0.0, 0.0, -1.0)));
    g.p.lights.push(Light { kind: LightKind::Lamp, pos: f.v(x, y - 0.2, z - 0.4), dir: v3(0.0, -1.0, 0.0), color: 0xffd09a, power: 0.45 });
}

/// The yellow paint on the forecourt: a hatched box in front of the gates (keep clear) and a
/// single line along the front of the forecourt (no parking).
fn lines(g: &mut Gen, f: &F) {
    let up = v3(0.0, 1.0, 0.0);
    let l = g.lift;
    let y = |g: &Gen, x: f32, z: f32| g.gy(f, x, z) + PAVE_Y + 0.012 - l;
    let paint = |g: &mut Gen, q: [(f32, f32); 4]| {
        let w = q.map(|(x, z)| f.v(x, y(g, x, z), z));
        quad_facing(g.p.col(YELLOW), w, [(0.0, 0.0); 4], up);
    };
    let (x0, x1, z0, z1) = (-AR - 0.4, AR + 0.4, -31.7, GF - 0.1);
    let b = 0.1;
    paint(g, [(x0, z0), (x1, z0), (x1, z0 + b), (x0, z0 + b)]);
    paint(g, [(x0, z1 - b), (x1, z1 - b), (x1, z1), (x0, z1)]);
    paint(g, [(x0, z0), (x0 + b, z0), (x0 + b, z1), (x0, z1)]);
    paint(g, [(x1 - b, z0), (x1, z0), (x1, z1), (x1 - b, z1)]);
    // the hatching: stripes at 45 degrees, each from the front line to the back
    let d = z1 - z0 - 2.0 * b;
    let mut x = x0 + b + 0.25;
    while x + d < x1 - b - 0.05 {
        paint(g, [(x, z0 + b), (x + 0.12, z0 + b), (x + 0.12 + d, z1 - b), (x + d, z1 - b)]);
        x += 0.55;
    }
    // the no-parking line along the forecourt's front, either side of the box
    for (a, c) in [(-16.0, x0 - 0.3), (x1 + 0.3, 16.0)] {
        paint(g, [(a, -31.85), (c, -31.85), (c, -31.75), (a, -31.75)]);
    }
}
