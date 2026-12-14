//! Characterisation of the town's builders: golden hashes of the tiles `gen_cell` builds over
//! a fixed set of cells, one for each layer of each tile (`town/layers.rs`). Here the ordinary tiles (`town/graph.rs`: streets, estates, terraces,
//! the country); the landmarks of `town/places.rs` are in its own tests. Lengths are hashed to
//! the millimetre and directions and texture coordinates to a thousandth, so the hashes do not
//! hang on the last bit of a float.
use crate::footing::{self, Asker, Hint};
use crate::meshgen::{Geo, Parts};
use crate::town::layers::rec::{geos, lens, record, Buf, Mark};
use crate::town::layers::Layer;
use crate::town::{far_cell, gen_cell};
use crate::world::{Cell, Collider, Obb};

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
    /// A texture, by name (its id moves when a texture is added).
    pub(crate) fn tex(&mut self, t: usize) {
        self.bytes(crate::tex::name(t).as_bytes());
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
            [p.x, p.y, p.z].into_iter().for_each(|x| self.m(x));
            [t.x, t.y, n.x, n.y, n.z].into_iter().for_each(|x| self.k(x));
        }
        for t in &g.t {
            t.0.into_iter().for_each(|i| self.n(i as i64));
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
            self.tex(*t);
            self.geo(g);
        }
        // (nothing for a tile without planting, so those hash as they did before there was any)
        for (l, lod) in p.veg.iter().enumerate() {
            for (t, g) in lod {
                self.bytes(b"veg");
                self.n(l as i64);
                self.tex(*t);
                self.geo(g);
            }
        }
        // (nothing for a tile without near-only things: `Parts::near`)
        if !p.near.is_empty() {
            self.bytes(b"near");
            self.geo(&p.near);
        }
        // (nothing for a tile without glass, so those hash as they did before there was any)
        for (t, g) in &p.glass {
            self.bytes(b"glass");
            self.tex(*t);
            self.geo(g);
        }
        for l in &p.lights {
            self.light(l);
        }
        // (nothing for a tile without sliding doors either)
        for s in &p.sliders {
            self.slider(s);
        }
    }
    pub(crate) fn cell(&mut self, c: &Cell) {
        self.bytes(format!("{:?}", c.kind).as_bytes());
        c.colliders.iter().for_each(|o| self.collider(o));
        c.obbs.iter().for_each(|o| self.obb(o));
        c.props.iter().for_each(|p| self.prop(p));
        c.parked.iter().for_each(|p| self.parked(p));
        c.pickups.iter().for_each(|p| self.pickup(p));
        c.horses.iter().for_each(|h| self.horse(h));
        c.sheep.iter().for_each(|s| self.sheep(s));
        c.coursing.iter().for_each(|s| self.coursing(s));
    }
    /// The vertices `v` and triangles `t` of a geometry: its share of a layer (`layer_hashes`),
    /// the triangles' corners counted from the first of those vertices, so that what other
    /// layers put in the same buffer before it does not move it.
    fn geo_part(&mut self, g: &Geo, v: std::ops::Range<usize>, t: std::ops::Range<usize>) {
        self.n(v.len() as i64);
        self.n(t.len() as i64);
        for v in &g.v[v.clone()] {
            let (p, t, n) = (v.position, v.tex_coord, v.normal);
            [p.x, p.y, p.z].into_iter().for_each(|x| self.m(x));
            [t.x, t.y, n.x, n.y, n.z].into_iter().for_each(|x| self.k(x));
        }
        for t in &g.t[t] {
            t.0.into_iter().for_each(|i| self.n(i as i64 - v.start as i64));
        }
    }
    fn light(&mut self, l: &crate::gfx::Light) {
        self.bytes(format!("{:?}", l.kind).as_bytes());
        [l.pos.x, l.pos.y, l.pos.z].into_iter().for_each(|x| self.m(x));
        [l.dir.x, l.dir.y, l.dir.z, l.power].into_iter().for_each(|x| self.k(x));
        self.n(l.color as i64);
    }
    fn slider(&mut self, s: &crate::meshgen::Slider) {
        self.bytes(b"slider");
        self.parts(&s.leaf);
        [s.at.x, s.at.y, s.at.z, s.travel, s.sense.x, s.sense.y, s.sense.z].into_iter().for_each(|x| self.m(x));
        [s.dir.x, s.dir.z].into_iter().for_each(|x| self.k(x));
    }
    fn collider(&mut self, o: &Collider) {
        [o.min_x, o.max_x, o.min_z, o.max_z, o.h].into_iter().for_each(|x| self.m(x));
        self.n(o.los as i64);
    }
    fn obb(&mut self, o: &Obb) {
        [o.cx, o.cz, o.hx, o.hz, o.h].into_iter().for_each(|x| self.m(x));
        [o.ax, o.az].into_iter().for_each(|x| self.k(x));
        self.n(o.los as i64);
    }
    fn prop(&mut self, p: &crate::world::PropSpawn) {
        self.bytes(format!("{:?}", p.kind).as_bytes());
        [p.x, p.z].into_iter().for_each(|x| self.m(x));
        self.k(p.yaw);
        self.n(p.color as i64);
    }
    fn parked(&mut self, &(x, z, h): &(f32, f32, f32)) {
        [x, z].into_iter().for_each(|x| self.m(x));
        self.k(h);
    }
    fn pickup(&mut self, &(x, z): &(f32, f32)) {
        [x, z].into_iter().for_each(|x| self.m(x));
    }
    fn horse(&mut self, h: &crate::world::HorseSpot) {
        [h.x, h.z, h.roam].into_iter().for_each(|x| self.m(x));
        [h.yaw, h.scale].into_iter().for_each(|x| self.k(x));
        self.n(h.coat as i64 | (h.marks.0 as i64) << 8);
    }
    fn sheep(&mut self, s: &crate::world::SheepSpot) {
        [s.x, s.z].into_iter().for_each(|x| self.m(x));
        [s.yaw, s.scale].into_iter().for_each(|x| self.k(x));
        self.n(s.coat as i64);
    }
    fn coursing(&mut self, s: &crate::world::CourseSpot) {
        [s.x, s.z, s.len, s.half].into_iter().for_each(|x| self.m(x));
        self.k(s.yaw);
    }
    /// A buffer's name in a layer's hash, a texture's by its name (`by_name`).
    fn buf(&mut self, b: &Buf) {
        let (b, name) = by_name(b);
        self.bytes(format!("{b:?}").as_bytes());
        self.bytes(name.as_bytes());
    }
}

/// A buffer with its texture's id put to 0, and the texture's name (`""` for a buffer without
/// one): what a layer's hash takes, and the order its buffers are hashed in, so that renumbering
/// the textures moves no layer.
fn by_name(b: &Buf) -> (Buf, &'static str) {
    match *b {
        Buf::Tex(t) => (Buf::Tex(0), crate::tex::name(t)),
        Buf::Glass(t) => (Buf::Glass(0), crate::tex::name(t)),
        Buf::Veg(l, t) => (Buf::Veg(l, 0), crate::tex::name(t)),
        _ => (b.clone(), ""),
    }
}

/// The far stand-in of a tile (`far_cell`), hashed.
fn far_hash(ci: i32, cj: i32) -> u64 {
    let far = far_cell(ci, cj);
    let mut f = Hash(0xcbf2_9ce4_8422_2325);
    for g in [&far.hard, &far.soft, &far.lit, &far.lit_soft] {
        f.geo(g);
    }
    f.tex(far.inner);
    f.tex(far.verge);
    f.0
}

/// Builds the tile (`ci`, `cj`) and hashes each of its layers on its own (`town/layers.rs`): what
/// it put in every buffer while it drew in that layer, and what of that `keep_own` kept (with the
/// solid things of the neighbours' plots and farms that reach over, under their own layers), the
/// far stand-in as the layer `far`. A layer with nothing in it has no line. Also the tile's whole
/// near hash as it was before the layers (`Hash::cell` and `Hash::parts`).
pub(crate) fn layer_hashes(ci: i32, cj: i32) -> (Vec<(String, u64)>, u64) {
    let ((cell, parts), rec) = record(|| gen_cell(ci, cj));
    let mut whole = Hash(0xcbf2_9ce4_8422_2325);
    whole.cell(&cell);
    whole.parts(&parts);
    let (x0, z0) = (crate::grid::road_x(ci), crate::grid::road_z(cj));
    let mut hs: std::collections::BTreeMap<Layer, (Hash, Option<Buf>)> = Default::default();
    let mut put = |l: Layer, b: &Buf, f: &mut dyn FnMut(&mut Hash)| {
        let (h, last) = hs.entry(l).or_insert((Hash(0xcbf2_9ce4_8422_2325), None));
        if last.as_ref() != Some(b) {
            h.buf(b);
            *last = Some(b.clone());
        }
        f(h);
    };
    put(Layer::Ground, &Buf::Solid, &mut |h| h.bytes(format!("{:?}", cell.kind).as_bytes()));
    // the tile's own builder: from each mark to the next, and to the end
    let marks: Vec<&Mark> = rec.marks.iter().filter(|m| !m.reach).collect();
    assert!(marks.first().is_some_and(|m| m.layer == Layer::Ground && m.lens.values().all(|l| *l == (0, 0))), "something was drawn before the first layer's mark");
    let (raw_colliders, raw_obbs) = rec.raw[0].clone().unwrap_or_default();
    let mut end = lens(&cell, &parts);
    end.insert(Buf::Colliders, (raw_colliders.len(), raw_colliders.len()));
    end.insert(Buf::Obbs, (raw_obbs.len(), raw_obbs.len()));
    let geos = geos(&parts);
    let blank = || crate::town::new_gen(ci, cj, cell.kind).c;
    let (mut kept_c, mut kept_o) = (Hash(0), Hash(0));
    let mut end: Vec<_> = end.into_iter().collect();
    end.sort_by_key(|(b, _)| by_name(b));
    for &(ref b, (v1, t1)) in &end {
        for (i, m) in marks.iter().enumerate() {
            let (v0, t0) = m.lens.get(b).copied().unwrap_or((0, 0));
            let (va, ta) = marks.get(i + 1).map_or((v1, t1), |n| n.lens.get(b).copied().unwrap_or((0, 0)));
            if va == v0 && ta == t0 {
                continue;
            }
            assert!(va >= v0 && ta >= t0, "{b:?} shrank in layer {:?}", m.layer);
            let mut f: Box<dyn FnMut(&mut Hash)> = match b {
                Buf::Lights => Box::new(|h: &mut Hash| parts.lights[v0..va].iter().for_each(|l| h.light(l))),
                Buf::Sliders => Box::new(|h: &mut Hash| parts.sliders[v0..va].iter().for_each(|s| h.slider(s))),
                Buf::Colliders | Buf::Obbs => {
                    let mut c = blank();
                    if *b == Buf::Colliders {
                        c.colliders = raw_colliders[v0..va].to_vec();
                    } else {
                        c.obbs = raw_obbs[v0..va].to_vec();
                    }
                    super::keep_own(&mut c, x0, z0);
                    c.colliders.iter().for_each(|o| kept_c.collider(o));
                    c.obbs.iter().for_each(|o| kept_o.obb(o));
                    if c.colliders.is_empty() && c.obbs.is_empty() {
                        continue;
                    }
                    Box::new(move |h: &mut Hash| {
                        c.colliders.iter().for_each(|o| h.collider(o));
                        c.obbs.iter().for_each(|o| h.obb(o));
                    })
                }
                Buf::Props => Box::new(|h: &mut Hash| cell.props[v0..va].iter().for_each(|p| h.prop(p))),
                Buf::Parked => Box::new(|h: &mut Hash| cell.parked[v0..va].iter().for_each(|p| h.parked(p))),
                Buf::Pickups => Box::new(|h: &mut Hash| cell.pickups[v0..va].iter().for_each(|p| h.pickup(p))),
                Buf::Horses => Box::new(|h: &mut Hash| cell.horses[v0..va].iter().for_each(|p| h.horse(p))),
                Buf::Sheep => Box::new(|h: &mut Hash| cell.sheep[v0..va].iter().for_each(|p| h.sheep(p))),
                Buf::Coursing => Box::new(|h: &mut Hash| cell.coursing[v0..va].iter().for_each(|p| h.coursing(p))),
                _ => {
                    let g = geos.iter().find(|(k, _)| k == b).unwrap().1;
                    Box::new(move |h: &mut Hash| h.geo_part(g, v0..va, t0..ta))
                }
            };
            put(m.layer, b, &mut *f);
        }
    }
    // the neighbours' reach: their solid things, by the layers they were built in
    let reach: Vec<&Mark> = rec.marks.iter().filter(|m| m.reach).collect();
    let (rc, ro) = rec.raw[1].clone().unwrap_or_default();
    for (b, len) in [(Buf::Colliders, rc.len()), (Buf::Obbs, ro.len())] {
        for (i, m) in reach.iter().enumerate() {
            let s0 = m.lens.get(&b).map_or(0, |l| l.0);
            let s1 = reach.get(i + 1).map_or(len, |n| n.lens.get(&b).map_or(0, |l| l.0));
            let mut c = blank();
            if b == Buf::Colliders {
                c.colliders = rc[s0..s1].to_vec();
            } else {
                c.obbs = ro[s0..s1].to_vec();
            }
            super::keep_own(&mut c, x0, z0);
            c.colliders.iter().for_each(|o| kept_c.collider(o));
            c.obbs.iter().for_each(|o| kept_o.obb(o));
            if c.colliders.is_empty() && c.obbs.is_empty() {
                continue;
            }
            put(m.layer, &b, &mut |h| {
                h.bytes(b"reach");
                c.colliders.iter().for_each(|o| h.collider(o));
                c.obbs.iter().for_each(|o| h.obb(o));
            });
        }
    }
    // (the layers' shares of the solid things are the tile's, in order)
    let (mut all_c, mut all_o) = (Hash(0), Hash(0));
    cell.colliders.iter().for_each(|o| all_c.collider(o));
    cell.obbs.iter().for_each(|o| all_o.obb(o));
    assert!(kept_c.0 == all_c.0 && kept_o.0 == all_o.0, "the layers' solid things are not the tile's");
    // (a geometry's texture-coordinate fix, should one ever be left set, with the ground)
    let mut geos = geos;
    geos.sort_by_key(|(b, _)| by_name(b));
    for (b, g) in &geos {
        if let Some((u, v)) = g.uv_fix {
            put(Layer::Ground, b, &mut |h| {
                h.k(u);
                h.k(v);
            });
        }
    }
    let mut out: Vec<(String, u64)> = hs.into_iter().map(|(l, (h, _))| (l.name(), h.0)).collect();
    out.push(("far".into(), far_hash(ci, cj)));
    (out, whole.0)
}

