//! Beck Lane Ground, the home of Skelby Town AFC (`docs/STADIUM.md`): a new all-seater ground of
//! the mid-nineties on the works land between Beckfoot Road and Skel Beck, after the grounds of
//! that time built on old dock and works land by a river. Four single-tier stands of red seats
//! round a striped pitch, each under a cantilever roof of silver profiled sheeting carried on
//! white steel trusses that stand up over it, the floodlights along the roofs' front edges (no
//! pylons); glazed stair towers in the open corners; silver-grey cladding over a blockwork plinth
//! with a red band near the top. The main stand faces the road with the entrance block (reception
//! glazing, the club's name and crest), the ticket office, the players' entrance and the club
//! shop; turnstile blocks with numbered gates along its front and on the outer faces of the end
//! stands (the away end towards the car park); programme huts at the front corners; a walk along
//! the back by the beck. The car park beside it (`car_park`, an `area carpark` of `network.txt`)
//! has its bays and coach bays marked out, lamp columns, and the burger vans.
//!
//! The builder works in the site's frame (`graph::build_site`): origin at the middle of the
//! square, the front at local z = -`HALF` towards Beckfoot Road. The stands are built on one
//! level, the land at the main entrance (`level`); the site falls about 10 m to the beck, so their
//! walls go down to `DEEP` on a blockwork plinth. The turnstiles, the huts and the back doors stand
//! on the land where they are (`on_land`).
use super::*;

/// Half the side of the ground's square site (`roads::layout::site_half`).
pub(crate) const HALF: f32 = 52.0;
/// The pitch: half its length (along local x), half its width, and the z of its middle.
const PITCH: (f32, f32, f32) = (36.0, 23.0, -1.0);
/// Red, white and the club's navy, and the silver and greys of the steel.
const RED: u32 = 0xb0141c;
const WHITE: u32 = 0xeeeeea;
const NAVY: u32 = 0x1d2f6a;
const GOLD: u32 = 0xe0b020;
const STEEL: u32 = 0xdfe3e6;
const SOFFIT: u32 = 0xb9bec2;
const SILVER: u32 = 0xa9aeb2;
const DARK: u32 = 0x1b1d20;
/// How far down the walls go below the ground's level: the site falls about 10 m from Beckfoot
/// Road to the beck, so the stands stand on a blockwork plinth that is tallest by the water.
const DEEP: f32 = -13.0;
/// The rake of the seating: metres up for each metre back (a row 0.8 m deep rises 0.36 m).
const RAKE: f32 = 0.45;
/// The height of the front of the seating over the pitch, behind the pitch-side wall.
const FRONT_Y: f32 = 1.2;

/// One stand: which way its back is from the pitch (a unit vector in the site's frame), how far
/// its seats' front is from the pitch's middle, half its length, the depth of its seats, where
/// its back wall is (from the front of its seats), its roof's height at the back and at the
/// front edge, and what else it has.
struct Stand {
    d: (f32, f32),
    front: f32,
    half: f32,
    seat: f32,
    back: f32,
    yb: f32,
    yf: f32,
    main: bool,
    words: &'static str,
}

/// The main stand along the road, the stand along the beck opposite it (the club's name in white
/// seats across it, to be read from the main stand and the air), and the two ends (the west,
/// the home end, towards Beck Lane; the east, the away end, towards the car park).
const STANDS: [Stand; 4] = [
    Stand { d: (0.0, -1.0), front: 27.0, half: 40.0, seat: 14.0, back: 18.0, yb: 17.0, yf: 18.2, main: true, words: "" },
    Stand { d: (0.0, 1.0), front: 27.0, half: 40.0, seat: 14.0, back: 16.0, yb: 14.5, yf: 15.6, main: false, words: "SKELBY" },
    Stand { d: (1.0, 0.0), front: 40.0, half: 27.0, seat: 8.0, back: 9.0, yb: 11.0, yf: 12.0, main: false, words: "" },
    Stand { d: (-1.0, 0.0), front: 40.0, half: 27.0, seat: 8.0, back: 9.0, yb: 11.0, yf: 12.0, main: false, words: "TOWN" },
];

/// The frame of a stand: local z away from the pitch (its seats' front at z = 0, its back wall
/// at `back`), local x along it; so its front (-z) looks at the pitch.
fn stand_frame(c: &F, s: &Stand) -> F {
    let o = c.p(s.d.0 * s.front, PITCH.2 + s.d.1 * s.front);
    let (a, b) = (c.p(s.d.0, s.d.1), c.p(0.0, 0.0));
    let w = (a.0 - b.0, a.1 - b.1);
    F::free(o.0, o.1, w.1, -w.0)
}

/// The height of the seating's surface `z` back from its front.
fn rake_y(z: f32) -> f32 {
    FRONT_Y + z * RAKE
}

/// The height of a stand's roof (its top sheet) at `z`, from its back to its front edge.
fn roof_y(s: &Stand, z: f32) -> f32 {
    let (zb, zf) = (s.back + 0.6, -1.5);
    s.yb + (s.yf - s.yb) * (zb - z) / (zb - zf)
}

/// The club's crest, a pixel a row: a red shield with a white border, the gold star over a white
/// coble under sail, the beck's blue waves under her.
const CREST: [&str; 15] = [
    "WWWWWWWWWWW",
    "WRRRRYRRRRW",
    "WRRRYYYRRRW",
    "WRRRRWRRRRW",
    "WRRRRWWRRRW",
    "WRRRRWWWRRW",
    "WRRRRWWWWRW",
    "WRRRRWRRRRW",
    "WRWWWWWWWRW",
    "WRRWWWWWRRW",
    ".WBBBBBBBW.",
    "..WBWBWBW..",
    "...WWWWW...",
    "....WWW....",
    ".....W.....",
];

