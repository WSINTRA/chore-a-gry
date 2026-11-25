//! Characterisation of the town's builders: golden hashes of the tiles `gen_cell` builds over
//! a fixed set of cells. Here the ordinary tiles (`town/graph.rs`: streets, estates, terraces,
//! the country); the landmarks of `town/places.rs` are in its own tests. Lengths are hashed to
//! the millimetre and directions and texture coordinates to a thousandth, so the hashes do not
//! hang on the last bit of a float.
use crate::meshgen::{Geo, Parts};
use crate::town::{far_cell, gen_cell};
use crate::world::Cell;

/// FNV-1a, fed quantised numbers.
pub(crate) struct Hash(pub(crate) u64);

impl Hash {
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        for x in b {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    pub(crate) fn n(&mut self, v: i64) {
        self.bytes(&v.to_le_bytes());
    }
    /// A length, to the millimetre.
    pub(crate) fn m(&mut self, v: f32) {
        self.n((v as f64 * 1000.0).round() as i64);
    }
    /// A direction, an angle or a texture coordinate, to a thousandth.
    pub(crate) fn k(&mut self, v: f32) {
        self.n((v as f64 * 1000.0).round() as i64);
    }
    pub(crate) fn geo(&mut self, g: &Geo) {
        self.n(g.v.len() as i64);
        self.n(g.t.len() as i64);
        for v in &g.v {
            let (p, t, n) = (v.position, v.tex_coord, v.normal);
            [p.x, p.y, p.z].map(|x| self.m(x));
            [t.x, t.y, n.x, n.y, n.z].map(|x| self.k(x));
        }
        for t in &g.t {
            t.0.map(|i| self.n(i as i64));
        }
        if let Some((u, v)) = g.uv_fix {
            self.k(u);
            self.k(v);
        }
    }
    pub(crate) fn parts(&mut self, p: &Parts) {
        for g in [&p.solid, &p.glow, &p.gloss, &p.lamp].into_iter().chain(&p.trees) {
            self.geo(g);
        }
        for (t, g) in &p.tex {
            self.n(*t as i64);
            self.geo(g);
        }
        // (nothing for a tile without glass, so those hash as they did before there was any)
        for (t, g) in &p.glass {
            self.bytes(b"glass");
            self.n(*t as i64);
            self.geo(g);
        }
        for l in &p.lights {
            self.bytes(format!("{:?}", l.kind).as_bytes());
            [l.pos.x, l.pos.y, l.pos.z].map(|x| self.m(x));
            [l.dir.x, l.dir.y, l.dir.z, l.power].map(|x| self.k(x));
            self.n(l.color as i64);
        }
    }
    pub(crate) fn cell(&mut self, c: &Cell) {
        self.bytes(format!("{:?}", c.kind).as_bytes());
        for o in &c.colliders {
            [o.min_x, o.max_x, o.min_z, o.max_z, o.h].map(|x| self.m(x));
            self.n(o.los as i64);
        }
        for o in &c.obbs {
            [o.cx, o.cz, o.hx, o.hz, o.h].map(|x| self.m(x));
            [o.ax, o.az].map(|x| self.k(x));
            self.n(o.los as i64);
        }
        for p in &c.props {
            self.bytes(format!("{:?}", p.kind).as_bytes());
            [p.x, p.z].map(|x| self.m(x));
            self.k(p.yaw);
            self.n(p.color as i64);
        }
        for &(x, z, h) in &c.parked {
            [x, z].map(|x| self.m(x));
            self.k(h);
        }
        for &(x, z) in &c.pickups {
            [x, z].map(|x| self.m(x));
        }
        for h in &c.horses {
            [h.x, h.z, h.roam].map(|x| self.m(x));
            [h.yaw, h.scale].map(|x| self.k(x));
            self.n(h.coat as i64);
        }
        for s in &c.sheep {
            [s.x, s.z].map(|x| self.m(x));
            [s.yaw, s.scale].map(|x| self.k(x));
            self.n(s.coat as i64);
        }
        for s in &c.coursing {
            [s.x, s.z, s.len, s.half].map(|x| self.m(x));
            self.k(s.yaw);
        }
    }
}

/// Builds each tile (the cell a point is in, `grid::cell_of`, so that a tile follows the map
/// when the network is edited) and hashes it: the cell's contents and geometry, then its
/// stand-in from afar.
pub(crate) fn tile_hashes(tiles: &[(&'static str, f32, f32)]) -> Vec<(&'static str, u64, u64)> {
    std::thread::scope(|sc| {
        let hs: Vec<_> = tiles
            .iter()
            .map(|&(name, x, z)| {
                sc.spawn(move || {
                    let (ci, cj) = crate::grid::cell_of(x, z);
                    let (cell, parts) = gen_cell(ci, cj);
                    let mut h = Hash(0xcbf2_9ce4_8422_2325);
                    h.cell(&cell);
                    h.parts(&parts);
                    let far = far_cell(ci, cj);
                    let mut f = Hash(0xcbf2_9ce4_8422_2325);
                    for g in [&far.hard, &far.soft, &far.lit, &far.lit_soft] {
                        f.geo(g);
                    }
                    f.n(far.inner as i64);
                    f.n(far.verge as i64);
                    (name, h.0, f.0)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Compares the hashes with the golden ones; with `TILE_GOLDEN` set, prints the table to paste.
pub(crate) fn check(got: &[(&str, u64, u64)], golden: &[(&str, u64, u64)]) {
    if std::env::var("TILE_GOLDEN").is_ok() {
        println!("const GOLDEN: &[(&str, u64, u64)] = &[");
        for (name, a, b) in got {
            println!("    ({name:?}, 0x{a:016x}, 0x{b:016x}),");
        }
        println!("];");
    }
    let changed: Vec<&str> = got.iter().filter(|g| !golden.contains(g)).map(|g| g.0).collect();
    assert!(changed.is_empty() && got.len() == golden.len(), "tiles built differently: {changed:?} (update GOLDEN, when that is meant, from `TILE_GOLDEN=1 cargo test -p chore_core --release golden_tile -- --nocapture`)");
}

/// The ordinary tiles: where the player starts, The Green, the High Street, terraces, estates,
/// the flats, the bypass bridge, the country.
const TILES: &[(&str, f32, f32)] = &[
    ("start", -72.7, 16.0),
    ("the green", -40.0, -40.0),
    ("high street", -600.0, -555.0),
    ("staithe bank terraces", -200.0, -650.0),
    ("the heights", -980.0, -680.0),
    ("howe bank estate", -763.0, -1267.0),
    ("bypass bridge", -905.0, 548.0),
    ("hare ings", -1000.0, 205.0),
    ("howe top", -1560.0, -1240.0),
    ("blea rigg mine", -1640.0, 840.0),
];

/// What each tile hashed to when this was written (see `check` to update it).
/// Re-blessed: P37 (`Gen::parade_backs`): howe bank estate's near tile, its parade's yard doors
/// and bins stood on the ground; its far stand-in as it was.
const GOLDEN: &[(&str, u64, u64)] = &[
    ("start", 0x0bd9e27f60bf37d4, 0xb11b95e9caa4f209),
    ("the green", 0x0d066cf4bb95400a, 0xeace11f6d7ca22c8),
    ("high street", 0x6d7a55054da7821f, 0xc3c28b2dd2b0144a),
    ("staithe bank terraces", 0x5076a88581ba9a54, 0x4482c1aef16c2e6a),
    ("the heights", 0xed50350ca6f4a708, 0xe7a05a0397f69f2a),
    ("howe bank estate", 0x6415e2aadbc38aff, 0x25ffbbe639286c07),
    ("bypass bridge", 0x8fa354deaac8dd31, 0xc215d28b9fb05968),
    ("hare ings", 0x3aed54e7022d2e80, 0x51522236395725a5),
    ("howe top", 0x7105f78b452513c1, 0x51522236395725a5),
    ("blea rigg mine", 0xcf7dd1539b85ff82, 0x51522236395725a5),
];

/// Characterisation: every ordinary tile of `TILES` is built as it was.
#[test]
fn every_golden_tile_of_the_streets_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}


/// Where a road's own strip begins at a roundabout or a turning head, which are drawn level, its
/// surface is at their height (to a centimetre): no step and no dark band across the road (V1 in
/// `harness/tasks/visual.md`; a plain junction is drawn through the heights of its roads' ends).
#[test]
fn every_road_meets_its_junction_level() {
    use crate::roads::{ground, net};
    let (n, gr) = (net(), ground::ground());
    let (mut bad, mut worst, mut lumpy) = (vec![], 0.0f32, 0);
    for (ni, nd) in n.nodes.iter().enumerate() {
        if nd.r == 0.0 {
            continue;
        }
        for &(e, at_b) in &nd.out {
            let ed = &n.edges[e as usize];
            if ed.ta >= ed.len - ed.tb - 0.5 || gr.on_span(e, if at_b { ed.len - ed.tb } else { ed.ta }) {
                continue;
            }
            let (x0, z0) = (crate::grid::road_x(crate::grid::cell_of(nd.x, nd.z).0), crate::grid::road_z(crate::grid::cell_of(nd.x, nd.z).1));
            let secs = super::sections(n, gr, e, x0, z0);
            let s = if at_b { ed.len - ed.tb } else { ed.ta };
            let Some(sec) = secs.iter().find(|q| (q.s - s).abs() < 0.01) else { continue };
            let d = (sec.y - gr.node_y[ni]).abs();
            worst = worst.max(d);
            if d > 0.01 {
                bad.push((ni, e, d));
            }
            let g = (crate::world::ground_y(sec.p[0], sec.p[1]) - gr.node_y[ni]).abs();
            if g > 0.15 {
                lumpy += 1;
            }
        }
    }
    println!("worst step {worst:.3} m; ground off by over 15 cm at {lumpy} road ends");
    assert!(bad.is_empty(), "roads that meet their junction a step up or down (node, edge, metres): {bad:?}");
}

/// Nothing grows through paving laid over the land: under every paved site's square (HMP North
/// Sands' runs out over the field beyond its wall on the Coast Road), each farmyard, the
/// station's forecourt and the garage courts' aprons, the ground is not grass, which the WebGPU
/// client would grow tufts on.
#[test]
fn no_grass_grows_under_paving() {
    use super::*;
    let (n, gr) = (roads::net(), ground::ground());
    let grassy = |p: P| matches!(ground_cover(n, gr, p), T_GRASS | T_FIELD | T_MOOR | T_CROP);
    let mut over_land = 0;
    for a in paved_list() {
        // a grid over it, a metre in from its sides
        let (c, u, v) = (a.q[0], sub(a.q[1], a.q[0]), sub(a.q[3], a.q[0]));
        let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
        let mut land = false;
        for i in 0..=8 {
            for j in 0..=8 {
                let (s, t) = ((1.0 + (lu - 2.0) * i as f32 / 8.0) / lu, (1.0 + (lv - 2.0) * j as f32 / 8.0) / lv);
                let p = add(c, add(mul(u, s), mul(v, t)));
                assert!(!grassy(p), "grass under paving at {:.1}, {:.1}", p[0], p[1]);
                land |= matches!(ground_tex(n, p), T_GRASS | T_FIELD | T_MOOR | T_CROP);
            }
        }
        over_land += land as usize;
    }
    println!("{} paved footprints, {over_land} of them over grass land", paved_list().len());
    assert!(over_land >= 8, "only {over_land} footprints over grass: is the list complete?");
    // the apron at the foot of the prison wall, outside it on the Coast Road side
    assert!(paved([124.0, -2160.0], 0.0) && !grassy([124.0, -2160.0]));
    // and the station's forecourt (its site is grass otherwise)
    let st = n.layout.places.iter().find(|p| p.kind == "station").unwrap();
    let (f, r) = super::station::forecourt(n, st.x, st.z).unwrap();
    let (x, z) = f.p((r[0].0 + r[0].2) * 0.5, (r[0].1 + r[0].3) * 0.5);
    assert!(!grassy([x, z]), "grass under the station's forecourt");
}

/// Sheep are only put down on grazing land: grass or moor, in the open country, off every road
/// and its verge and off paving. Over the country round HMP North Sands (where one stood on the
/// paved apron at the foot of its wall) and the fields west of the town.
#[test]
fn sheep_are_only_put_down_on_grass() {
    use super::*;
    let mut count = 0;
    let mut coats = [0usize; 4];
    for (ci0, cj0, ci1, cj1) in [(3, -27, 6, -24), (-14, -3, -9, 2)] {
        for cj in cj0..=cj1 {
            for ci in ci0..=ci1 {
                let (c, _) = gen_cell(ci, cj);
                for s in &c.sheep {
                    assert!(!hard_ground(s.x, s.z), "a sheep on hard ground at {:.1}, {:.1}", s.x, s.z);
                    assert!(graze_ok([s.x, s.z], s.field, s.moor, GRAZE_CLEAR), "a sheep off her grass at {:.1}, {:.1}", s.x, s.z);
                    count += 1;
                    coats[s.coat as usize] += 1;
                }
            }
        }
    }
    println!("{count} sheep, coats {coats:?}");
    assert!(count >= 20, "only {count} sheep");
    assert!(coats.iter().filter(|c| **c > 0).count() >= 3, "coats {coats:?}");
    // none on the prison's apron, whatever the field beyond it
    assert!(!graze_ok([124.0, -2160.0], field_at([124.0, -2160.0]).0, false, 0.0));
}

/// P37: the shops of a High Street row never show the same front side by side (the bus station
/// parade read KEBAB KING, KEBAB KING; the shuttered ones showed one graffiti over and over).
#[test]
fn no_two_shops_side_by_side_have_the_same_front() {
    let n = crate::roads::net();
    let (mut pairs, mut same) = (0, vec![]);
    for (i, p) in n.plots.iter().enumerate() {
        if p.kind != crate::roads::layout::PlotKind::Shop {
            continue;
        }
        if let Some(l) = super::row_neighbours(n, i as u32).0.filter(|l| l.kind == p.kind) {
            let k = n.plots.iter().position(|q| std::ptr::eq(q, l)).unwrap() as u32;
            pairs += 1;
            if super::row_shop(n, i as u32) == super::row_shop(n, k) {
                same.push((p.x, p.z));
            }
        }
    }
    assert!(pairs > 100, "only {pairs} shops beside shops");
    assert!(same.is_empty(), "the same front side by side at {same:?}");
}