/// Each tile's layers (the cell a point is in, `grid::cell_of`, so that a tile follows the map
/// when the network is edited): (tile, layer, hash), and the tiles' whole near hashes.
pub(crate) fn tile_layers(tiles: &[(&'static str, f32, f32)]) -> (Vec<(&'static str, String, u64)>, Vec<(&'static str, u64)>) {
    // (four tiles at a time: each is built, hashed and dropped on its own thread, so that only
    // their hashes are kept)
    let (mut rows, mut whole) = (vec![], vec![]);
    for chunk in tiles.chunks(4) {
        std::thread::scope(|sc| {
            let hs: Vec<_> = chunk
                .iter()
                .map(|&(name, x, z)| {
                    sc.spawn(move || {
                        let (ci, cj) = crate::grid::cell_of(x, z);
                        (name, layer_hashes(ci, cj))
                    })
                })
                .collect();
            for h in hs {
                let (name, (ls, w)) = h.join().unwrap();
                rows.extend(ls.into_iter().map(|(l, v)| (name, l, v)));
                whole.push((name, w));
            }
        });
    }
    (rows, whole)
}

/// Compares each tile's layers with the golden ones and names the layers that changed, came or
/// went, by tile; with `TILE_GOLDEN` set, prints the table to paste (each entry on two lines, so
/// that branches changing different layers of a tile, or different tiles, merge cleanly).
pub(crate) fn check_layers(got: &[(&str, String, u64)], golden: &[(&str, &str, u64)]) {
    if std::env::var("TILE_GOLDEN").is_ok() {
        println!("const GOLDEN: &[(&str, &str, u64)] = &[");
        for (name, l, h) in got {
            println!("    ({name:?}, {l:?},\n        0x{h:016x}),");
        }
        println!("];");
    }
    let mut moved: Vec<(&str, String)> = vec![];
    for (name, l, h) in got {
        match golden.iter().find(|g| g.0 == *name && g.1 == l) {
            Some(g) if g.2 == *h => {}
            Some(_) => moved.push((name, format!("{l} changed"))),
            None => moved.push((name, format!("{l} is new"))),
        }
    }
    for g in golden {
        if !got.iter().any(|(n, l, _)| *n == g.0 && l == g.1) {
            moved.push((g.0, format!("{} is gone", g.1)));
        }
    }
    let mut report = String::new();
    for (name, _) in &moved {
        if !report.contains(&format!("{name}: ")) {
            let ls: Vec<&str> = moved.iter().filter(|m| m.0 == *name).map(|m| m.1.as_str()).collect();
            report += &format!("\n  {name}: {}", ls.join(", "));
        }
    }
    assert!(moved.is_empty(), "tiles built differently, by layer:{report}\n(update GOLDEN, when that is meant, from `TILE_GOLDEN=1 cargo test -p chore_map --release golden_ -- --nocapture`)");
}

/// Each tile's whole near hash and its far one (`layer_hashes`).
fn tile_hashes(tiles: &[(&'static str, f32, f32)]) -> Vec<(&'static str, u64, u64)> {
    let (rows, whole) = tile_layers(tiles);
    whole.into_iter().map(|(name, w)| (name, w, rows.iter().find(|r| r.0 == name && r.1 == "far").map_or(0, |r| r.2))).collect()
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
    ("the soft hour", -2452.0, -1410.0),
    ("raven gill lane deer track", -2430.0, -1470.0),
    // The Quarry's rock (`town/rock.rs`): the crag's west and east halves, the summit, the scree
    ("the quarry crag", -1960.0, 205.0),
    ("the quarry crag east", -1915.0, 215.0),
    ("the quarry summit", -1950.0, 255.0),
    ("the quarry scree", -1940.0, 140.0),
];

/// What each layer of each tile hashed to when this was written (`layer_hashes`). A change meant
/// to alter a layer updates its line: run `TILE_GOLDEN=1 cargo test -p chore_map --release
/// golden_tile -- --nocapture`, paste the table it prints (or only the lines that moved), and say
/// which layers changed and why in the commit message, not here.
const GOLDEN: &[(&str, &str, u64)] = &[
    ("start", "ground",
        0x8d34085c634a4011),
    ("start", "carriageway",
        0xc110bb5467000ffc),
    ("start", "pavements",
        0x5014c213aa3efce2),
    ("start", "furniture",
        0x5771f454b32da6b0),
    ("start", "plots",
        0x8e972f9d5bc99299),
    ("start", "far",
        0x88b5b35a1d57fab3),
    ("the green", "ground",
        0x291203e87ad64eaf),
    ("the green", "carriageway",
        0xbfa4ab651cf16f3b),
    ("the green", "pavements",
        0x78f79778c5d48b25),
    ("the green", "furniture",
        0x45842a5b21e6aec0),
    ("the green", "areas",
        0xffac592c505d7fa7),
    ("the green", "site camp",
        0x6b922c83d953ad1d),
    ("the green", "far",
        0x7ad83b1494af0d34),
    ("high street", "ground",
        0x8105f28aab7b91ad),
    ("high street", "carriageway",
        0xa2d295fe484dbb28),
    ("high street", "pavements",
        0xffd6aa32bb0f913a),
    ("high street", "furniture",
        0x1791197647e4c804),
    ("high street", "site pub",
        0x9e3f13ae519c31ee),
    ("high street", "far",
        0x01ae456d858948e9),
    ("staithe bank terraces", "ground",
        0xbcc09fe1ad85dafb),
    ("staithe bank terraces", "carriageway",
        0x7a761fe258fa538e),
    ("staithe bank terraces", "pavements",
        0x7d0911642260ebe3),
    ("staithe bank terraces", "furniture",
        0xeeb43383c2d4aa14),
    ("staithe bank terraces", "plots",
        0x0ce74c56a7bd9173),
    ("staithe bank terraces", "site pub",
        0x17e4abf499444e27),
    ("staithe bank terraces", "far",
        0xdeac2af7df2dc9c5),
    ("the heights", "ground",
        0x1e741da870ac9547),
    ("the heights", "carriageway",
        0x92729683007fd7ec),
    ("the heights", "pavements",
        0xbcf4e7f5b0a0b1b1),
    ("the heights", "plots",
        0x753613e5f1786383),
    ("the heights", "far",
        0x084032900311d729),
    ("howe bank estate", "ground",
        0x2780ad5b356fe692),
    ("howe bank estate", "structures",
        0x1bddf50919d3163f),
    ("howe bank estate", "country",
        0x5ea858a5ca687660),
    ("howe bank estate", "plots",
        0x9195964476c67d2e),
    ("howe bank estate", "site shops",
        0x145ffc42cb861420),
    ("howe bank estate", "far",
        0xe6625a3f1e86a67b),
    ("bypass bridge", "ground",
        0xd1ef47d1f5ec7538),
    ("bypass bridge", "carriageway",
        0xdeaea9a2b5ac7f8b),
    ("bypass bridge", "pavements",
        0xe2347a11791e3311),
    ("bypass bridge", "furniture",
        0x4ea28667964515a4),
    ("bypass bridge", "structures",
        0xc3c6508a2e832262),
    ("bypass bridge", "country",
        0xe0f98012f503de18),
    ("bypass bridge", "far",
        0xa120d329fd947315),
    ("hare ings", "ground",
        0xd6edf64d549e7270),
    ("hare ings", "site coursing",
        0x0d8c2d12eaa47a3f),
    ("hare ings", "far",
        0x5441a958f1a17445),
    ("howe top", "ground",
        0xaf46becbf3e990b0),
    ("howe top", "country",
        0xd7975252bb3a61d2),
    ("howe top", "site trig",
        0xb0cc92fcf90a8b93),
    ("howe top", "far",
        0x5441a958f1a17445),
    ("blea rigg mine", "ground",
        0xd94528508687e9df),
    ("blea rigg mine", "carriageway",
        0xdca7ca5d39243938),
    ("blea rigg mine", "pavements",
        0x7eb4efd402feff49),
    ("blea rigg mine", "furniture",
        0xc03da1a485fb482b),
    ("blea rigg mine", "country",
        0x3d6ba183f51a949d),
    ("blea rigg mine", "site enginehouse",
        0x545dc4a4098ed8a1),
    ("blea rigg mine", "far",
        0x5441a958f1a17445),
    ("the soft hour", "ground",
        0x56267bd7de631eab),
    ("the soft hour", "country",
        0x58237a79af1f21f3),
    ("the soft hour", "far",
        0x744706eeecd12444),
    ("raven gill lane deer track", "ground",
        0x528e3455de729161),
    ("raven gill lane deer track", "carriageway",
        0xa9f34c24b1b0401b),
    ("raven gill lane deer track", "country",
        0xe15c3e7dc0689238),
    ("raven gill lane deer track", "far",
        0x2f7efa92fdf972c4),
    ("the quarry crag", "ground",
        0xb25425ff8de5cf35),
    ("the quarry crag", "country",
        0x5d0b1885a855286e),
    ("the quarry crag", "far",
        0x253520ae0aefd0c2),
    ("the quarry crag east", "ground",
        0xc1f64910fe1683a1),
    ("the quarry crag east", "carriageway",
        0x521cf43bca2a2842),
    ("the quarry crag east", "country",
        0xd29864e1d9fa0932),
    ("the quarry crag east", "far",
        0x8651435c970d5878),
    ("the quarry summit", "ground",
        0x317d68ee9d617c57),
    ("the quarry summit", "carriageway",
        0x3cb22f339ee56d5a),
    ("the quarry summit", "pavements",
        0x97177e3b7f4ae9a9),
    ("the quarry summit", "country",
        0xf1a84d22d228968d),
    ("the quarry summit", "site trig",
        0x04e5f10ea27dc5a9),
    ("the quarry summit", "far",
        0x5441a958f1a17445),
    ("the quarry scree", "ground",
        0x18ef46127ba4e218),
    ("the quarry scree", "country",
        0xbf474f36181707b2),
    ("the quarry scree", "far",
        0x040b919d1a456d72),
];

/// Characterisation: every layer of every ordinary tile of `TILES` is built as it was.
#[test]
fn every_golden_tile_of_the_streets_is_built_as_it_was() {
    check_layers(&tile_layers(TILES).0, GOLDEN);
}


/// Where a road's own strip begins at a roundabout or a turning head, which are drawn level, its
/// surface is at their height (to a centimetre): no step and no dark band across the road (V1 in
/// `harness/tasks/visual/patrol-gpu1.md`; a plain junction is drawn through the heights of its roads' ends).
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
        if a.q.len() != 4 || dist(a.q[0], a.q[1]) < 2.5 || dist(a.q[0], a.q[3]) < 2.5 {
            // a piece of a site cut along a road's pavement (`sitepave`): its middle and round
            // it, part way to each corner
            let m = a.q.iter().fold([0.0f32; 2], |s, q| add(s, mul(*q, 1.0 / a.q.len() as f32)));
            for q in &a.q {
                let p = lerp(m, *q, 0.6);
                assert!(!grassy(p), "grass under paving at {:.1}, {:.1}", p[0], p[1]);
            }
            continue;
        }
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
/// parade read KEBAB KING, KEBAB KING; the shuttered ones showed one graffiti over and over), nor
/// two takeaways.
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
            if !crate::town::shopfronts::neighbours_ok(super::row_shop(n, i as u32), super::row_shop(n, k)) {
                same.push((p.x, p.z));
            }
        }
    }
    assert!(pairs > 100, "only {pairs} shops beside shops");
    assert!(same.is_empty(), "the same front, or two takeaways, side by side at {same:?}");
}

/// Where the shop fronts of the single-shop plots are: how many of each front in each district
/// (the High Street apart), and the first few of each with a point on the pavement before it and
/// the way it faces, for framing a shot (`harness/scenarios/shopfronts.hw`). Prints only:
/// `cargo test -p chore_map --release shop_fronts_where -- --ignored --nocapture`.
#[test]
#[ignore]
fn shop_fronts_where() {
    use std::collections::BTreeMap;
    let n = crate::roads::net();
    let mut count: BTreeMap<(usize, String), usize> = BTreeMap::new();
    let mut seen: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (i, p) in n.plots.iter().enumerate() {
        if p.kind != crate::roads::layout::PlotKind::Shop {
            continue;
        }
        let s = super::row_shop(n, i as u32);
        let road = n.names.get(n.edges[p.edge as usize].name as usize).cloned().unwrap_or_default();
        let district = n.layout.districts.get(p.district as usize).map_or("-".to_string(), |d| d.name.clone());
        let at = if road == "High Street" { "High Street".to_string() } else { district.clone() };
        *count.entry((s, at)).or_default() += 1;
        // the front's middle is 3 m along from the plot's left-hand end; stand 6 m out
        let (cx, cz) = (p.x, p.z);
        let yaw = (-p.nx).atan2(-p.nz).to_degrees();
        seen.entry(s).or_default().push(format!("({cx:.1}, {cz:.1}) out ({:.2}, {:.2}) yaw {yaw:.0} {road} / {district}", -p.nx, -p.nz));
    }
    for ((s, at), c) in &count {
        println!("front {s:2} {at}: {c}");
    }
    for (s, v) in &seen {
        println!("front {s:2}:");
        for l in v.iter().take(12) {
            println!("    {l}");
        }
    }
}

/// The tiles over the town and the named places' sites: every district's box and every site,
/// as tile numbers.
pub(crate) fn town_tiles() -> Vec<(i32, i32)> {
    use super::*;
    let n = roads::net();
    let mut v = vec![];
    let mut add_box = |x0: f32, z0: f32, x1: f32, z1: f32| {
        let (a, b) = crate::grid::cell_of(x0, z0);
        let (c, d) = crate::grid::cell_of(x1, z1);
        for j in b..=d {
            for i in a..=c {
                v.push((i, j));
            }
        }
    };
    for d in &n.layout.districts {
        add_box(d.bb.0, d.bb.1, d.bb.2, d.bb.3);
    }
    for pl in &n.layout.places {
        add_box(pl.x - 50.0, pl.z - 50.0, pl.x + 50.0, pl.z + 50.0);
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Builds the tiles on all the machine's threads: (tile, what it holds).
pub(crate) fn build_tiles(tiles: &[(i32, i32)]) -> Vec<((i32, i32), Cell)> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = tiles.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        let hs: Vec<_> = tiles.chunks(chunk).map(|ch| s.spawn(move || ch.iter().map(|&(i, j)| ((i, j), gen_cell(i, j).0)).collect::<Vec<_>>())).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// No shop front stands beside the same front (V43): next to each other along a row, facing the
/// same way, wherever the row's parades and single shops meet. (The lists in `shopfronts.rs`
/// keep a parade's own fronts apart; this is the town as built.) Also counts the empty shops.
#[test]
fn no_shop_front_twice_side_by_side() {
    let tiles = roadside_tiles();
    let _ = build_tiles(&tiles);
    let mut v = crate::town::FRONTS.lock().unwrap().clone();
    // (other tests build the same tiles: the same bay is one front)
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    v.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 0.1);
    let mut bad = vec![];
    for (i, a) in v.iter().enumerate() {
        for b in &v[i + 1..] {
            let d = (a.0 - b.0).hypot(a.1 - b.1);
            if a.4 == b.4 && d < 7.0 && a.2 * b.2 + a.3 * b.3 > 0.9 {
                bad.push(format!("front {} twice side by side at {:.1}, {:.1} and {:.1}, {:.1}", a.4, a.0, a.1, b.0, b.1));
            }
        }
    }
    let empty = v.iter().filter(|f| f.4 == crate::tex::F_SHOP_SHUT).count();
    println!("{} shop fronts, {empty} of them empty; {} the same as the one beside them", v.len(), bad.len());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// No named place's site is paved over a road or its pavement: each landmark's square is moved
/// clear of every road's corridor and every roundabout, generated streets included
/// (`layout::resite`), and where it could be moved nowhere clear only the part of it off the
/// roads is paved and kerbed (`site_paving`). (Not the station's: railway land, grass round what
/// `station.rs` builds.) The Post Office's site reached across Dorman Street, The Miners Arms'
/// stood across School Lane (P26).
#[test]
fn every_named_site_is_paved_off_the_roads() {
    use super::*;
    let n = roads::net();
    let mut bad = vec![];
    let mut clipped = vec![];
    for pl in n.layout.places.iter().filter(|p| p.half > 0.0 && !site_unpaved(&p.kind)) {
        let f = F::facing(pl.x, pl.z, pl.face);
        let (paving, kerbs) = site_paving(n, pl);
        if paving.len() > 1 {
            clipped.push(pl.name.clone());
        }
        let mut worst = (f32::MAX, [0.0; 2]);
        let pts = paving.iter().flat_map(|r| r.iter().copied()).chain(kerbs.iter().flat_map(|k| [k.0, k.1]));
        for (u, v) in pts {
            let (x, z) = f.p(u, v);
            let c = n.clearance([x, z], |_| true, |c| c.corridor());
            if c < worst.0 {
                worst = (c, [x, z]);
            }
        }
        if worst.0 < -SITE_SLACK - 0.01 {
            let hit = n.nearest(worst.1[0], worst.1[1], 30.0).map(|h| (n.name(h.edge).to_string(), n.edges[h.edge as usize].class, n.edges[h.edge as usize].gen));
            println!("{} ({}) at {:.0}, {:.0}: paved {:.2} m over the road at {:.1}, {:.1} {:?}", pl.name, pl.kind, pl.x, pl.z, -worst.0, worst.1[0], worst.1[1], hit);
            bad.push(pl.name.clone());
        }
    }
    println!("paved only off the roads: {clipped:?}");
    assert!(bad.is_empty(), "{} sites paved over a road: {bad:?}", bad.len());
    // the Post Office is clear of Dorman Street and the High Street, and paved whole
    let po = n.layout.places.iter().find(|p| p.kind == "postoffice").unwrap();
    assert_eq!(site_paving(n, po).0.len(), 1, "the Post Office's site is not clear");
}

/// No site's paving lies in a carriageway, and none lies under the builder's own surfaces: each
/// named place's site built alone (`build_site`), every triangle of its surfaces (paving, kerb,
/// a car park's tarmac, a garden's grass, a bowling green) whose middle is within a road's
/// carriageway by more than a hand's breadth (`Net::clearance` to the kerb line `Class::half`)
/// is a shard of the site over the road; and a triangle of its paving whose middle is under the
/// tarmac or grass the builder laid a centimetre or two above it crosses that where the ground
/// bends (the Drovers Arms by Carr Lane: lobes and loose triangles of paving through the car
/// park, its bay lines cut off; `town/sitepave.rs`). Every site is looked at; those a road comes
/// near are named (P26's: St Hilda's, the Wagon and Horses, Savemore, Whinney Garth Shops, the
/// Drovers Arms, Langrigg School, The Miners Arms, and those beside a road's pavement).
#[test]
fn no_site_paving_lies_in_a_carriageway() {
    use super::*;
    let n = roads::net();
    let mut bad = vec![];
    let mut seen = vec![];
    for (k, pl) in n.layout.places.iter().enumerate().filter(|(_, p)| p.half > 0.0 && !site_unpaved(&p.kind)) {
        let f = F::facing(pl.x, pl.z, pl.face);
        let h = pl.half;
        let near = (0..=16).any(|i| {
            (0..=16).any(|j| {
                let (x, z) = f.p(h * (i as f32 / 8.0 - 1.0), h * (j as f32 / 8.0 - 1.0));
                n.clearance([x, z], |_| true, |c| c.corridor()) < 2.0
            })
        });
        if near {
            seen.push(pl.name.clone());
        }
        let (ci, cj) = cell_of(pl.x, pl.z);
        let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
        build_site(&mut g, n, k);
        let (mut road, mut worst) = (0usize, (0.0f32, [0.0f32; 2]));
        let (mut paving, mut tops): (Vec<V3>, Vec<[V3; 3]>) = (vec![], vec![]);
        for (t, geo) in &g.p.tex {
            if ![T_PAVE, T_CONCRETE, T_TARMAC, T_GRASS, T_FIELD].contains(t) {
                continue;
            }
            for tri in &geo.t {
                let v = tri.0.map(|k| geo.v[k as usize].position);
                let c = (v[0] + v[1] + v[2]) / 3.0;
                if (v[1] - v[0]).cross(&(v[2] - v[0])).norm() < 1e-6 {
                    continue;
                }
                let d = n.clearance([c.x, c.z], |_| true, |c| c.half());
                if d < -0.25 {
                    road += 1;
                    if d < worst.0 {
                        worst = (d, [c.x, c.z]);
                    }
                }
                let up = c.y - ground_y(c.x, c.z);
                if *t == T_PAVE && (PAVE_Y - 0.05..PAVE_Y + 0.025).contains(&up) {
                    paving.push(c);
                } else if matches!(*t, T_TARMAC | T_GRASS | T_FIELD) && (PAVE_Y + 0.005..PAVE_Y + 0.2).contains(&up) {
                    tops.push(v);
                }
            }
        }
        let under = |p: &V3, t: &[V3; 3]| {
            let s = |a: V3, b: V3| (b.x - a.x) * (p.z - a.z) - (b.z - a.z) * (p.x - a.x);
            let k = [s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0])];
            k.iter().all(|x| *x > 0.0) || k.iter().all(|x| *x < 0.0)
        };
        let lapped: Vec<&V3> = paving.iter().filter(|p| tops.iter().any(|t| under(p, t))).collect();
        if road > 0 {
            println!("{}: {road} triangles of the site in the carriageway, the worst {:.2} m in at {:.1}, {:.1}", pl.name, -worst.0, worst.1[0], worst.1[1]);
            bad.push(format!("{} (road)", pl.name));
        }
        if !lapped.is_empty() {
            println!("{}: {} of {} triangles of paving under its own tarmac or grass, one at {:.1}, {:.1}", pl.name, lapped.len(), paving.len(), lapped[0].x, lapped[0].z);
            bad.push(format!("{} (under)", pl.name));
        }
    }
    println!("sites a road comes near: {seen:?}");
    assert!(seen.iter().any(|s| s == "The Drovers Arms"), "the Drovers Arms is not among the sites by a road");
    assert!(bad.is_empty(), "{} sites paved into a carriageway or under themselves: {bad:?}", bad.len());
}

/// The sites a road comes onto, drawn in letters (`cargo test ... site_paving_map -- --ignored
/// --nocapture`): `#` paved, `C` carriageway, `p` pavement or verge, `.` the rest; the front is
/// the top row.
#[test]
#[ignore]
fn site_paving_map() {
    use super::*;
    let n = roads::net();
    for pl in n.layout.places.iter().filter(|p| p.half > 0.0 && !site_unpaved(&p.kind)) {
        let f = F::facing(pl.x, pl.z, pl.face);
        let (paving, _) = site_paving(n, pl);
        if paving.len() <= 1 {
            continue;
        }
        println!("{} ({}) at {:.1}, {:.1} face {:.2}, {:.2}", pl.name, pl.kind, pl.x, pl.z, pl.face[0], pl.face[1]);
        let h = pl.half;
        for j in 0..32 {
            let mut s = String::new();
            for i in 0..32 {
                let (u, v) = (-h + (i as f32 + 0.5) * h / 16.0, -h + (j as f32 + 0.5) * h / 16.0);
                let (x, z) = f.p(u, v);
                let inside = |r: &Vec<(f32, f32)>| {
                    let m = r.len();
                    let s: Vec<f32> = (0..m).map(|k| {
                        let (a, b) = (r[k], r[(k + 1) % m]);
                        (b.0 - a.0) * (v - a.1) - (b.1 - a.1) * (u - a.0)
                    }).collect();
                    s.iter().all(|x| *x >= 0.0) || s.iter().all(|x| *x <= 0.0)
                };
                let ch = if paving.iter().any(inside) {
                    '#'
                } else if n.clearance([x, z], |_| true, |c| c.half()) < 0.0 {
                    'C'
                } else if n.clearance([x, z], |_| true, |c| c.corridor()) < 0.0 {
                    'p'
                } else {
                    '.'
                };
                s.push(ch);
            }
            println!("  {s}");
        }
    }
}

/// No building stands in a road or on its pavement: every solid box of the town at least
/// 2.5 m each way and 2.5 m tall (a house, a shop, a landmark, a shed) keeps out of every
/// road's corridor (`Class::corridor`, the back of the pavement) and every roundabout. A gable
/// of the shops by the Post Office stood across the High Street's pavement to the kerb (P26).
#[test]
fn no_building_stands_on_a_road_or_its_pavement() {
    use super::*;
    let n = roads::net();
    let cells = build_tiles(&town_tiles());
    let mut bad = vec![];
    let mut count = 0;
    for (t, c) in &cells {
        let mut boxes: Vec<(P, P, f32, f32, f32)> = c.obbs.iter().map(|o| ([o.cx, o.cz], [o.ax, o.az], o.hx, o.hz, o.h)).collect();
        boxes.extend(c.colliders.iter().map(|k| ([(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5], [1.0, 0.0], (k.max_x - k.min_x) * 0.5, (k.max_z - k.min_z) * 0.5, k.h)));
        for (o, a, hx, hz, h) in boxes {
            if hx < 1.25 || hz < 1.25 || h - crate::world::ground_y(o[0], o[1]) < 2.5 {
                continue;
            }
            count += 1;
            let b = [-a[1], a[0]];
            let mut worst = (f32::MAX, o);
            // a grid over it, 0.3 m in from its sides
            for i in 0..=6 {
                for j in 0..=6 {
                    let (u, v) = ((hx - 0.3) * (i as f32 / 3.0 - 1.0), (hz - 0.3) * (j as f32 / 3.0 - 1.0));
                    let p = add(o, add(mul(a, u), mul(b, v)));
                    let c = n.clearance(p, |_| true, |c| c.corridor());
                    if c < worst.0 {
                        worst = (c, p);
                    }
                }
            }
            // (a terraced house's front corner on the inside of a bend may touch the back of the
            // pavement by a hand's breadth, as `layout::plot_ok` lets it)
            if worst.0 < -0.25 {
                bad.push((worst.0, worst.1, *t, hx, hz, h, o));
            }
        }
    }
    bad.sort_by(|a, b| a.0.total_cmp(&b.0));
    for b in &bad {
        let hit = n.nearest(b.1[0], b.1[1], 30.0).map(|h| (n.name(h.edge).to_string(), n.edges[h.edge as usize].class));
        // what it belongs to: the plot or the named place's site it stands in
        let owner = n.plots_in(b.6[0] - 40.0, b.6[1] - 40.0, b.6[0] + 40.0, b.6[1] + 40.0)
            .into_iter().map(|i| &n.plots[i as usize]).find(|p| roads::poly_contains(&p.corners(), b.6))
            .map(|p| format!("{:?} of {}", p.kind, if p.edge == u32::MAX { n.layout.places[p.place as usize].name.clone() } else { n.name(p.edge).to_string() }));
        let owner = owner.or_else(|| n.layout.places.iter().filter(|p| p.half > 0.0).find(|p| roads::poly_contains(&roads::layout::site_corners(p), b.6)).map(|p| format!("{} at {:.1}, {:.1} facing {:.2}, {:.2}", p.name, p.x, p.z, p.face[0], p.face[1])));
        println!("{:.2} m in at {:.1}, {:.1} (tile {:?}, box {:.1} x {:.1} about {:.1}, {:.1}, top {:.1}) road {:?}, {}", -b.0, b.1[0], b.1[1], b.2, b.3 * 2.0, b.4 * 2.0, b.6[0], b.6[1], b.5, hit, owner.unwrap_or_default());
    }
    println!("{} tiles, {count} buildings, {} in a road", cells.len(), bad.len());
    assert!(bad.is_empty(), "{} buildings stand in a road or on its pavement", bad.len());
}

/// Every sign and post keeps off the carriageway and out of the junctions: over every tile
/// anything is stood beside a road in (`roadside_tiles`), each solid thing no more than 3 m long that is not a building (a fingerpost, a name plate, a lamp, a
/// signal, a telephone pole, a road sign, a cabinet, a railing panel), standing 1 m or more, is
/// 0.25 m or more from every kerb of a road that traffic uses and outside every junction
/// (`Net::clearance`: a roundabout's ring, the rim of a plain junction). A fingerpost stood in the middle of the junction at the
/// foot of Staithe Bank and Sophi's van drove through it (P28).
#[test]
fn every_sign_and_post_keeps_off_the_carriageway() {
    use super::*;
    let n = roads::net();
    let cells = build_tiles(&roadside_tiles());
    let mut bad = vec![];
    let mut count = 0;
    for (t, c) in &cells {
        let mut boxes: Vec<(P, P, f32, f32, f32)> = c.obbs.iter().map(|o| ([o.cx, o.cz], [o.ax, o.az], o.hx, o.hz, o.h)).collect();
        boxes.extend(c.colliders.iter().map(|k| ([(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5], [1.0, 0.0], (k.max_x - k.min_x) * 0.5, (k.max_z - k.min_z) * 0.5, k.h)));
        for (o, a, hx, hz, h) in boxes {
            // (a sign or a post, a railing panel or a cabinet: not a building, nor a wall, nor a
            // short length of a yard wall, `Gen::yard_wall`, 0.22 m thick and 1.8 to 1.9 m tall)
            let tall = h - crate::world::ground_y(o[0], o[1]);
            let yard_wall = (hx.min(hz) - 0.11).abs() < 0.005 && (1.7..2.0).contains(&tall);
            if (hx >= 1.25 && hz >= 1.25) || hx.max(hz) > 1.5 || tall < 1.0 || yard_wall {
                continue;
            }
            count += 1;
            let b = [-a[1], a[0]];
            let mut worst = (f32::MAX, o);
            let (ni, nj) = ((hx / 0.5).ceil().max(1.0) as i32, (hz / 0.5).ceil().max(1.0) as i32);
            for i in -ni..=ni {
                for j in -nj..=nj {
                    let p = add(o, add(mul(a, hx * i as f32 / ni as f32), mul(b, hz * j as f32 / nj as f32)));
                    let c = n.clearance(p, |e| e.class.traffic(), |c| c.half());
                    if c < worst.0 {
                        worst = (c, p);
                    }
                }
            }
            if worst.0 < 0.2 {
                bad.push((worst.0, worst.1, *t, hx, hz, h - crate::world::ground_y(o[0], o[1])));
            }
        }
    }
    bad.sort_by(|a, b| a.0.total_cmp(&b.0));
    for b in &bad {
        let hit = n.nearest(b.1[0], b.1[1], 30.0).map(|h| (n.name(h.edge).to_string(), n.edges[h.edge as usize].class));
        // (and the roads it stands beside, the one it was put along among them)
        let mut beside: Vec<String> = vec![];
        n.segs_near(b.1[0], b.1[1], 16.0, |e, _| {
            let ed = &n.edges[e as usize];
            let s = format!("{} ({:?}{})", n.name(e), ed.class, if ed.gen { ", generated" } else { "" });
            if !beside.contains(&s) {
                beside.push(s);
            }
        });
        println!("{:.2} m from the kerb at {:.1}, {:.1} (tile {:?}, box {:.2} x {:.2}, {:.1} tall) road {:?}, beside {beside:?}", b.0, b.1[0], b.1[1], b.2, b.3 * 2.0, b.4 * 2.0, b.5, hit);
    }
    println!("{} tiles, {count} posts and signs, {} in a road", cells.len(), bad.len());
    assert!(bad.is_empty(), "{} signs and posts stand in a road", bad.len());
}

/// Every tile anything is stood beside a road in: the town's (`town_tiles`), and every tile
/// that a road with pavements, street lamps or cars at its kerbs runs through or beside (the
/// bypass, the A-roads into town, the villages' streets, the lanes past the farms). Cars are left
/// at the kerbs of a road with a parking line (`Class::parking`) and of a main road
/// (`sim::parking::kerb_off`, in `chore_core`).
pub(crate) fn roadside_tiles() -> Vec<(i32, i32)> {
    use super::*;
    let n = roads::net();
    let mut v = town_tiles();
    for (e, ed) in n.edges.iter().enumerate() {
        let e = e as u32;
        let kerb_cars = ed.class.parking().is_some() || ed.class == crate::roads::Class::Main;
        if ed.class.pavement() <= 0.0 && lamp_spots(n, e).is_empty() && !kerb_cars {
            continue;
        }
        for p in &ed.pts {
            let l = 9.0 + ed.class.corridor();
            for (x, z) in [(p[0] - l, p[1] - l), (p[0] + l, p[1] - l), (p[0] - l, p[1] + l), (p[0] + l, p[1] + l)] {
                v.push(crate::grid::cell_of(x, z));
            }
        }
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// Nothing stands in a carriageway, over every tile anything is stood beside a road in
/// (`roadside_tiles`): no bin, postbox, noticeboard or bench (each its own reach off every kerb of
/// a road traffic uses and out of every junction, `Net::clearance`), no car left in a car park
/// or a yard (its whole outline) (the cars at the kerb: `sim::parking::tests`, in `chore_core`;
/// a lamp, a sign, a post: `every_sign_and_post_keeps_off_the_carriageway`).
/// The Quarry's roads renumbered the edges and a lamp of a terrace stood 0.1 m into Seam Row by
/// its junction (`lamp_spots` now takes the other side, or none).
#[test]
fn nothing_stands_in_a_carriageway() {
    use super::*;
    use crate::world::PropKind;
    let n = roads::net();
    let tiles = roadside_tiles();
    let cells = build_tiles(&tiles);
    let traffic = |e: &roads::Edge| e.class.traffic();
    let mut bad: Vec<String> = vec![];
    let (mut props, mut parked) = (0, 0);
    let outline = |x: f32, z: f32, h: f32, len: f32, w: f32| {
        let (f, s) = ([h.sin(), h.cos()], [h.cos(), -h.sin()]);
        let mut v = vec![];
        for i in -2..=2 {
            for j in [-1.0f32, 0.0, 1.0] {
                v.push(add([x, z], add(mul(f, len * 0.5 * i as f32 / 2.0), mul(s, w * 0.5 * j))));
            }
        }
        v
    };
    for (t, c) in &cells {
        for p in &c.props {
            if !matches!(p.kind, PropKind::Bin | PropKind::Postbox | PropKind::Board | PropKind::Bench) {
                continue;
            }
            props += 1;
            let r = p.kind.size().0;
            let cl = n.clearance([p.x, p.z], traffic, |c| c.half());
            if cl < r {
                bad.push(format!("{:?} {:.2} m into the road at {:.1}, {:.1} (tile {t:?}) {:?}", p.kind, r - cl, p.x, p.z, crate::world::street_at(p.x, p.z)));
            }
        }
        for &(x, z, h) in &c.parked {
            parked += 1;
            let worst = outline(x, z, h, 4.2, 1.7).into_iter().map(|q| n.clearance(q, traffic, |c| c.half())).fold(f32::MAX, f32::min);
            if worst < 0.0 {
                bad.push(format!("a parked car {:.2} m into the road at {x:.1}, {z:.1} (tile {t:?}) {:?}", -worst, crate::world::street_at(x, z)));
            }
        }
    }
    for b in &bad {
        println!("{b}");
    }
    println!("{} tiles: {props} bins, postboxes, boards and benches, {parked} cars parked off the road; {} in a road", cells.len(), bad.len());
    assert!(bad.is_empty(), "{} things stand in a carriageway", bad.len());
}

/// The near and far hash of each tile (`tile_hashes`), over the ordinary tiles and the
/// landmarks'. (The cars left at the kerb, `sim::parking::tests`, in `chore_core`.)
fn stable_tiles() -> Vec<(&'static str, u64, u64)> {
    let tiles: Vec<_> = TILES.iter().chain(crate::town::places::tests::TILES).copied().collect();
    tile_hashes(&tiles)
}

/// Run by `placement_is_stable_under_a_far_road` in a process of its own, with `roads::FAR_ROAD` put
/// before the network: prints each tile's hashes and the number of the edge under a point of the
/// High Street.
#[test]
#[ignore]
fn far_road_tile_hashes() {
    let n = crate::roads::net();
    println!("EDGE {} {}", n.edges.len(), n.nearest(-640.0, -556.0, 10.0).map_or(u32::MAX, |h| h.edge));
    for (name, a, b) in stable_tiles() {
        println!("TILE {name}|{a:016x}|{b:016x}");
    }
}

/// Placement does not hang on how the network's edges are numbered: with a road added 2.6 km
/// off before everything else in `network.txt` (`roads::FAR_ROAD`, in a process of its own), which
/// numbers every edge and junction afresh, every tile of the town and of the landmarks is built
/// the same, near and far (and the same cars are left at its kerbs:
/// `sim::parking::tests::kerb_cars_are_stable_under_a_far_road`). The Quarry's five roads
/// moved lamps, bins, postboxes and kerb cars all over the town, which hung on edge numbers;
/// they now draw on keys from where the edges are (`Net::ekey`, `nkey`, `plot_key`, `place_key`).
#[test]
fn placement_is_stable_under_a_far_road() {
    if std::env::var("CAG_TEST_NETWORK_BEFORE").is_ok() {
        return;
    }
    let here = stable_tiles();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "town::graph::tests::far_road_tile_hashes", "--ignored", "--nocapture", "--test-threads", "1"])
        .env("CAG_TEST_NETWORK_BEFORE", crate::roads::FAR_ROAD)
        .output()
        .expect("the test binary runs again");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "the run with the far road failed: {text} {}", String::from_utf8_lossy(&out.stderr));
    let n = crate::roads::net();
    // (libtest prints the test's name before what it prints, on the same line)
    let edge = text.lines().find_map(|l| l.split("EDGE ").nth(1)).unwrap_or_else(|| panic!("the far road's run did not say how its edges are numbered: {text}"));
    let (count, high) = edge.split_once(' ').unwrap();
    let here_high = n.nearest(-640.0, -556.0, 10.0).unwrap().edge;
    println!("edges {} -> {count}; the High Street's at the market {here_high} -> {high}", n.edges.len());
    assert!(count.parse::<usize>().unwrap() > n.edges.len() && high.parse::<u32>().unwrap() != here_high, "the far road numbered the edges afresh");
    let there: Vec<(String, u64, u64)> = text
        .lines()
        .filter_map(|l| l.strip_prefix("TILE "))
        .map(|l| {
            let v: Vec<&str> = l.split('|').collect();
            let x = |s: &str| u64::from_str_radix(s, 16).unwrap();
            (v[0].to_string(), x(v[1]), x(v[2]))
        })
        .collect();
    assert_eq!(there.len(), here.len());
    let mut moved = vec![];
    for (a, b) in here.iter().zip(&there) {
        assert_eq!(a.0, b.0);
        for (what, x, y) in [("near", a.1, b.1), ("far", a.2, b.2)] {
            if x != y {
                moved.push(format!("{} ({what})", a.0));
            }
        }
    }
    assert!(moved.is_empty(), "a road 2.6 km off changed these tiles: {moved:?}");
}

/// V31: no tree stands on or over a railway line. Every tile along both lines is built and each
/// tree's trunk (its collider: 0.6 m square, three metres or more tall) is measured to the
/// nearest line's middle; none is nearer than `RAIL_TREE_CLEAR` (the wood at Langby Moor grew
/// right across the Beckfoot Branch, a trunk between the rails).
#[test]
fn no_tree_stands_on_the_railway() {
    use crate::grid::cell_of;
    let n = crate::roads::net();
    let mut tiles = vec![];
    for r in &n.layout.rail {
        for p in &r.pts {
            for (dx, dz) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)] {
                tiles.push(cell_of(p[0] + dx, p[1] + dz));
            }
        }
    }
    tiles.sort_unstable();
    tiles.dedup();
    let mut near = vec![];
    let mut trees = 0;
    for (_, c) in build_tiles(&tiles) {
        for k in c.colliders.iter().filter(|k| ((k.max_x - k.min_x) - 0.6).abs() < 0.01 && ((k.max_z - k.min_z) - 0.6).abs() < 0.01) {
            let (x, z) = ((k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5);
            if k.h - crate::world::ground_y(x, z) < 3.0 {
                continue;
            }
            trees += 1;
            let d = n.layout.rail_dist([x, z], 50.0);
            if d < crate::town::RAIL_TREE_CLEAR - 0.05 {
                near.push((x, z, d));
            }
        }
    }
    println!("{} tiles along the railway, {trees} trees, {} too near the line", tiles.len(), near.len());
    assert!(trees > 100, "the woods along the line are still there ({trees})");
    assert!(near.is_empty(), "trees on the railway (x, z, metres from its middle): {near:?}");
}

/// Every turning head and every town road that simply stops has a kerb, as a street's side
/// has: the head's kerb face stands on its circle all the way round from one kerb of the street to
/// the other (`head_kerb`), and a road's end has one across its carriageway (`end_kerb`). (At
/// Langrigg School and by Whinney Garth Shops the head's tarmac met the pavement, and the site's
/// paving, with no kerb at all.)
#[test]
fn every_turning_head_and_road_end_is_kerbed() {
    use crate::roads::{left, NodeKind};
    use crate::tex::T_CONCRETE;
    use crate::town::graph::road_end_paved;
    let n = crate::roads::net();
    let mut ends = vec![];
    for (i, nd) in n.nodes.iter().enumerate() {
        let (e, at_b) = nd.out[0];
        let ed = &n.edges[e as usize];
        let want = match nd.kind {
            NodeKind::Head => true,
            NodeKind::End => road_end_paved(n, ed, [nd.x, nd.z]),
            _ => false,
        };
        if want {
            ends.push((i, crate::grid::cell_of(nd.x, nd.z), e, at_b));
        }
    }
    let mut tiles: Vec<(i32, i32)> = ends.iter().map(|t| t.1).collect();
    tiles.sort_unstable();
    tiles.dedup();
    let built: std::collections::HashMap<(i32, i32), crate::meshgen::Parts> = tiles.iter().map(|&(i, j)| ((i, j), gen_cell(i, j).1)).collect();
    let (mut heads, mut stops, mut bad) = (0, 0, vec![]);
    for &(ni, cell, e, at_b) in &ends {
        let nd = &n.nodes[ni];
        let ed = &n.edges[e as usize];
        let kerb: Vec<[f32; 2]> = built[&cell].tex.iter().filter(|(t, _)| *t == T_CONCRETE).flat_map(|(_, g)| g.v.iter().map(|v| [v.position.x, v.position.z])).collect();
        let ok = if nd.kind == NodeKind::Head {
            heads += 1;
            // on the circle all round, but for the street's mouth
            let (_, d) = ed.at(if at_b { ed.len - 1.0 } else { 1.0 });
            let d = if at_b { [-d[0], -d[1]] } else { d };
            let l = left(d);
            let phi = (ed.class.half() / nd.r).asin();
            (0..18).all(|k| {
                let a = phi + 0.05 + (std::f32::consts::TAU - 2.0 * phi - 0.1) * k as f32 / 17.0;
                let q = [nd.x + (d[0] * a.cos() + l[0] * a.sin()) * nd.r, nd.z + (d[1] * a.cos() + l[1] * a.sin()) * nd.r];
                // (the face's corners are about 2.8 m apart round the circle)
                kerb.iter().any(|v| (v[0] - q[0]).hypot(v[1] - q[1]) < 1.6 && ((v[0] - nd.x).hypot(v[1] - nd.z) - nd.r).abs() < 0.05)
            })
        } else {
            stops += 1;
            let (p, d) = ed.at(if at_b { ed.len } else { 0.0 });
            let l = left(d);
            let h = ed.class.half();
            [h, -h].iter().all(|o| kerb.iter().any(|v| (v[0] - (p[0] + l[0] * o)).hypot(v[1] - (p[1] + l[1] * o)) < 0.05))
        };
        if !ok {
            bad.push((format!("{:?}", nd.kind), n.name(e).to_string(), nd.x as i32, nd.z as i32));
        }
    }
    println!("{heads} turning heads, {stops} road ends");
    assert!(heads > 30 && stops > 10, "{heads} heads, {stops} ends");
    assert!(bad.is_empty(), "with no kerb: {bad:?}");
}

/// The field hedges stay cheap (`town/hedge.rs`): over a square of farmland tiles, the triangles
/// of their planting near to, from 85 m and from 200 m, a metre of hedge at each, and the far
/// map's ridges. Near is the leaf cards and a body nine points round; the middle distance must be
/// under a third of that, and far under a quarter of the middle.
#[test]
fn field_hedges_are_cheap() {
    let mut tris = [0usize; 3];
    let (mut far, mut solid) = (0usize, 0usize);
    let (ci0, cj0) = crate::grid::cell_of(-1300.0, 380.0);
    for cj in cj0..cj0 + 3 {
        for ci in ci0..ci0 + 3 {
            let (cell, parts) = gen_cell(ci, cj);
            for (l, v) in parts.veg.iter().enumerate() {
                tris[l] += v.iter().filter(|(t, _)| *t == crate::tex::T_HEDGEROW).map(|(_, g)| g.t.len()).sum::<usize>();
            }
            solid += cell.obbs.len();
            far += far_cell(ci, cj).soft.t.len();
        }
    }
    println!("field hedges over nine farmland tiles: triangles near / from 85 m / from 200 m {tris:?}, far map {far}, solid boxes {solid}");
    assert!(tris[0] > 0, "no hedges in the fields");
    assert!(tris[0] < 9 * 9000, "{tris:?}");
    assert!(tris[1] * 3 < tris[0] && tris[2] * 4 < tris[1], "{tris:?}");
}

/// No sheep is put down in a hedge or a wall, or so close to one that her body is in it: every
/// sheep of every tile over Whinney Ings (Cob Close's hedge and the fields round it, where one
/// stood in a hedge's face) and two stretches of farmland to the west, her nose, middle and rump
/// (0.6 m before and behind), 0.7 m round each (her body, and the sprays and brambles that
/// stand out of a hedge's face), clear of the solid boxes of her own tile and
/// the tiles round it (a hedge's are as wide as its body, `Gen::hedge_solid`).
#[test]
fn no_sheep_is_put_down_in_a_hedge() {
    let mut cells = std::collections::HashMap::new();
    let mut tiles = vec![];
    for (x, z) in [(-300.0f32, 300.0f32), (-1300.0, 380.0), (-1700.0, -700.0)] {
        let (ci, cj) = crate::grid::cell_of(x, z);
        for dj in -3..=3 {
            for di in -3..=3 {
                tiles.push((ci + di, cj + dj));
            }
        }
    }
    for t in &tiles {
        cells.entry(*t).or_insert_with(|| gen_cell(t.0, t.1).0);
    }
    let mut n = 0;
    for t in &tiles {
        for s in &cells[t].sheep {
            n += 1;
            for off in [0.6f32, 0.0, -0.6] {
                let (px, pz) = (s.x + s.yaw.sin() * off, s.z + s.yaw.cos() * off);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let Some(c) = cells.get(&(t.0 + di, t.1 + dj)) else { continue };
                        for o in &c.obbs {
                            let (dx, dz) = (px - o.cx, pz - o.cz);
                            let (lx, lz) = (dx * o.ax + dz * o.az, -dx * o.az + dz * o.ax);
                            assert!(!(lx.abs() < o.hx + 0.7 && lz.abs() < o.hz + 0.7), "a sheep in something solid at {px:.1}, {pz:.1}");
                        }
                    }
                }
            }
        }
    }
    assert!(n > 40, "only {n} sheep looked at");
}