impl Gen {
    /// A quad in frame `f` (local points, y over the lift) wound to face `want` (a local
    /// direction), from the palette (`hex`) or textured (`t`, with these UVs).
    fn st_quad(&mut self, f: &F, mat: Result<usize, u32>, q: [(f32, f32, f32); 4], uv: [(f32, f32); 4], want: (f32, f32, f32)) {
        let p = q.map(|k| f.v(k.0, k.1, k.2));
        let (o, w) = (f.p(0.0, 0.0), f.p(want.0, want.2));
        let wn = v3(w.0 - o.0, want.1, w.1 - o.1);
        let n = (p[1] - p[0]).cross(&(p[2] - p[0]));
        let (p, uv) = if n.dot(&wn) < 0.0 { ([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]]) } else { (p, uv) };
        let g = match mat {
            Ok(t) => self.p.tex(t),
            Err(hex) => self.p.col(hex),
        };
        g.quad(p, uv);
    }

    /// A steel member from local point `a` to `b` in frame `f`, `w` thick.
    fn strut(&mut self, f: &F, hex: u32, a: (f32, f32, f32), b: (f32, f32, f32), w: f32) {
        let (pa, pb) = (f.v(a.0, a.1, a.2), f.v(b.0, b.1, b.2));
        let d = pb - pa;
        let l = d.norm();
        if l < 1e-3 {
            return;
        }
        let x = d / l;
        let up = if x.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 1.0, 0.0) };
        let z = x.cross(&up).normalize();
        let y = z.cross(&x);
        let m = (pa + pb) * 0.5;
        let mat = Matrix4::new(x.x, y.x, z.x, m.x, x.y, y.y, z.y, m.y, x.z, y.z, z.z, m.z, 0.0, 0.0, 0.0, 1.0);
        self.p.col(hex).cuboid_m(&mat, v3(l, w, w), (1.0, 1.0, 1.0));
    }

    /// A glossy box (glass) in a frame at any angle.
    fn gbox(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
        self.p.gloss(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
    }

    /// Solid in pieces no longer than 16 m along x, so that no one collider reaches far out of
    /// the tile that keeps it (`graph::keep_own`).
    fn coll_run(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32) {
        let n = ((x1 - x0) / 16.0).ceil().max(1.0) as usize;
        for k in 0..n {
            let (a, b) = (x0 + (x1 - x0) * k as f32 / n as f32, x0 + (x1 - x0) * (k + 1) as f32 / n as f32);
            self.coll(f, a, z0, b, z1, h, true);
        }
    }

    /// The crest on a plane at local `z` of `f` facing its front, `px` metres to the pixel, its
    /// top at `top`, centred on `xc`.
    fn crest(&mut self, f: &F, xc: f32, top: f32, z: f32, px: f32) {
        let w = CREST[0].len() as f32 * px;
        for (r, row) in CREST.iter().enumerate() {
            for (k, ch) in row.chars().enumerate() {
                let hex = match ch {
                    'W' => WHITE,
                    'R' => RED,
                    'B' => NAVY,
                    'Y' => GOLD,
                    _ => continue,
                };
                // (read from the front: local +x is the viewer's left)
                let (xa, xb) = (xc + w / 2.0 - k as f32 * px, xc + w / 2.0 - (k + 1) as f32 * px);
                let (ya, yb) = (top - (r + 1) as f32 * px, top - r as f32 * px);
                self.p.col(hex).quad2([f.v(xa, ya, z), f.v(xb, ya, z), f.v(xb, yb, z), f.v(xa, yb, z)], [(0.0, 0.0); 4]);
            }
        }
    }
}

/// The ground's level: the land at the middle of the main stand's front on Beckfoot Road, where
/// the doors are (the site falls away from the road to the beck, and the pitch's end of it is
/// well under this).
fn level(c: &F) -> f32 {
    let (x, z) = c.p(0.0, PITCH.2 - 27.0 - 18.0);
    ground_y(x, z)
}

/// Runs `f` with y = 0 on the land at local (`x`, `z`) of `c`: for the things that stand on the
/// forecourt and round the ends, which fall with the land.
fn on_land(g: &mut Gen, c: &F, x: f32, z: f32, f: impl FnOnce(&mut Gen)) {
    let (wx, wz) = c.p(x, z);
    g.lifted(ground_y(wx, wz), f);
}

/// Beck Lane Ground on its site (`places::build`, `Kind::Football`).
pub(super) fn build(g: &mut Gen, c: &F) {
    let base = level(c);
    g.lifted(base, |g| {
        pitch(g, c);
        for s in &STANDS {
            stand(g, c, s);
        }
        corners(g, c);
        frontage(g, c);
        ends(g, c);
        back_walk(g, c);
    });
}

