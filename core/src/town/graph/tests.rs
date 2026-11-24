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
const GOLDEN: &[(&str, u64, u64)] = &[
    ("start", 0xa24bcb48829a4478, 0x71c00a0ca4c3a903),
    ("the green", 0xc547a572e6f231e1, 0x5de201514f25819c),
    ("high street", 0x5224c084cf9c494f, 0x6be9c5547863f193),
    ("staithe bank terraces", 0x5b67401605fe4261, 0xf891ce7a31897423),
    ("the heights", 0xb817d9ae0cb02690, 0x630a36685f551b66),
    ("howe bank estate", 0x77f8e2031589448e, 0x25ffbbe639286c07),
    ("bypass bridge", 0xd36228b18bfef089, 0x2f13f61a3b0c16dc),
    ("hare ings", 0x3aed54e7022d2e80, 0x51522236395725a5),
    ("howe top", 0x902fa702b7bac038, 0x51522236395725a5),
    ("blea rigg mine", 0x2097e286542d5445, 0x51522236395725a5),
];

/// Characterisation: every ordinary tile of `TILES` is built as it was.
#[test]
fn every_golden_tile_of_the_streets_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}