/// No field hedge or wall runs on the railway or through a farmstead (integration F: the
/// hedgerows' builder, `field_boundaries`, keeps both the map leftovers' rail clearance and the
/// farms' exclusion). Every boundary run in the tiles along both lines stays `RAIL_HEDGE_CLEAR`
/// off the nearest line's middle, and every one round each farm stays out of its farmstead (and
/// the metre round it); the runs are found to a quarter of a metre, so they are asked every half
/// metre with 0.3 m to spare. And what is drawn: no vertex of a hedge's planting (`T_HEDGEROW`,
/// near) in those tiles comes nearer the line, or further into a farmstead, than the hedge's own
/// reach and its brambles and rounded ends allow.
#[test]
fn no_field_hedge_on_the_railway_or_in_a_farmstead() {
    use super::field_boundaries;
    use crate::town::RAIL_HEDGE_CLEAR;
    use crate::grid::cell_of;
    use crate::town::farm::in_farmstead;
    use crate::town::hedge::REACH;
    let (n, gr) = (crate::roads::net(), crate::roads::ground::ground());
    let lay = &n.layout;
    let runs_in = |x0: f32, z0: f32, x1: f32, z1: f32| {
        let mut pts = vec![];
        field_boundaries(n, gr, x0, z0, x1, z1, |b| {
            let (len, d) = (crate::roads::dist(b.p, b.q), crate::roads::unit(crate::roads::sub(b.q, b.p)));
            for &(a, e) in &b.runs {
                let k = ((e - a) / 0.5).ceil() as usize;
                pts.extend((0..=k).map(|i| crate::roads::add(b.p, crate::roads::mul(d, (a + (e - a) * i as f32 / k as f32).min(len)))));
            }
        });
        pts
    };
    let hedge_verts = |tiles: &[(i32, i32)]| -> Vec<[f32; 2]> {
        tiles.iter().flat_map(|&(ci, cj)| {
            let parts = gen_cell(ci, cj).1;
            parts.veg.first().map(|lod| lod.iter().filter(|(t, _)| *t == crate::tex::T_HEDGEROW).flat_map(|(_, g)| g.v.iter().map(|v| [v.position.x, v.position.z])).collect::<Vec<_>>()).unwrap_or_default()
        }).collect()
    };
    // along the railway
    let mut tiles = vec![];
    for r in &lay.rail {
        for p in &r.pts {
            for (dx, dz) in [(-12.0, -12.0), (12.0, -12.0), (-12.0, 12.0), (12.0, 12.0)] {
                tiles.push(cell_of(p[0] + dx, p[1] + dz));
            }
        }
    }
    tiles.sort_unstable();
    tiles.dedup();
    let cell = crate::grid::CELL;
    let mut on_rail = vec![];
    let mut asked = 0;
    for &(ci, cj) in &tiles {
        let (x0, z0) = (ci as f32 * cell, cj as f32 * cell);
        for c in runs_in(x0, z0, x0 + cell, z0 + cell) {
            asked += 1;
            if lay.rail_dist(c, RAIL_HEDGE_CLEAR) < RAIL_HEDGE_CLEAR - 0.3 {
                on_rail.push((c[0] as i32, c[1] as i32));
            }
        }
    }
    let near_rail: Vec<_> = hedge_verts(&tiles).into_iter().filter(|v| lay.rail_dist(*v, RAIL_HEDGE_CLEAR) < RAIL_HEDGE_CLEAR - REACH - 0.8).map(|v| (v[0] as i32, v[1] as i32)).collect();
    // round the farms
    let farms: Vec<_> = lay.places.iter().filter(|p| p.kind == "farm").map(|p| (p.x, p.z)).collect();
    let mut in_farm = vec![];
    let mut ftiles = vec![];
    for &(x, z) in &farms {
        for c in runs_in(x - 80.0, z - 80.0, x + 80.0, z + 80.0) {
            asked += 1;
            if in_farmstead(c, 1.0 - 0.3) {
                in_farm.push((c[0] as i32, c[1] as i32));
            }
        }
        let (ci, cj) = cell_of(x, z);
        ftiles.extend((-1..=1).flat_map(|dj| (-1..=1).map(move |di| (ci + di, cj + dj))));
    }
    ftiles.sort_unstable();
    ftiles.dedup();
    let in_farm_drawn: Vec<_> = hedge_verts(&ftiles).into_iter().filter(|v| in_farmstead(*v, 1.0 - REACH - 0.8)).map(|v| (v[0] as i32, v[1] as i32)).collect();
    println!("{} tiles along the railway, {} farms, {asked} points of boundary asked", tiles.len(), farms.len());
    assert!(farms.len() >= 4 && asked > 1000, "{} farms, {asked} points", farms.len());
    on_rail.dedup();
    in_farm.dedup();
    assert!(on_rail.is_empty(), "field boundaries on the railway at {on_rail:?}");
    assert!(near_rail.is_empty(), "hedge drawn on the railway at {:?}", &near_rail[..near_rail.len().min(20)]);
    assert!(in_farm.is_empty(), "field boundaries in a farmstead at {in_farm:?}");
    assert!(in_farm_drawn.is_empty(), "hedge drawn in a farmstead at {:?}", &in_farm_drawn[..in_farm_drawn.len().min(20)]);
}