/// The pitch, mown in stripes across it, marked out, with its goals, the dugouts in front of the
/// main stand and the advertising boards round it.
fn pitch(g: &mut Gen, c: &F) {
    let (hl, hw, zc) = PITCH;
    // the turf right out to the stands' walls, in the pitch's own frame so the stripes run across it
    let (x0, x1, z0, z1) = (-40.2, 40.2, zc - 27.2, zc + 27.2);
    let (tu, tv) = tile_m(T_PITCH);
    let n = 8;
    for i in 0..n {
        let (xa, xb) = (x0 + (x1 - x0) * i as f32 / n as f32, x0 + (x1 - x0) * (i + 1) as f32 / n as f32);
        // (the stripes from the halfway line, so it is mown the same both ends)
        g.st_quad(c, Ok(T_PITCH), [(xa, 0.2, z0), (xb, 0.2, z0), (xb, 0.2, z1), (xa, 0.2, z1)], [((xa + 6.0) / tu, z0 / tv), ((xb + 6.0) / tu, z0 / tv), ((xb + 6.0) / tu, z1 / tv), ((xa + 6.0) / tu, z1 / tv)], (0.0, 1.0, 0.0));
    }
    // the ground under the turf, down into the land where it is lower
    g.cbox(c, 0x5a5650, x0, z0, x1, z1, DEEP, 0.15);
    // the markings
    let (w, y0, y1, line) = (0.12, 0.2, 0.225, 0xf2f2ec);
    let l = |g: &mut Gen, a: (f32, f32), b: (f32, f32)| {
        g.cbox(c, line, a.0.min(b.0) - w / 2.0, a.1.min(b.1) - w / 2.0, a.0.max(b.0) + w / 2.0, a.1.max(b.1) + w / 2.0, y0, y1);
    };
    l(g, (-hl, zc - hw), (hl, zc - hw));
    l(g, (-hl, zc + hw), (hl, zc + hw));
    l(g, (-hl, zc - hw), (-hl, zc + hw));
    l(g, (hl, zc - hw), (hl, zc + hw));
    l(g, (0.0, zc - hw), (0.0, zc + hw));
    for s in [-1.0f32, 1.0] {
        // the penalty area, the six-yard box, the spot
        let (pa, pd, sa, sd) = (13.0, 11.5, 6.0, 3.8);
        l(g, (s * hl, zc - pa), (s * (hl - pd), zc - pa));
        l(g, (s * hl, zc + pa), (s * (hl - pd), zc + pa));
        l(g, (s * (hl - pd), zc - pa), (s * (hl - pd), zc + pa));
        l(g, (s * hl, zc - sa), (s * (hl - sd), zc - sa));
        l(g, (s * hl, zc + sa), (s * (hl - sd), zc + sa));
        l(g, (s * (hl - sd), zc - sa), (s * (hl - sd), zc + sa));
        let px = s * (hl - 8.0);
        g.cbox(c, line, px - 0.15, zc - 0.15, px + 0.15, zc + 0.15, y0, y1);
        // the arc outside the penalty area
        for k in 0..6 {
            let (a, b) = (-0.9 + k as f32 * 0.3, -0.9 + (k + 1) as f32 * 0.3);
            let p = |t: f32| (px - s * t.cos() * 6.4, zc + t.sin() * 6.4);
            let (pa_, pb_) = (p(a), p(b));
            if (pa_.0 - s * (hl - pd)) * s < 0.0 && (pb_.0 - s * (hl - pd)) * s < 0.0 {
                g.strut(c, line, (pa_.0, 0.215, pa_.1), (pb_.0, 0.215, pb_.1), w);
            }
        }
        // the goal: posts, bar and the net's frame back to the stand
        let gx = s * hl;
        for e in [-1.0f32, 1.0] {
            let z = zc + e * 3.3;
            g.cbox(c, WHITE, gx - 0.06, z - 0.06, gx + 0.06, z + 0.06, 0.12, 2.44);
            g.strut(c, 0xd8d8d2, (gx, 2.4, z), (gx + s * 1.6, 1.2, z), 0.04);
            g.strut(c, 0xd8d8d2, (gx + s * 1.6, 1.2, z), (gx + s * 1.8, 0.14, z), 0.04);
        }
        g.cbox(c, WHITE, gx - 0.06, zc - 3.36, gx + 0.06, zc + 3.36, 2.32, 2.44);
        g.strut(c, 0xd8d8d2, (gx + s * 1.8, 0.15, zc - 3.3), (gx + s * 1.8, 0.15, zc + 3.3), 0.04);
        // the corner flags
        for e in [-1.0f32, 1.0] {
            let z = zc + e * hw;
            g.cbox(c, 0xe8d84a, s * hl - 0.02, z - 0.02, s * hl + 0.02, z + 0.02, 0.12, 1.6);
            g.cbox(c, RED, s * hl - 0.02, z, s * hl + 0.02, z + 0.4 * e.signum(), 1.3, 1.6);
        }
    }
    for k in 0..24 {
        let (a, b) = (k as f32 / 24.0 * TAU, (k + 1) as f32 / 24.0 * TAU);
        g.strut(c, line, (a.cos() * 6.4, 0.215, zc + a.sin() * 6.4), (b.cos() * 6.4, 0.215, zc + b.sin() * 6.4), w);
    }
    g.cbox(c, line, -0.15, zc - 0.15, 0.15, zc + 0.15, y0, y1);
    // the dugouts in front of the main stand, either side of halfway: a shelter of grey sheet
    // and a smoked perspex roof, a red bench inside
    for s in [-1.0f32, 1.0] {
        let (xa, xb, zf, zb) = (s * 5.0, s * 11.0, zc - 25.2, zc - 26.7);
        let (xa, xb) = (xa.min(xb), xa.max(xb));
        g.cbox(c, 0x8d949a, xa, zb - 0.1, xb, zb, 0.12, 2.1);
        g.cbox(c, 0x8d949a, xa, zb, xa + 0.1, zf, 0.12, 2.1);
        g.cbox(c, 0x8d949a, xb - 0.1, zb, xb, zf, 0.12, 2.1);
        g.gbox(c, 0x5a6a74, xa, zb, xb, zf, 2.05, 2.15);
        g.cbox(c, RED, xa + 0.2, zb + 0.05, xb - 0.2, zb + 0.55, 0.12, 0.6);
        g.cbox(c, NAVY, xa + 0.2, zb, xb - 0.2, zb + 0.1, 0.6, 1.0);
    }
    // the advertising boards round the pitch, for the town's own firms
    let ads: [(&str, u32, u32); 8] = [
        ("SKELBY GAZETTE", 0xf2efe2, 0x14244e),
        ("SAVEMORE", 0xc8281e, 0xf2efe2),
        ("KWIK VALU", 0xf2d23c, 0x1c1c1e),
        ("STAITHE FISHERIES", 0x2f5fa8, 0xf2efe2),
        ("HARTWELLS SCRAP", 0x2a6a44, 0xf2efe2),
        ("THE SHIP LAUNCH", 0x1c1c1e, 0xf2d23c),
        ("BECKFOOT WORKS", 0xf2efe2, 0xc8281e),
        ("SKELBY TOWN AFC", RED, WHITE),
    ];
    let board = |g: &mut Gen, f: &F, x: f32, k: usize| {
        let (text, back, ink) = ads[k % ads.len()];
        g.cbox(f, back, x - 2.95, -0.06, x + 2.95, 0.06, 0.12, 1.0);
        g.sign(f, text, x, 0.36, -0.07, 0.045, ink);
    };
    for (side, n) in [((0.0f32, -1.0f32), 12usize), ((0.0, 1.0), 12), ((1.0, 0.0), 7), ((-1.0, 0.0), 7)] {
        let st = Stand { d: side, front: if side.0 == 0.0 { hw + 1.9 } else { hl + 1.9 }, half: 0.0, seat: 0.0, back: 0.0, yb: 0.0, yf: 0.0, main: false, words: "" };
        let f = stand_frame(c, &st);
        for k in 0..n {
            // (the main stand's side leaves the halfway line and the dugouts clear)
            let x = (k as f32 - (n as f32 - 1.0) / 2.0) * 6.0;
            if side == (0.0, -1.0) && x.abs() < 12.0 {
                continue;
            }
            board(g, &f, x, k + (side.0 * 3.0 + side.1 * 5.0 + 8.0) as usize);
        }
    }
}

/// One stand: the pitch-side wall, the rake of red seats with its gangways and vomitories, the
/// closed ends, the back wall's cladding outside, the roof with its trusses and floodlights.
fn stand(g: &mut Gen, c: &F, s: &Stand) {
    let f = stand_frame(c, s);
    let (l, top) = (s.half, rake_y(s.seat));
    // the pitch-side wall, white with a red cope
    g.cbox(&f, WHITE, -l, -0.3, l, 0.0, -0.5, FRONT_Y + 0.1);
    g.cbox(&f, RED, -l, -0.34, l, 0.02, FRONT_Y + 0.1, FRONT_Y + 0.22);
    // the seats
    let (tu, tv) = tile_m(T_SEATS);
    let n = ((2.0 * l) / 10.0).ceil() as usize;
    for i in 0..n {
        let (xa, xb) = (-l + 2.0 * l * i as f32 / n as f32, -l + 2.0 * l * (i + 1) as f32 / n as f32);
        g.st_quad(&f, Ok(T_SEATS), [(xa, FRONT_Y, 0.0), (xb, FRONT_Y, 0.0), (xb, top, s.seat), (xa, top, s.seat)], [(xa / tu, 0.0), (xb / tu, 0.0), (xb / tu, s.seat / tv), (xa / tu, s.seat / tv)], (0.0, 1.0, -RAKE));
    }
    // gangways up the rake every 12 m or so, and the vomitories half way up between them
    let gw = ((2.0 * l) / 12.0).round().max(2.0) as usize;
    for k in 1..gw {
        let x = -l + 2.0 * l * k as f32 / gw as f32;
        g.st_quad(&f, Err(0x8c8a84), [(x - 0.5, FRONT_Y + 0.04, 0.0), (x + 0.5, FRONT_Y + 0.04, 0.0), (x + 0.5, top + 0.04, s.seat), (x - 0.5, top + 0.04, s.seat)], [(0.0, 0.0); 4], (0.0, 1.0, -RAKE));
    }
    if s.seat > 10.0 {
        for k in 0..gw {
            let x = -l + 2.0 * l * (k as f32 + 0.5) / gw as f32;
            let (za, zb) = (s.seat * 0.45, s.seat * 0.45 + 2.0);
            g.cbox(&f, DARK, x - 1.1, za, x + 1.1, zb, rake_y(za) - 1.6, rake_y(za) + 0.06);
            g.cbox(&f, 0xd8d8d2, x - 1.3, za - 0.1, x + 1.3, za, rake_y(za) - 0.2, rake_y(za) + 0.5);
        }
    }
    // words in white seats across the rake, to be read from across the pitch and from the air
    if !s.words.is_empty() {
        let px = 0.8;
        let chars = s.words.chars().count() as f32;
        let mut x = chars * 6.0 * px / 2.0;
        let z0 = s.seat * 0.5 - 3.5 * px;
        for ch in s.words.chars() {
            if let Some(rows) = crate::tex::glyph_rows(ch) {
                for (r, bits) in rows.iter().enumerate() {
                    for col in 0..5 {
                        if bits & (0x10 >> col) == 0 {
                            continue;
                        }
                        let (xa, xb) = (x - col as f32 * px, x - (col + 1) as f32 * px);
                        let (za, zb) = (z0 + (6 - r) as f32 * px, z0 + (7 - r) as f32 * px);
                        g.st_quad(&f, Err(0xe8e6e0), [(xa, rake_y(za) + 0.03, za), (xb, rake_y(za) + 0.03, za), (xb, rake_y(zb) + 0.03, zb), (xa, rake_y(zb) + 0.03, zb)], [(0.0, 0.0); 4], (0.0, 1.0, -RAKE));
                    }
                }
            }
            x -= 6.0 * px;
        }
    }
    // behind the top of the seats: the executive boxes along the main stand, a walkway and the
    // inside of the back wall in the others
    if s.main {
        g.cbox(&f, 0x9a9890, -l, s.seat, l, s.back - 0.3, DEEP, top);
        g.gbox(&f, 0x3a4a56, -l, s.seat - 0.05, l, s.seat + 0.05, top, top + 2.8);
        for k in 0..=((2.0 * l / 4.0) as usize) {
            let x = -l + k as f32 * 4.0;
            g.cbox(&f, 0x2c3034, x - 0.08, s.seat - 0.1, x + 0.08, s.seat + 0.1, top, top + 2.8);
        }
        g.cbox(&f, WHITE, -l, s.seat - 0.15, l, s.seat + 0.2, top + 2.8, top + 3.4);
        g.st_quad(&f, Ok(T_CLAD), [(-l, top + 3.4, s.seat), (l, top + 3.4, s.seat), (l, roof_y(s, s.seat) - 0.8, s.seat), (-l, roof_y(s, s.seat) - 0.8, s.seat)], [(-l / 2.0, 0.0), (l / 2.0, 0.0), (l / 2.0, 3.0), (-l / 2.0, 3.0)], (0.0, 0.0, -1.0));
    } else {
        g.cbox(&f, 0x9a9890, -l, s.seat, l, s.back - 0.3, DEEP, top);
        g.st_quad(&f, Ok(T_CLAD), [(-l, top, s.back - 0.2), (l, top, s.back - 0.2), (l, s.yb - 0.8, s.back - 0.2), (-l, s.yb - 0.8, s.back - 0.2)], [(-l / 2.0, 0.0), (l / 2.0, 0.0), (l / 2.0, 3.0), (-l / 2.0, 3.0)], (0.0, 0.0, -1.0));
        // a crush rail along the walkway
        g.cbox(&f, STEEL, -l, s.seat + 0.1, l, s.seat + 0.16, top + 0.95, top + 1.05);
    }
    // the ends: concrete under the rake, cladding over the top walkway up to the roof
    for e in [-1.0f32, 1.0] {
        let x = e * l;
        let concrete = Err(SILVER);
        g.st_quad(&f, concrete, [(x, DEEP, 0.0), (x, DEEP, s.back), (x, top, s.back), (x, top, s.seat)], [(0.0, 0.0); 4], (e, 0.0, 0.0));
        g.st_quad(&f, concrete, [(x, DEEP, 0.0), (x, top, s.seat), (x, FRONT_Y, 0.0), (x, FRONT_Y, 0.0)], [(0.0, 0.0); 4], (e, 0.0, 0.0));
        g.st_quad(&f, Ok(T_CLAD), [(x, top, s.seat), (x, top, s.back), (x, s.yb - 0.8, s.back), (x, roof_y(s, s.seat) - 0.8, s.seat)], [(s.seat / 2.0, top / 2.0), (s.back / 2.0, top / 2.0), (s.back / 2.0, s.yb / 2.0), (s.seat / 2.0, s.yb / 2.0)], (e, 0.0, 0.0));
    }
    // the back wall outside: a blockwork plinth, silver cladding over it to the roof, a red band
    // near the top under a white cope, and the stair cores standing out of it
    g.wall(&f, T_BLOCK, (-l, s.back), (l, s.back), DEEP, 3.0);
    g.wall(&f, T_CLAD, (-l, s.back), (l, s.back), 3.0, s.yb);
    g.cbox(&f, RED, -l, s.back, l, s.back + 0.2, s.yb - 2.4, s.yb - 1.6);
    g.cbox(&f, WHITE, -l - 0.6, s.back - 0.2, l + 0.6, s.back + 0.8, s.yb - 0.2, s.yb + 0.3);
    let cores: &[f32] = if s.main { &[] } else if s.half > 30.0 { &[-0.5, 0.0, 0.5] } else { &[0.0] };
    for k in cores {
        let x = k * l;
        g.cbox(&f, 0xc4c8cb, x - 1.8, s.back, x + 1.8, s.back + 1.4, DEEP, s.yb - 0.9);
        g.gbox(&f, 0x4a5c68, x - 0.5, s.back + 1.38, x + 0.5, s.back + 1.45, 1.0, s.yb - 2.6);
    }
    // doors out of the back at the level of the land there: exits and the stores' shutters
    if !s.main {
        for k in [-0.75f32, -0.25, 0.25, 0.75] {
            let x = k * l + 2.6;
            let wide = k.abs() > 0.5;
            on_land(g, &f, x, s.back, |g| {
                let w = if wide { 1.8 } else { 0.9 };
                g.cbox(&f, 0x6a6e72, x - w - 0.12, s.back, x + w + 0.12, s.back + 0.08, -0.3, 2.75);
                g.cbox(&f, if wide { 0x8a9096 } else { NAVY }, x - w, s.back, x + w, s.back + 0.12, -0.3, 2.6);
            });
        }
    }
    g.coll_run(&f, -l, -0.3, l, s.back + 0.2, s.yb);
    roof(g, &f, s);
}