/// Feet and wheels stand on the roads as the tiles draw them: over every tile of the town, at
/// points on what its roads and junctions lay (`edge_surface`, `node_surface`: carriageways,
/// pavements, estates' kerbed verges, the corners' paving, turning heads, road ends,
/// footpaths), the height people are put at (`footing`'s `Asker::Feet`) is the top drawn there to a
/// centimetre, wherever what is drawn has no step within 15 cm (by a kerb or at a seam either
/// height will do) and is no bridge's deck over the ground. And at the points on tarmac or
/// cobbles with nothing laid over them, the height a vehicle is put at (`footing`'s `Asker::Wheel`) is the
/// same top (the roads are driven along in `wheels::wheels_stand_on_the_roads_as_they_are_drawn`).
#[test]
fn feet_stand_on_the_roads_as_they_are_drawn() {
    use crate::grid::{cell_of, road_x, road_z, CELL};
    use crate::math::V3;
    use crate::roads::{Class, Surface};
    use crate::tex::{T_BINDER, T_COBBLE, T_GRASS, T_PAVE, T_SCAR, T_TARMAC};
    use crate::world::ground_y;
    use std::collections::{BTreeMap, HashMap};
    use std::rc::Rc;
    const WALKED: [usize; 6] = [T_TARMAC, T_BINDER, T_PAVE, T_GRASS, T_SCAR, T_COBBLE];
    let n = crate::roads::net();
    let gr = crate::roads::ground::ground();
    let (x0, z0, x1, z1) = n.nodes.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, nd| (b.0.min(nd.x), b.1.min(nd.z), b.2.max(nd.x), b.3.max(nd.z)));
    let (c0, c1) = (cell_of(x0, z0), cell_of(x1, z1));
    // what a tile's roads and junctions lay to be walked on, by texture (a stretch of road is
    // the tile's its middle is in, so a point near a tile's edge may be on the next one's)
    let lay = |ci: i32, cj: i32| -> Rc<Vec<(usize, [V3; 3])>> {
        let (tx, tz) = (road_x(ci), road_z(cj));
        let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
        for e in n.edges_in(tx - 14.0, tz - 14.0, tx + CELL + 14.0, tz + CELL + 14.0) {
            super::edges::edge_surface(&mut g, n, gr, e, tx, tz);
        }
        for ni in n.nodes_in(tx, tz, tx + CELL, tz + CELL) {
            if super::inside(tx, tz, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
                super::nodes::node_surface(&mut g, n, gr, ni);
            }
        }
        let mut v = vec![];
        for (t, geo) in g.p.tex.iter().filter(|(t, _)| WALKED.contains(t)) {
            for tri in &geo.t {
                let q = tri.0.map(|i| geo.v[i as usize].position);
                if ((q[1].x - q[0].x) * (q[2].z - q[0].z) - (q[2].x - q[0].x) * (q[1].z - q[0].z)).abs() > 1e-6 {
                    v.push((*t, q));
                }
            }
        }
        Rc::new(v)
    };
    let mut built: HashMap<(i32, i32), Rc<Vec<(usize, [V3; 3])>>> = HashMap::new();
    // by what is laid there: (points, within a centimetre, the worst and where)
    let mut kinds: BTreeMap<&str, (usize, usize, f32, [f32; 2])> = BTreeMap::new();
    let mut tiles = 0;
    let mut misses = vec![];
    // wheels: (points, within a centimetre, the worst and where)
    let mut wheels = (0usize, 0usize, 0.0f32, [0.0f32; 2]);
    for cj in c0.1..=c1.1 {
        built.retain(|k, _| k.1 >= cj - 1);
        for ci in c0.0..=c1.0 {
            let (tx, tz) = (road_x(ci), road_z(cj));
            for dj in -1..=1 {
                for di in -1..=1 {
                    built.entry((ci + di, cj + dj)).or_insert_with(|| lay(ci + di, cj + dj));
                }
            }
            let own = built[&(ci, cj)].clone();
            if !own.iter().any(|(t, _)| *t == T_PAVE) {
                continue;
            }
            tiles += 1;
            // everything drawn over the tile, in metre squares
            const M: usize = CELL as usize + 2;
            let mut grid: Vec<Vec<[V3; 3]>> = vec![vec![]; M * M];
            for dj in -1..=1 {
                for di in -1..=1 {
                    for (_, q) in built[&(ci + di, cj + dj)].iter() {
                        let (lx, hx) = (q.iter().map(|v| v.x).fold(f32::MAX, f32::min), q.iter().map(|v| v.x).fold(f32::MIN, f32::max));
                        let (lz, hz) = (q.iter().map(|v| v.z).fold(f32::MAX, f32::min), q.iter().map(|v| v.z).fold(f32::MIN, f32::max));
                        let i0 = ((lx - tx + 1.0).floor().max(0.0) as usize).min(M);
                        let i1 = ((hx - tx + 1.0).floor().max(-1.0) + 1.0).min(M as f32) as usize;
                        let k0 = ((lz - tz + 1.0).floor().max(0.0) as usize).min(M);
                        let k1 = ((hz - tz + 1.0).floor().max(-1.0) + 1.0).min(M as f32) as usize;
                        for k in k0..k1 {
                            for i in i0..i1 {
                                grid[k * M + i].push(*q);
                            }
                        }
                    }
                }
            }
            let top = |x: f32, z: f32| -> Option<f32> {
                let (i, k) = ((x - tx + 1.0).floor(), (z - tz + 1.0).floor());
                if i < 0.0 || k < 0.0 || i >= M as f32 || k >= M as f32 {
                    return None;
                }
                let mut best: Option<f32> = None;
                for [a, b, c] in &grid[k as usize * M + i as usize] {
                    let det = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
                    let s = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / det;
                    let u = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / det;
                    if s >= -1e-4 && u >= -1e-4 && s + u <= 1.0 + 1e-4 {
                        let y = a.y + (b.y - a.y) * s + (c.y - a.y) * u;
                        best = Some(best.map_or(y, |b: f32| b.max(y)));
                    }
                }
                best
            };
            for (t, v) in own.iter() {
                for w in [[1.0f32 / 3.0, 1.0 / 3.0], [0.7, 0.15], [0.15, 0.7], [0.15, 0.15]] {
                    let q = v[0] * w[0] + v[1] * w[1] + v[2] * (1.0 - w[0] - w[1]);
                    let (x, z) = (q.x, q.z);
                    if !(tx..tx + CELL).contains(&x) || !(tz..tz + CELL).contains(&z) {
                        continue;
                    }
                    let Some(drawn) = top(x, z) else { continue };
                    let even = [(0.15f32, 0.0f32), (-0.15, 0.0), (0.0, 0.15), (0.0, -0.15)].iter().all(|(dx, dz)| top(x + dx, z + dz).is_some_and(|y| (y - drawn).abs() < 0.03));
                    // (not where the land stands over it, nor on the promenade along the Front,
                    // which is laid over the road's edge)
                    let (fa, fb) = crate::world::front_range();
                    if !even || drawn - ground_y(x, z) > 1.5 || drawn < ground_y(x, z) || (x >= 168.0 && z > fa && z < fb) {
                        continue;
                    }
                    let (band, hit) = n.surface(x, z);
                    let path = hit.is_some_and(|h| n.edges[h.edge as usize].class == Class::Path);
                    let kind = match (*t, band) {
                        (T_PAVE, Surface::Carriageway) if path => "footpath",
                        (T_PAVE, Surface::Pavement | Surface::Verge) => "pavement",
                        (T_PAVE, _) => "corner paving, head, end",
                        (T_GRASS, Surface::Verge) => "kerbed verge",
                        (T_GRASS, _) => "island, corner verge",
                        (T_TARMAC | T_BINDER, Surface::Carriageway) => "carriageway",
                        (T_TARMAC | T_BINDER, _) => "junction",
                        _ => "worn path, alley",
                    };
                    // (a vehicle, on the carriageway where it is what shows)
                    if [T_TARMAC, T_BINDER, T_COBBLE].contains(t) && (q.y - drawn).abs() < 0.005 {
                        let off = footing::at(x, z, Asker::Wheel, Hint::NONE).y - drawn;
                        wheels.0 += 1;
                        if off.abs() < 0.01 {
                            wheels.1 += 1;
                        } else if off.abs() > wheels.2.abs() {
                            (wheels.2, wheels.3) = (off, [x, z]);
                        }
                    }
                    let off = footing::at(x, z, Asker::Feet, Hint::NONE).y - drawn;
                    let k = kinds.entry(kind).or_insert((0, 0, 0.0, [0.0; 2]));
                    k.0 += 1;
                    if off.abs() < 0.01 {
                        k.1 += 1;
                    } else {
                        if off.abs() > k.2.abs() {
                            (k.2, k.3) = (off, [x, z]);
                        }
                        misses.push((kind, off, x, z));
                    }
                }
            }
        }
    }
    println!("{tiles} tiles");
    for (kind, (all, good, worst, at)) in &kinds {
        println!("{kind}: {good} of {all} points within a centimetre; the worst stood {worst:+.3} off it at {:.2}, {:.2}", at[0], at[1]);
    }
    assert!(tiles > 300 && kinds["pavement"].0 > 100_000 && kinds["corner paving, head, end"].0 > 10_000 && kinds["footpath"].0 > 1_000, "{tiles} tiles, {kinds:?}");
    // (a handful of the 600,000 points, in the slivers where a road's strip meets a junction's
    // surface, may be a centimetre or two out)
    let (all, good) = kinds.values().fold((0, 0), |s, k| (s.0 + k.0, s.1 + k.1));
    assert!((all - good) * 10_000 < all, "{} of {all} points stood off what is drawn: {:?}", all - good, &misses[..misses.len().min(20)]);
    let far: Vec<_> = misses.iter().filter(|m| m.1.abs() > 0.02).collect();
    assert!(far.is_empty(), "stood more than 2 cm off what is drawn: {:?}", &far[..far.len().min(20)]);
    println!("wheels: {} of {} points of carriageway within a centimetre; the worst other stood {:+.3} off it at {:.2}, {:.2}", wheels.1, wheels.0, wheels.2, wheels.3[0], wheels.3[1]);
    assert!(wheels.0 > 100_000 && (wheels.0 - wheels.1) * 10_000 < wheels.0, "wheels: {wheels:?}");
    assert!(wheels.2.abs() < 0.02, "a vehicle stood {:+.3} off the carriageway drawn at {:.2}, {:.2}", wheels.2, wheels.3[0], wheels.3[1]);
    // and no junction lays anything further from its middle than `road_top` looks for it
    let r = super::JUNCTION_REACH;
    let out: Vec<u32> = (0..n.nodes.len() as u32)
        .filter(|&ni| {
            let (nd, t) = (&n.nodes[ni as usize], super::junction_tops(ni));
            !t.tris.is_empty() && (t.bb[0] < nd.x - r || t.bb[1] < nd.z - r || t.bb[2] > nd.x + r || t.bb[3] > nd.z + r)
        })
        .collect();
    assert!(out.is_empty(), "junctions laying surface beyond {r} m of their middle: {out:?}");
}