/// A stand's roof: the top sheet of profiled steel from the back wall out over the seats, the
/// soffit under it, the white fascia with a red band along its front edge and the floodlights
/// under it, and the cantilever trusses standing up over it, a white steel mast at the back of
/// each with its top chord running down to the front edge and its braces.
fn roof(g: &mut Gen, f: &F, s: &Stand) {
    let l = s.half + 0.8;
    let (zb, zf) = (s.back + 0.6, -1.5);
    let (yb, yf) = (roof_y(s, zb), roof_y(s, zf));
    let (tu, tv) = tile_m(T_CLAD);
    g.st_quad(f, Ok(T_CLAD), [(-l, yb, zb), (l, yb, zb), (l, yf, zf), (-l, yf, zf)], [(-l / tu, zb / tv), (l / tu, zb / tv), (l / tu, zf / tv), (-l / tu, zf / tv)], (0.0, 1.0, 0.0));
    g.st_quad(f, Err(SOFFIT), [(-l, yb - 0.8, zb), (l, yb - 0.8, zb), (l, yf - 0.8, zf), (-l, yf - 0.8, zf)], [(0.0, 0.0); 4], (0.0, -1.0, 0.0));
    // the edges: the fascia along the front, a white flashing down the sides and the back
    g.cbox(f, WHITE, -l, zf - 0.25, l, zf, yf - 1.7, yf + 0.25);
    g.cbox(f, RED, -l, zf - 0.3, l, zf - 0.2, yf - 1.25, yf - 0.85);
    for e in [-1.0f32, 1.0] {
        g.strut(f, WHITE, (e * l, yb - 0.3, zb), (e * l, yf - 0.3, zf), 0.9);
    }
    g.cbox(f, WHITE, -l, zb - 0.1, l, zb + 0.2, yb - 0.9, yb + 0.2);
    // the floodlights in a line under the fascia, aimed down at the pitch, and the lights they
    // throw (a few for the whole line)
    let n = ((2.0 * l) / 5.0).round() as usize;
    let aim = |g: &mut Gen, x: f32| -> Matrix4<f32> {
        let m = f.mat(x, yf + 0.75, zf + 0.15);
        let _ = g;
        m * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.6).to_homogeneous()
    };
    for k in 0..n {
        let x = -l + (k as f32 + 0.5) * 2.0 * l / n as f32;
        let m = aim(g, x);
        g.p.col(0x3c4044).cuboid_m(&(m * tr(0.0, 0.0, 0.1)), v3(1.4, 0.7, 0.22), (1.0, 1.0, 1.0));
        g.p.lamp(0xfff4dc).cuboid_m(&(m * tr(0.0, 0.0, -0.04)), v3(1.2, 0.55, 0.08), (1.0, 1.0, 1.0));
        g.strut(f, 0x3c4044, (x, yf + 0.2, zf + 0.3), (x, yf + 0.55, zf + 0.25), 0.12);
    }
    let lights = if s.half > 30.0 { 3 } else { 2 };
    for k in 0..lights {
        let x = -s.half + (k as f32 + 0.5) * 2.0 * s.half / lights as f32;
        let pos = f.v(x, yf + 0.5, zf);
        let to = f.v(x * 0.6, 0.0, -14.0 - s.seat * 0.2);
        let dir = (to - pos).normalize();
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos, dir, color: 0xf4f6ff, power: 3.0 });
    }
    // the trusses
    let bays = ((2.0 * s.half) / 10.0).round().max(2.0) as usize;
    let mast = s.yb + 4.5 + s.seat * 0.12;
    for k in 0..=bays {
        let x = -s.half + 2.0 * s.half * k as f32 / bays as f32;
        let (zm, zt) = (zb - 0.3, zf + 0.6);
        let foot = (x, s.yb - 1.5, zm);
        let head = (x, mast, zm);
        let tip = (x, roof_y(s, zt) + 0.35, zt);
        g.strut(f, STEEL, foot, head, 0.45);
        g.strut(f, STEEL, head, tip, 0.32);
        // the bottom chord on the roof, and the braces between in a W
        let on_roof = |t: f32| {
            let z = zm + (zt - zm) * t;
            (x, roof_y(s, z) + 0.3, z)
        };
        let on_chord = |t: f32| (x, mast + (tip.1 - mast) * t, zm + (zt - zm) * t);
        g.strut(f, STEEL, on_roof(0.0), on_roof(1.0), 0.22);
        let panels = 5;
        for p in 0..panels {
            let (t0, t1) = (p as f32 / panels as f32, (p + 1) as f32 / panels as f32);
            if p % 2 == 0 {
                g.strut(f, STEEL, on_chord(t0), on_roof(t1), 0.16);
            } else {
                g.strut(f, STEEL, on_roof(t0), on_chord(t1), 0.16);
            }
            g.strut(f, STEEL, on_chord(t1), on_roof(t1), 0.14);
        }
    }
    // a tie along the masts' heads
    g.strut(f, STEEL, (-s.half, mast, zb - 0.3), (s.half, mast, zb - 0.3), 0.25);
}

/// The open corners between the stands, each with a glazed stair tower.
fn corners(g: &mut Gen, c: &F) {
    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (x, z) = (sx * 44.5, if sz < 0.0 { -37.0 } else { 34.0 });
        let (wx, wz) = c.p(x, z);
        let h = 13.0;
        g.p.gloss(0x4f6472).prism(&tr(wx, DEEP, wz), 4.0, 4.0, h - DEEP, 8, false);
        g.p.col(SILVER).prism(&tr(wx, h, wz), 4.3, 4.3, 1.2, 8, true);
        g.p.col(RED).prism(&tr(wx, h - 0.6, wz), 4.15, 4.15, 0.5, 8, false);
        // the mullions
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            let (px, pz) = (wx + a.sin() * 4.0, wz + a.cos() * 4.0);
            g.p.col(0x2c3034).cuboid(v3(px, (h + DEEP) / 2.0, pz), v3(0.16, h - DEEP, 0.16));
        }
        g.c.colliders.push(Collider { min_x: wx - 3.6, max_x: wx + 3.6, min_z: wz - 3.6, max_z: wz + 3.6, h: h + 1.2, los: true });
        // the wall across the gap, between the stands' backs
        let (x0, x1) = (sx * 40.0, sx * 49.0);
        let zw = if sz < 0.0 { -28.0 - 0.0 } else { 26.0 };
        g.cbox(c, 0x9a9890, x0.min(x1), zw - 0.2, x0.max(x1), zw + 0.2, DEEP, 3.2);
        g.cbox(c, RED, x0.min(x1), zw - 0.25, x0.max(x1), zw + 0.25, 3.2, 3.4);
    }
}

/// The front of the main stand on Beckfoot Road: the entrance block in the middle, glazed over
/// three floors under the club's name and crest, its doors under a canopy; "BECK LANE" in big
/// letters on the cladding either side; the ticket office, the players' and officials' door and
/// the club shop; the turnstile blocks either end; the programme huts at the corners.
fn frontage(g: &mut Gen, c: &F) {
    let zw = PITCH.2 - 27.0 - 18.0; // the main stand's back wall
    let zf = zw - 4.0; // the entrance block's glass
    // the entrance block
    g.cbox(c, 0x8a8e92, -11.0, zf, 11.0, zw, DEEP, 0.15);
    g.gbox(c, 0x5d7486, -10.6, zf - 0.05, 10.6, zf + 0.05, 0.15, 9.5);
    for k in 0..=12 {
        let x = -10.6 + k as f32 * 21.2 / 12.0;
        g.cbox(c, 0x2c3034, x - 0.07, zf - 0.12, x + 0.07, zf + 0.02, 0.15, 9.5);
    }
    for y in [3.2f32, 6.4] {
        g.cbox(c, 0x2c3034, -10.6, zf - 0.12, 10.6, zf + 0.02, y - 0.1, y + 0.1);
    }
    for e in [-1.0f32, 1.0] {
        g.cbox(c, 0xc4c8cb, e * 11.0 - 0.4, zf - 0.2, e * 11.0 + 0.4, zw, DEEP, 10.8);
    }
    g.cbox(c, WHITE, -11.4, zf - 0.3, 11.4, zw, 9.5, 10.9);
    g.sign(c, "SKELBY TOWN AFC", 0.0, 9.78, zf - 0.32, 0.12, RED);
    // the crest on a raised white panel over the name
    g.cbox(c, WHITE, -2.0, zf - 0.25, 2.0, zf + 0.5, 10.9, 15.6);
    g.crest(c, 0.0, 15.3, zf - 0.27, 0.3);
    // the doors and the canopy over them, RECEPTION on its edge
    g.cbox(c, 0x1e2328, -3.0, zf - 0.15, 3.0, zf - 0.05, 0.15, 2.6);
    g.cbox(c, 0xc0c4c8, -0.04, zf - 0.17, 0.04, zf - 0.05, 0.15, 2.6);
    g.cbox(c, WHITE, -5.0, zf - 1.6, 5.0, zf, 3.0, 3.3);
    g.sign(c, "RECEPTION", 0.0, 3.04, zf - 1.62, 0.03, RED);
    for e in [-1.0f32, 1.0] {
        g.cbox(c, 0xc0c4c8, e * 4.7 - 0.08, zf - 1.45, e * 4.7 + 0.08, zf - 1.29, 0.15, 3.0);
    }
    g.coll(c, -11.4, zf - 0.3, 11.4, zw, 10.9, true);
    g.coll(c, -2.0, zf - 0.25, 2.0, zf + 0.5, 15.6, true);
    // the ground's name on the cladding either side
    for e in [-1.0f32, 1.0] {
        g.sign(c, "BECK LANE", e * 25.0, 12.6, zw - 0.25, 0.2, RED);
    }
    // the ticket office: three windows under a red board
    g.cbox(c, RED, -21.0, zw - 0.12, -14.0, zw, 2.6, 3.2);
    g.sign(c, "TICKET OFFICE", -17.5, 2.73, zw - 0.14, 0.05, WHITE);
    for k in 0..3 {
        let x = -20.0 + k as f32 * 2.2;
        g.cbox(c, WHITE, x - 0.75, zw - 0.1, x + 0.75, zw, 0.95, 2.35);
        g.gbox(c, 0x3a4a56, x - 0.6, zw - 0.14, x + 0.6, zw - 0.08, 1.05, 2.25);
        g.cbox(c, 0x8a8e92, x - 0.8, zw - 0.5, x + 0.8, zw, 0.9, 1.0);
    }
    // the players' and officials' entrance, its own little canopy
    g.cbox(c, 0x1e2328, 14.4, zw - 0.1, 16.6, zw, 0.0, 2.4);
    g.cbox(c, NAVY, 13.6, zw - 1.6, 17.4, zw, 2.6, 2.85);
    g.sign(c, "PLAYERS AND OFFICIALS", 15.5, 2.64, zw - 1.62, 0.026, WHITE);
    // the club shop's window
    g.cbox(c, RED, 20.5, zw - 0.12, 27.5, zw, 2.6, 3.2);
    g.sign(c, "CLUB SHOP", 24.0, 2.73, zw - 0.14, 0.05, WHITE);
    g.gbox(c, 0x5d7486, 21.0, zw - 0.1, 27.0, zw - 0.04, 0.4, 2.4);
    g.cbox(c, 0x1e2328, 21.2, zw - 0.12, 22.4, zw - 0.06, 0.0, 2.3);
    // the turnstile blocks along the front: gates 1 to 10 west, 11 to 16 east
    turnstiles(g, c, (-38.5, zw), 10, 1, None);
    turnstiles(g, c, (29.5, zw), 6, 11, None);
    // the programme huts at the front corners
    for e in [-1.0f32, 1.0] {
        let x = e * 46.5;
        let z = -HALF + 2.2;
        on_land(g, c, x, z, |g| programme_hut(g, c, x, z));
    }
}