/// An `unadopted` road (`network.txt`; Meadow Way and Lapwing Close on Duck Pond Meadow) is
/// built as a developer's estate road before the council takes it on, and nothing else changes
/// with it: each of its stretches has lamp columns but no lit lamp (`lamp_spots` none, no light
/// in what the tile lays), not a line painted (no white or yellow in it, where Garth Road, the
/// street it leaves, has its centre line), its ironwork standing `IRON_PROUD` over the binder,
/// and it ends in a turning head; the roads round it are not unadopted.
#[test]
fn an_unadopted_road_is_built_bare_with_its_ironwork_proud() {
    use super::*;
    use crate::grid::{cell_of, road_x, road_z};
    use crate::meshgen::pal_uv;
    let (n, gr) = (roads::net(), ground::ground());
    let mut es: Vec<u32> = n.named_edges("Meadow Way");
    es.extend(n.named_edges("Lapwing Close"));
    assert!(es.len() >= 3, "Meadow Way and Lapwing Close: {es:?}");
    let garth = n.named_edges("Garth Road");
    assert!(!garth.is_empty() && garth.iter().all(|&e| !n.edges[e as usize].unadopted), "Garth Road is the council's");
    assert_eq!(n.edges.iter().filter(|e| e.unadopted).count(), es.len(), "only those two roads are unadopted");
    let heads = es.iter().flat_map(|&e| [n.edges[e as usize].a, n.edges[e as usize].b]).filter(|&k| n.nodes[k as usize].kind == NodeKind::Head).count();
    assert_eq!(heads, 2, "a turning head at the end of each road");
    // what a stretch's tile lays for it: paint (by its palette colour), lights, colliders
    let painted = |p: &crate::meshgen::Parts| p.solid.v.iter().filter(|v| [WHITE, YELLOW].iter().any(|&h| (v.tex_coord.x, v.tex_coord.y) == pal_uv(h))).count();
    let lay = |e: u32| {
        let ed = &n.edges[e as usize];
        let mut tiles: Vec<(i32, i32)> = ed.pts.iter().map(|p| cell_of(p[0], p[1])).collect();
        tiles.dedup();
        let mut g = crate::town::new_gen(tiles[0].0, tiles[0].1, crate::world::cell_kind(tiles[0].0, tiles[0].1));
        for &(ci, cj) in &tiles {
            super::edges::edge_surface(&mut g, n, gr, e, road_x(ci), road_z(cj));
        }
        g
    };
    let (mut columns, mut iron) = (0, 0);
    for &e in &es {
        assert!(n.edges[e as usize].unadopted, "{} is not unadopted", n.name(e));
        assert!(lamp_spots(n, e).is_empty(), "a lit lamp on {}", n.name(e));
        let g = lay(e);
        assert_eq!(painted(&g.p), 0, "lines painted on {}", n.name(e));
        assert!(g.p.lights.is_empty() && g.p.lamp.v.is_empty(), "a lamp lit on {}", n.name(e));
        let cols = lamp_columns(n, e);
        columns += cols.len();
        assert!(g.c.colliders.len() >= cols.len(), "{}: {} columns stood, {} colliders", n.name(e), cols.len(), g.c.colliders.len());
        // the lids stand proud of the binder: the highest point laid round each manhole cover
        // (out in its lane, clear of the kerbs) is IRON_PROUD over the road's profile and skin
        for (s, off, gully) in iron_spots(n, e) {
            iron += 1;
            if gully {
                continue;
            }
            let (p, d) = n.edges[e as usize].at(s);
            let q = add(p, mul(left(d), off));
            let top = g.p.solid.v.iter().filter(|v| (v.position.x - q[0]).hypot(v.position.z - q[1]) < 0.6).map(|v| v.position.y).fold(f32::MIN, f32::max);
            let want = gr.profile(n, e, s) + SKIN + IRON_PROUD;
            assert!((top - want).abs() < 0.01, "{}: the cover at {s:.1} stands at {top:.3}, not {want:.3}", n.name(e));
        }
    }
    assert!(columns >= 4 && iron >= 10, "{columns} columns, {iron} covers and gullies");
    // (and the street it leaves keeps its lines)
    assert!(garth.iter().any(|&e| painted(&lay(e).p) > 0), "Garth Road has lost its lines");
}