/// A programme seller's hut: navy, a white roof, its hatch open under PROGRAMMES.
fn programme_hut(g: &mut Gen, c: &F, x: f32, z: f32) {
    g.cbox(c, NAVY, x - 1.3, z - 0.9, x + 1.3, z + 0.9, -0.3, 2.3);
    g.cbox(c, WHITE, x - 1.45, z - 1.05, x + 1.45, z + 1.05, 2.3, 2.5);
    g.cbox(c, DARK, x - 0.8, z - 0.95, x + 0.8, z - 0.9, 1.0, 1.9);
    g.cbox(c, WHITE, x - 0.9, z - 1.2, x + 0.9, z - 0.92, 0.95, 1.0);
    g.sign(c, "PROGRAMMES", x, 2.02, z - 0.92, 0.026, WHITE);
    g.coll(c, x - 1.3, z - 0.9, x + 1.3, z + 0.9, 2.5, true);
}

/// A row of turnstiles in the frame `f` (whose front looks out from the wall), starting at local
/// `at` (x of its first gate's left, z of the wall behind): a blockwork block standing out of the
/// wall, a dark doorway a gate, a white plate with the gate's number over each, a red band along
/// the top and a sign over the lot.
fn turnstiles(g: &mut Gen, f: &F, at: (f32, f32), n: usize, first: usize, sign: Option<&str>) {
    let (x0, zw) = at;
    let w = 1.4;
    let x1 = x0 + n as f32 * w;
    let zf = zw - 1.6;
    on_land(g, f, (x0 + x1) / 2.0, zf, |g| turnstile_block(g, f, x0, x1, zw, zf, n, first, sign));
}

/// The block of `turnstiles`, on the land in front of it (its y = 0 there).
fn turnstile_block(g: &mut Gen, f: &F, x0: f32, x1: f32, zw: f32, zf: f32, n: usize, first: usize, sign: Option<&str>) {
    let w = 1.4;
    g.boxw(f, T_BLOCK, x0, zf, x1, zw, DEEP, 3.2);
    g.cbox(f, 0x8a8e92, x0, zf, x1, zw, 3.1, 3.25);
    g.cbox(f, RED, x0 - 0.05, zf - 0.08, x1 + 0.05, zf + 0.1, 2.95, 3.3);
    for k in 0..n {
        let x = x0 + (k as f32 + 0.5) * w;
        g.cbox(f, 0x18191b, x - 0.42, zf - 0.04, x + 0.42, zf + 0.02, 0.0, 2.15);
        g.cbox(f, 0x6a6e72, x - 0.48, zf - 0.06, x + 0.48, zf - 0.03, 2.15, 2.22);
        g.cbox(f, WHITE, x - 0.3, zf - 0.07, x + 0.3, zf - 0.03, 2.35, 2.82);
        g.sign(f, &format!("{}", first + k), x, 2.43, zf - 0.08, 0.045, RED);
    }
    if let Some(t) = sign {
        let wd = t.chars().count() as f32 * 0.36 + 0.6;
        let xc = (x0 + x1) / 2.0;
        g.cbox(f, NAVY, xc - wd / 2.0, zf - 0.12, xc + wd / 2.0, zf - 0.08, 3.4, 4.1);
        g.sign(f, t, xc, 3.54, zf - 0.13, 0.06, WHITE);
    }
    g.coll(f, x0, zf, x1, zw, 3.3, true);
}

/// The ends' outer faces: turnstiles on each, the away end's under its sign.
fn ends(g: &mut Gen, c: &F) {
    for (e, first, sign) in [(1.0f32, 17usize, Some("AWAY SUPPORTERS")), (-1.0, 25, None)] {
        // (a frame on the end's outer face, its front looking out of it)
        let (o, out) = (c.p(e * 49.0, PITCH.2), (c.p(e, 0.0).0 - c.p(0.0, 0.0).0, c.p(e, 0.0).1 - c.p(0.0, 0.0).1));
        let f = F::facing(o.0, o.1, [out.0, out.1]);
        turnstiles(g, &f, (-5.6, 0.0), 8, first, sign);
    }
}

/// The walk along the back by the beck: a railing along the site's back edge.
fn back_walk(g: &mut Gen, c: &F) {
    g.railing(c, (-HALF + 0.5, HALF - 0.4), (HALF - 0.5, HALF - 0.4), 1.1, true);
}

/// A catering van at local (`x`, `z`) of `f`, its serving hatch on the -z side under `text`.
fn van(g: &mut Gen, f: &F, x: f32, z: f32, text: &str, body: u32) {
    // a catering van: the box body, its serving hatch open under a flap, the cab
    g.cbox(f, body, x - 2.6, z - 1.1, x + 1.6, z + 1.1, 0.35, 2.7);
    g.cbox(f, 0xf2f2ec, x + 1.6, z - 1.0, x + 3.2, z + 1.0, 0.35, 2.2);
    g.gbox(f, 0x30404a, x + 2.5, z - 0.95, x + 3.22, z + 0.95, 1.3, 2.0);
    g.cbox(f, DARK, x - 2.2, z - 1.14, x + 1.0, z - 1.1, 1.1, 2.1);
    g.cbox(f, 0xc8c8c0, x - 2.3, z - 1.9, x + 1.1, z - 1.1, 2.15, 2.22);
    g.cbox(f, 0x9a9a92, x - 2.3, z - 1.4, x + 1.1, z - 1.1, 1.0, 1.08);
    g.sign(f, text, x - 0.6, 2.32, z - 1.12, 0.04, WHITE);
    for (wx, wz) in [(x - 1.8, z - 1.12), (x - 1.8, z + 1.12), (x + 2.5, z - 1.12), (x + 2.5, z + 1.12)] {
        g.cbox(f, DARK, wx - 0.38, wz - 0.12, wx + 0.38, wz + 0.12, 0.0, 0.7);
    }
    g.coll(f, x - 2.6, z - 1.1, x + 3.2, z + 1.1, 2.7, true);
}

/// Beck Lane's car park (an `area carpark`), the part of it in the tile at (`x0`, `z0`): bays
/// marked out in rows across it, coach bays along its back, lamp columns, and the burger and
/// hot-dog vans by the ground. Laid in a frame square to the ground's site, so its rows run
/// with the stands.
pub(super) fn car_park(g: &mut Gen, n: &crate::roads::Net, poly: &[[f32; 2]], x0: f32, z0: f32) {
    let Some(pl) = n.layout.places.iter().find(|p| p.kind == "football") else { return };
    let f = F::facing(pl.x, pl.z, pl.face);
    let inside_tile = |p: (f32, f32)| p.0 >= x0 && p.0 < x0 + CELL && p.1 >= z0 && p.1 < z0 + CELL;
    let inside = |x: f32, z: f32, m: f32| {
        let p = f.p(x, z);
        crate::roads::poly_contains(poly, [p.0, p.1]) && crate::roads::poly_dist(poly, [p.0, p.1]) > m && n.clearance([p.0, p.1], |_| true, |c| c.corridor()) > m
    };
    let line = 0xe8e8e0;
    // rows of bays, 2.5 m wide and 5 m deep, back to back, with 6 m aisles between
    let (xs, xe) = (HALF + 2.0, HALF + 140.0);
    let mut row = 0;
    let mut z = -HALF + 6.0;
    while z < HALF - 18.0 {
        for side in [0.0f32, 1.0] {
            let zr = z + side * 5.0;
            let mut x = xs;
            while x < xe {
                let mid = (x + 1.25, zr + 2.5);
                if inside(mid.0, mid.1, 3.0) && inside_tile(f.p(mid.0, mid.1)) {
                    g.gline(&f, line, (x, zr), (x, zr + 5.0), 0.1, 0.13);
                    g.gline(&f, line, (x + 2.5, zr), (x + 2.5, zr + 5.0), 0.1, 0.13);
                    // now and then a car left in it, keyed by where the bay is
                    let (wx, wz) = f.p(mid.0, mid.1);
                    let h = hash((wx * 10.0) as i32, (wz * 10.0) as i32, 1901);
                    if h % 100 < 22 {
                        let col = [0x8a1a1a, 0x1d3a6a, 0xc8c8c0, 0x2a2a2a, 0x3a5a3a, 0x9a8a6a][(h >> 8) as usize % 6];
                        on_ground(g, wx, wz, |g| {
                            let m = f.mat(mid.0, 0.0, mid.1);
                            g.p.col(col).cuboid_m(&(m * tr(0.0, 0.62, 0.0)), v3(1.7, 0.75, 4.1), (1.0, 1.0, 1.0));
                            g.p.col(col).cuboid_m(&(m * tr(0.0, 1.22, 0.2)), v3(1.55, 0.5, 2.2), (1.0, 1.0, 1.0));
                            g.p.gloss(0x2a3440).cuboid_m(&(m * tr(0.0, 1.22, 0.2)), v3(1.57, 0.38, 2.0), (1.0, 1.0, 1.0));
                            for (ox, oz) in [(-0.8f32, -1.3f32), (0.8, -1.3), (-0.8, 1.3), (0.8, 1.3)] {
                                g.p.col(DARK).cuboid_m(&(m * tr(ox, 0.32, oz)), v3(0.22, 0.64, 0.64), (1.0, 1.0, 1.0));
                            }
                        });
                        let (cx, cz) = (wx, wz);
                        g.c.colliders.push(Collider { min_x: cx - 1.6, max_x: cx + 1.6, min_z: cz - 1.6, max_z: cz + 1.6, h: ground_y(cx, cz) + 1.5, los: false });
                    }
                }
                x += 2.5;
            }
        }
        row += 1;
        z += 16.0;
    }
    let _ = row;
    // the coach bays along the back, 4 m by 14, marked out in yellow, COACHES on the tarmac
    let zc = HALF - 16.0;
    for k in 0..6 {
        let x = xs + 4.0 + k as f32 * 4.5;
        let mid = (x + 2.0, zc + 7.0);
        if inside(mid.0, mid.1, 2.0) && inside_tile(f.p(mid.0, mid.1)) {
            g.gbox_lines(&f, 0xe8c83a, x, zc, x + 4.0, zc + 14.0, 0.15, 0.13);
        }
    }
    // the lamp columns down the aisles
    let mut x = xs + 12.0;
    while x < xe {
        for zl in [-HALF + 19.0, 3.0] {
            if inside(x, zl, 2.0) && inside_tile(f.p(x, zl)) {
                let (wx, wz) = f.p(x, zl);
                let d = f.p(x, zl + 1.0);
                g.lamp_to(wx, wz, [d.0 - wx, d.1 - wz], false);
            }
        }
        x += 30.0;
    }
    // the burger and hot-dog vans, by the away end
    for (k, (text, body)) in [("BURGERS", 0xe8e4d8u32), ("HOT DOGS", 0xc8281e)].into_iter().enumerate() {
        let (x, z) = (HALF + 6.0, -HALF + 12.0 + k as f32 * 9.0);
        let (wx, wz) = f.p(x, z);
        if inside(x, z, 3.0) && inside_tile((wx, wz)) {
            // (turned to face the ground: the hatch on its -z side, along the end)
            let fv = F::facing(wx, wz, {
                let (a, b) = (f.p(-1.0, 0.0), f.p(0.0, 0.0));
                [a.0 - b.0, a.1 - b.1]
            });
            let base = ground_y(wx, wz);
            g.lifted(base, |g| van(g, &fv, 0.0, 0.0, text, body));
        }
    }
}

/// The far map's stand-in for the ground (`graph::place_far`; and on the skyline, `far::SKYLINE_KINDS`):
/// each stand as a block up to under its roof with the roof over it as a slab, the pitch green
/// between, drawn only where the real tile is not; after dark the floodlights along the roofs'
/// edges as specks, so the ground shows lit across the town at night.
pub(super) fn far(out: &mut far::FarCell, pl: &crate::roads::layout::Place) {
    let c = F::facing(pl.x, pl.z, pl.face);
    let base = level(&c);
    let boxed = |g: &mut crate::meshgen::Geo, f: &F, hex: u32, (x0, z0, x1, z1): (f32, f32, f32, f32), y0: f32, y1: f32| {
        far::col(g, hex).cuboid_m(&f.mat((x0 + x1) * 0.5, base + (y0 + y1) * 0.5, (z0 + z1) * 0.5), v3(x1 - x0, y1 - y0, z1 - z0), (1.0, 1.0, 1.0));
    };
    boxed(&mut out.soft, &c, 0x4a8434, (-40.0, PITCH.2 - 27.0, 40.0, PITCH.2 + 27.0), -1.0, 0.3);
    for s in &STANDS {
        let f = stand_frame(&c, s);
        let l = s.half;
        // the back block to the roof, the rake as a step, the roof out over the seats
        boxed(&mut out.soft, &f, SILVER, (-l, s.seat, l, s.back), -10.0, s.yb - 0.6);
        boxed(&mut out.soft, &f, RED, (-l, 0.0, l, s.seat), -10.0, rake_y(s.seat * 0.5));
        boxed(&mut out.soft, &f, 0xb4b9bd, (-l - 0.5, -1.2, l + 0.5, s.back), roof_y(s, s.seat * 0.5) - 0.8, roof_y(s, s.seat * 0.5));
        let n = ((2.0 * l) / 10.0).round() as usize;
        for k in 0..n {
            let x = -l + (k as f32 + 0.5) * 2.0 * l / n as f32;
            let p = f.v(x, base + s.yf + 0.6, -1.3);
            out.lit_soft.uv_fix = Some(pal_uv(0xfff4dc));
            out.lit_soft.cuboid(p, v3(1.4, 0.8, 1.4));
        }
    }
}