/// The ground never comes up through a carriageway: over every tile of the map, at points
/// inside every triangle of tarmac or cobbles the roads and junctions lay (`edge_surface`,
/// `node_surface`), the ground as drawn there (`world::ground_y`, the lattice's triangles) is no
/// higher than the highest the roads lay there, to a centimetre. (Where two roads meet on a slope, the one
/// climbing as the other falls, the ground graded to both came up through the tarmac at the
/// kerbs in jagged wedges round every corner: Jet Street, Langrigg Rows.)
#[test]
fn the_ground_never_comes_up_through_a_carriageway() {
    use crate::grid::{cell_of, road_x, road_z, CELL};
    use crate::math::V3;
    use crate::tex::{T_BINDER, T_COBBLE, T_CONCRETE, T_TARMAC};
    use crate::world::ground_y;
    use std::collections::{BTreeMap, HashMap};
    use std::rc::Rc;
    let n = crate::roads::net();
    let gr = crate::roads::ground::ground();
    let (x0, z0, x1, z1) = n.nodes.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, nd| (b.0.min(nd.x), b.1.min(nd.z), b.2.max(nd.x), b.3.max(nd.z)));
    let (c0, c1) = (cell_of(x0, z0), cell_of(x1, z1));
    // what a tile's roads and junctions lay, flat side up: (carriageway?, the triangle), and the
    // triangles by the two-metre square they are over
    struct Laid {
        tris: Vec<(bool, [V3; 3])>,
        at: HashMap<(i32, i32), Vec<usize>>,
    }
    let lay = |ci: i32, cj: i32| -> Rc<Laid> {
        let (tx, tz) = (road_x(ci), road_z(cj));
        let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
        for e in n.edges_in(tx - 14.0, tz - 14.0, tx + CELL + 14.0, tz + CELL + 14.0) {
            super::edges::edge_surface(&mut g, n, gr, e, tx, tz);
        }
        for ni in n.nodes_in(tx, tz, tx + CELL, tz + CELL) {
            if super::inside(tx, tz, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
                super::nodes::node_surface(&mut g, n, gr, ni);
            }
        }
        let mut l = Laid { tris: vec![], at: HashMap::new() };
        for (t, geo) in g.p.tex.iter().filter(|(t, _)| *t != T_CONCRETE) {
            for tri in &geo.t {
                let q = tri.0.map(|i| geo.v[i as usize].position);
                if ((q[1].x - q[0].x) * (q[2].z - q[0].z) - (q[2].x - q[0].x) * (q[1].z - q[0].z)).abs() < 1e-6 {
                    continue;
                }
                let k = l.tris.len();
                l.tris.push(([T_TARMAC, T_BINDER, T_COBBLE].contains(t), q));
                let (lx, hx) = (q.iter().map(|v| v.x).fold(f32::MAX, f32::min), q.iter().map(|v| v.x).fold(f32::MIN, f32::max));
                let (lz, hz) = (q.iter().map(|v| v.z).fold(f32::MAX, f32::min), q.iter().map(|v| v.z).fold(f32::MIN, f32::max));
                for j in (lz / 2.0).floor() as i32..=(hz / 2.0).floor() as i32 {
                    for i in (lx / 2.0).floor() as i32..=(hx / 2.0).floor() as i32 {
                        l.at.entry((i, j)).or_default().push(k);
                    }
                }
            }
        }
        Rc::new(l)
    };
    // the height of a triangle over a point, if it is over it
    let over_at = |q: &[V3; 3], x: f32, z: f32| -> Option<f32> {
        let (ax, az, bx, bz, cx, cz) = (q[1].x - q[0].x, q[1].z - q[0].z, q[2].x - q[0].x, q[2].z - q[0].z, x - q[0].x, z - q[0].z);
        let den = ax * bz - az * bx;
        let (u, v) = ((cx * bz - cz * bx) / den, (ax * cz - az * cx) / den);
        (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4).then(|| q[0].y + (q[1].y - q[0].y) * u + (q[2].y - q[0].y) * v)
    };
    // within two squares of the lattice of the ways of two roads whose lines there are more than
    // the ground is let down for them apart (`ground::SINK_MAX`), as a track along an A-road a
    // bank above it, or a slip road over the dual carriageway it leaves; or of the end of a
    // small bridge over a beck, whose channel the ground is not graded across
    let apart = |x: f32, z: f32| -> bool {
        let mut ys: Vec<(u32, f32, f32)> = vec![];
        let mut beck = false;
        n.segs_near(x, z, 16.0, |e, k| {
            let ed = &n.edges[e as usize];
            let (d, t) = crate::roads::seg_dist([x, z], ed.pts[k as usize], ed.pts[k as usize + 1]);
            if d < ed.class.corridor() + 2.0 * crate::roads::ground::STEP {
                let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
                beck |= [-1.0f32, 0.0, 1.0].iter().any(|k| gr.over_beck(e, s + k * crate::roads::ground::STEP * 1.5));
                match ys.iter_mut().find(|v| v.0 == e) {
                    Some(v) if d < v.1 => *v = (e, d, gr.profile(n, e, s)),
                    Some(_) => {}
                    None => ys.push((e, d, gr.profile(n, e, s))),
                }
            }
        });
        let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v.2), a.1.max(v.2)));
        beck || hi - lo > crate::roads::ground::SINK_MAX
    };
    let mut built: HashMap<(i32, i32), Rc<Laid>> = HashMap::new();
    // by the junction nearest: (points through, the worst, where)
    let mut through: BTreeMap<u32, (usize, f32, [f32; 2])> = BTreeMap::new();
    let (mut checked, mut stacked) = (0usize, 0usize);
    for cj in c0.1..=c1.1 {
        built.retain(|k, _| k.1 >= cj - 1);
        for ci in c0.0..=c1.0 {
            for dj in -1..=1 {
                for di in -1..=1 {
                    built.entry((ci + di, cj + dj)).or_insert_with(|| lay(ci + di, cj + dj));
                }
            }
            let near: Vec<Rc<Laid>> = (-1..=1).flat_map(|dj| (-1..=1).map(move |di| (ci + di, cj + dj))).map(|k| built[&k].clone()).collect();
            let own = built[&(ci, cj)].clone();
            for (_, q) in own.tris.iter().filter(|t| t.0) {
                // (a bridge's deck stands over the ground under it)
                if q.iter().any(|v| ground_y(v.x, v.z) < v.y - 1.0) {
                    continue;
                }
                // (in from each corner and along each side, where the ground came through at the
                // kerbs, and across the middle)
                const W: [[f32; 3]; 10] = [[0.96, 0.02, 0.02], [0.02, 0.96, 0.02], [0.02, 0.02, 0.96], [0.49, 0.49, 0.02], [0.02, 0.49, 0.49], [0.49, 0.02, 0.49], [0.6, 0.2, 0.2], [0.2, 0.6, 0.2], [0.2, 0.2, 0.6], [1.0 / 3.0; 3]];
                for w in W {
                    let (x, z) = (0..3).fold((0.0, 0.0), |a, k| (a.0 + q[k].x * w[k], a.1 + q[k].z * w[k]));
                    // the highest laid there
                    let cell = ((x / 2.0).floor() as i32, (z / 2.0).floor() as i32);
                    let y = near.iter().flat_map(|l| l.at.get(&cell).into_iter().flatten().filter_map(|&k| over_at(&l.tris[k].1, x, z))).fold(f32::MIN, f32::max);
                    // (where two roads are laid over each other more than a kerb apart, as where
                    // the bypass's slip roads leave it, no ground lies under both: that is the
                    // roads' fault, not the ground's, and is counted apart)
                    let lo = near.iter().flat_map(|l| l.at.get(&cell).into_iter().flatten().filter_map(|&k| over_at(&l.tris[k].1, x, z))).fold(f32::MAX, f32::min);
                    if y - lo > 0.25 || apart(x, z) {
                        stacked += 1;
                        continue;
                    }
                    {
                        checked += 1;
                        let over = ground_y(x, z) - y;
                        if over > 0.01 {
                            let near = n.nearest_node(x, z, 60.0).unwrap_or(u32::MAX);
                            let v = through.entry(near).or_insert((0, 0.0, [x, z]));
                            v.0 += 1;
                            if over > v.1 {
                                (v.1, v.2) = (over, [x, z]);
                            }
                        }
                    }
                }
            }
        }
    }
    let mut worst: Vec<_> = through.iter().collect();
    worst.sort_by(|a, b| b.1 .1.partial_cmp(&a.1 .1).unwrap());
    let list: Vec<String> = worst.iter().map(|(ni, (k, o, p))| format!("node {ni}: {k} points, {o:.3} m at ({:.1}, {:.1})", p[0], p[1])).collect();
    println!("{checked} points of carriageway ({stacked} more left out, roads over or beside each other too far apart, or a beck's bridge); the ground through it near {} junctions\n{}", through.len(), list.join("\n"));
    let list = &list[..list.len().min(25)];
    assert!(checked > 100_000, "{checked} points");
    assert!(through.is_empty(), "the ground comes up through the carriageway near {} junctions:\n{}", through.len(), list.join("\n"));
}

/// Pictures of junctions as the tiles draw them, from above at 8 px to the metre: what the roads
/// and junctions lay (`edge_surface`, `node_surface`, a lane's worn verge, `roadside::wear`) by
/// texture, the highest on top, the paint over it white, the kerbs' faces as dark lines, the
/// ground dark red where it is tarmac with nothing laid over it (and the square metres of that
/// printed). `harness/roads-picture.sh` writes them to `harness/out/roads/junction-*.png`, for
/// the places in `JUNCTION_PICTURES` and any `x,z[;x,z..]` in the environment's `JUNCTIONS`,
/// 30 m round each or `JUNCTION_R`.
#[test]
#[ignore]
fn junction_pictures() {
    use crate::grid::{cell_of, road_x, road_z, CELL};
    use crate::roads::picture::Image;
    use crate::roads::{cross, dist, sub, P};
    use crate::tex::{T_BANK, T_COBBLE, T_CONCRETE, T_GRASS, T_PAVE, T_SCAR, T_TARMAC};
    let n = crate::roads::net();
    let gr = crate::roads::ground::ground();
    let mut spots: Vec<(String, P)> = JUNCTION_PICTURES.iter().map(|(s, x, z)| (s.to_string(), [*x, *z])).collect();
    for p in std::env::var("JUNCTIONS").unwrap_or_default().split(';').filter(|s| !s.is_empty()) {
        let v: Vec<f32> = p.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        if let [x, z] = v[..] {
            spots.push((format!("{x:.0}_{z:.0}"), [x, z]));
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../harness/out/roads");
    std::fs::create_dir_all(&dir).unwrap();
    // (how far round each to draw: 30 m, or `JUNCTION_R`)
    let reach: f32 = std::env::var("JUNCTION_R").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
    for (name, c) in spots {
        #[allow(non_snake_case)]
        let R = reach;
        let (lo, hi) = (cell_of(c[0] - R - 20.0, c[1] - R - 20.0), cell_of(c[0] + R + 20.0, c[1] + R + 20.0));
        const S: f32 = 8.0;
        let mut im = Image::new(c[0] - R, c[1] - R, c[0] + R, c[1] + R, S);
        let mut top = vec![f32::MIN; im.w * im.h];
        let mut laid_top = vec![f32::MIN; im.w * im.h];
        let mut kerbs: Vec<[P; 2]> = vec![];
        let mut paint = vec![false; im.w * im.h];
        const PAINTED: u32 = 0xf4f4f0;
        // every triangle laid, each pixel the colour of the highest over it
        let mut draw = |im: &mut Image, q: [crate::math::V3; 3], col: u32, laid: bool| {
            let f = q.map(|v| [(v.x - (c[0] - R)) * S, (v.z - (c[1] - R)) * S]);
            let den = cross(sub(f[1], f[0]), sub(f[2], f[0]));
            if den.abs() < 1e-4 {
                return;
            }
            let (x0, x1) = (f.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor().max(0.0) as usize, (f.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil().max(0.0) as usize).min(im.w));
            let (y0, y1) = (f.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor().max(0.0) as usize, (f.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil().max(0.0) as usize).min(im.h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = [x as f32 + 0.5, y as f32 + 0.5];
                    let (b1, b2) = (cross(sub(p, f[0]), sub(f[2], f[0])) / den, cross(sub(f[1], f[0]), sub(p, f[0])) / den);
                    let b0 = 1.0 - b1 - b2;
                    if b0 < -1e-4 || b1 < -1e-4 || b2 < -1e-4 {
                        continue;
                    }
                    let h = q[0].y * b0 + q[1].y * b1 + q[2].y * b2;
                    let k = y * im.w + x;
                    if col == PAINTED {
                        paint[k] = true;
                        continue;
                    }
                    if laid {
                        laid_top[k] = laid_top[k].max(h);
                    }
                    if h > top[k] {
                        top[k] = h;
                        im.px[k * 3..k * 3 + 3].copy_from_slice(&[(col >> 16) as u8, (col >> 8) as u8, col as u8]);
                    }
                }
            }
        };
        for cj in lo.1..=hi.1 {
            for ci in lo.0..=hi.0 {
                let (tx, tz) = (road_x(ci), road_z(cj));
                let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
                for e in n.edges_in(tx - 14.0, tz - 14.0, tx + CELL + 14.0, tz + CELL + 14.0) {
                    super::edges::edge_surface(&mut g, n, gr, e, tx, tz);
                }
                for ni in n.nodes_in(tx, tz, tx + CELL, tz + CELL) {
                    if super::inside(tx, tz, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
                        super::nodes::node_surface(&mut g, n, gr, ni);
                    }
                }
                let mut ground = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
                super::terrain::ground_squares(&mut ground.p, ci, cj);
                // (and the wear of the country lanes over their edges, `roadside::wear`)
                for e in n.edges_in(tx - 14.0, tz - 14.0, tx + CELL + 14.0, tz + CELL + 14.0) {
                    super::roadside::wear(&mut g, n, gr, e, tx, tz);
                }
                let l = g.lift;
                for (laid, p) in [(false, &ground.p), (true, &g.p)] {
                    for (t, geo) in &p.tex {
                        // (the ground: red where it is tarmac, so that any of it that comes up
                        // through a pavement shows)
                        let col = match *t {
                            t if !laid && t == T_TARMAC => 0xc02020,
                            _ if !laid => 0xc8d8b0,
                            t if t == T_TARMAC => 0x55585c,
                            t if t == T_PAVE => 0xd8d2c4,
                            t if t == T_COBBLE => 0x9a7a5a,
                            t if t == T_GRASS => 0x7fae5a,
                            t if t == T_SCAR || t == T_BANK => 0xb09a70,
                            t if t == T_CONCRETE => 0xa0a0a0,
                            t if t == crate::tex::T_VERGE => 0x9cc040,
                            _ => 0x6a8aa8,
                        };
                        for tri in &geo.t {
                            let q = tri.0.map(|i| geo.v[i as usize].position).map(|v| if laid { crate::math::V3::new(v.x, v.y + l, v.z) } else { v });
                            let flat = q.map(|v| [v.x, v.z]);
                            if laid && *t == T_CONCRETE && cross(sub(flat[1], flat[0]), sub(flat[2], flat[0])).abs() < 1e-5 {
                                // a kerb's face: its foot along the ground
                                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                                    if dist(flat[a], flat[b]) > 0.05 && (q[a].y - q[b].y).abs() < 0.02 {
                                        kerbs.push([flat[a], flat[b]]);
                                    }
                                }
                            } else {
                                draw(&mut im, q, col, laid);
                            }
                        }
                    }
                }
                // the paint (what is drawn flat in a colour on the roads): white, over all
                let geo = &g.p.solid;
                for tri in &geo.t {
                    let q = tri.0.map(|i| geo.v[i as usize].position);
                    let flat = q.map(|v| [v.x, v.z]);
                    if cross(sub(flat[1], flat[0]), sub(flat[2], flat[0])).abs() > 1e-4 && q.iter().all(|v| (v.y - q[0].y).abs() < 0.3) {
                        draw(&mut im, q, PAINTED, false);
                    }
                }
            }
        }
        for k in (0..paint.len()).filter(|&k| paint[k]) {
            im.px[k * 3..k * 3 + 3].copy_from_slice(&[0xf4, 0xf4, 0xf0]);
        }
        for k in &kerbs {
            im.line(k, 0.12, 0x202020);
        }
        // (the ground left bare as tarmac, nothing laid over it: a dark band beside the road)
        let bare = (0..top.len()).filter(|&k| im.px[k * 3..k * 3 + 3] == [0xc0, 0x20, 0x20]).count() as f32 / (S * S);
        std::fs::write(dir.join(format!("junction-{name}.png")), im.png()).unwrap();
        // (how much of what the roads lay the ground comes up through, and by how much)
        let through: Vec<f32> = (0..top.len()).filter(|&k| laid_top[k] > f32::MIN && top[k] > laid_top[k]).map(|k| top[k] - laid_top[k]).collect();
        for k in (0..top.len()).filter(|&k| laid_top[k] > f32::MIN && top[k] > laid_top[k]) {
            im.px[k * 3..k * 3 + 3].copy_from_slice(&[0xff, 0x00, 0x00]);
            if std::env::var("JUNCTION_DEBUG").is_ok() && top[k] - laid_top[k] > 0.01 {
                let (px, pz) = (c[0] - R + ((k % im.w) as f32 + 0.5) / S, c[1] - R + ((k / im.w) as f32 + 0.5) / S);
                println!("  through at ({px:.2}, {pz:.2}) by {:.3}: laid {:.3} ground {:.3} exact {:.3}", top[k] - laid_top[k], laid_top[k], top[k], crate::world::ground_y(px, pz));
            }
        }
        std::fs::write(dir.join(format!("junction-{name}.png")), im.png()).unwrap();
        println!(
            "junction-{name}.png at ({:.1}, {:.1}): the ground through the road over {:.1} m2, by up to {:.3} m; bare tarmac ground {bare:.1} m2",
            c[0],
            c[1],
            through.len() as f32 / (S * S),
            through.iter().fold(0.0f32, |a, b| a.max(*b))
        );
    }
}

/// The junctions `junction_pictures` always draws.
#[cfg(test)]
const JUNCTION_PICTURES: &[(&str, f32, f32)] = &[("jet-alley", -1005.0, -453.3), ("jet-lamp", -999.3, -476.1), ("jet-alley-south", -993.6, -498.9)];
