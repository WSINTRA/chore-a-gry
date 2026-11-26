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
        // (nothing for a tile without planting, so those hash as they did before there was any)
        for (l, lod) in p.veg.iter().enumerate() {
            for (t, g) in lod {
                self.bytes(b"veg");
                self.n(l as i64);
                self.n(*t as i64);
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
            self.n(*t as i64);
            self.geo(g);
        }
        for l in &p.lights {
            self.bytes(format!("{:?}", l.kind).as_bytes());
            [l.pos.x, l.pos.y, l.pos.z].map(|x| self.m(x));
            [l.dir.x, l.dir.y, l.dir.z, l.power].map(|x| self.k(x));
            self.n(l.color as i64);
        }
        // (nothing for a tile without sliding doors either)
        for s in &p.sliders {
            self.bytes(b"slider");
            self.parts(&s.leaf);
            [s.at.x, s.at.y, s.at.z, s.travel, s.sense.x, s.sense.y, s.sense.z].map(|x| self.m(x));
            [s.dir.x, s.dir.z].map(|x| self.k(x));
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
            self.n(h.coat as i64 | (h.marks.0 as i64) << 8);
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
    ("the soft hour", -2452.0, -1410.0),
    ("raven gill lane deer track", -2430.0, -1470.0),
    // The Quarry's rock (`town/rock.rs`): the crag's west and east halves, the summit, the scree
    ("the quarry crag", -1960.0, 205.0),
    ("the quarry crag east", -1915.0, 215.0),
    ("the quarry summit", -1950.0, 255.0),
    ("the quarry scree", -1940.0, 140.0),
];

/// What each tile hashed to when this was written (see `check` to update it).
/// Re-blessed: P37 (`Gen::parade_backs`): howe bank estate's near tile, its parade's yard doors
/// and bins stood on the ground; its far stand-in as it was.
/// Re-blessed: P24/P26 (sites cleared of the streets, `layout::resite`, `site_paving`): start
/// (Whinney Garth Shops paved off Chapel Road; edge numbers after Langrigg Rows shift with The
/// Miners Arms, and lamps' sides with them; near and far), high street (the Wagon and Horses
/// paved off Chapel Street, the Post Office moved 4 m), staithe bank terraces (The Ship Launch
/// moved 8 m; near and far), the heights (edge numbers; near and far): each the town branch's
/// own hash.
/// Re-blessed: the new shop fronts (`town/shopfronts.rs`, `tex/fronts.rs`): howe bank estate's
/// near tile (Howe Bank Parade's fronts drawn from the estates' list, and what they put out:
/// the barber's pole, the bookies' swing boards); its far stand-in as it was.
/// Re-blessed: the takeaways (`shopfronts::takeaway`: Parmos and Cedar Grill joining the lists, no two takeaways
/// side by side): howe bank estate's near tile (Howe Bank Parade's fronts); far as it was.
/// Re-blessed (integration D): the third facade atlas's slot number moved from T_BUS + 1 to after
/// the named cast's atlases (T_CAST_MORE, merged first); with T_ATLAS3 put back at T_BUS + 1 this
/// near tile hashes to the shop branch's values exactly. Nothing else differs.
/// Re-blessed: The Quarry (roseberry.md R2-R19): start, the green, high street, staithe bank
/// terraces, the heights (near and far): five authored roads more renumber the edges, and the
/// lamps' sides, bins and postboxes hang on edge numbers; the fingerposts' new arm for The Quarry;
/// a lamp whose side stands in another road takes the other side (`lamp_spots`). blea rigg mine
/// (near): the mine's spoil heap, bank and trackbed (`rise`s) and Rigg Path to Mine Road.
/// Re-blessed (integration D, The Quarry over the rest): start, the green, high street, staithe
/// bank terraces, the heights and blea rigg mine hash to the Quarry branch's own values; howe bank
/// estate keeps the shop fronts' (the Quarry left it as it was).
/// Re-blessed: stable placement keys (`Net::ekey`, `nkey`, `plot_key`, `place_key`; harness/tasks/
/// map.md M16): what is placed by chance along a road, at a junction, on a plot or at a named
/// place draws on where it is instead of its number (the lamps' sides, bins and postboxes,
/// cabinets and telephone poles' side, zebras and bus stops, the kerb cars, the houses' kinds
/// along the estates (semis, rows of four or six, garage courts) and the terraces' corner shops,
/// the shops' fronts and floors, the flats' kind, the garden gates' side, the sites' and spots'
/// own draws, the country fingerposts), and plots are laid out edge by edge in the order of the
/// keys: start, the green, staithe bank terraces, the heights (near and far), high street, howe
/// bank estate, blea rigg mine (near). From here a road added elsewhere changes none of them
/// (`placement_is_stable_under_a_far_road`).
/// Re-blessed (integration D, stable placement keys over the rest): every tile the branch's own
/// value but howe bank estate near, whose parade takes its fronts from the shop fronts' estate
/// list keyed by `plot_key` (the value its author computed in a scratch merge, regenerated here).
/// Re-blessed: the garage doors (`Gen::garage_front`, `tex/garage.rs`): howe bank estate's near
/// tile, whose garage courts now have openings with brick reveals, doors from the doors' atlas and
/// T-handles in place of flat coloured boxes; its far stand-in as it was. Nothing else differs
/// (the random draws the old door colours took are still made).
/// Re-blessed (integration E, the garage doors over stable placement keys): howe bank estate near
/// only, the branch's own change (its lock-ups' openings and doors) on the keyed houses and fronts.
/// Re-blessed: V35 (`town/sitepave.rs`, a site paved only round its builder's own surfaces):
/// high street and howe bank estate near tiles (the sites built on them, the Post Office's and
/// Howe Bank Parade's, no longer paved under their yards, car parks and grass); the rest as they
/// were.
/// Re-blessed (integration E, the site paving over the garage doors): howe bank estate near, the
/// two branches' changes together (its garage courts' doors, its sites paved round their own
/// surfaces); high street and every far stand-in the site paving branch's own values.
/// Grown: the soft clocks (`clocks.rs`, `town/clocks.rs`): the soft hour (the clearing, its dead
/// oak, watches, stump and fallen limb, its trees taken out; far: the oak's grey pole) and raven
/// gill lane deer track (the tile north of it, where the deer track leaves the lane: the track's
/// pieces and the trees kept off it; far as before). Every other line as it was; hashing the 143
/// tiles from (-34, -20) to (-22, -10) before and after, only these two differ.
/// Re-blessed: V44, the signs lettered in the sign font (`signfont.rs`, smooth strokes in place
/// of a quad per 5 x 7 pixel): start, the green, high street and howe bank estate near, for the
/// street name plates, fingerposts and bus flags in them; their size and posts as before; far
/// stand-ins and every other tile as they were.
/// Re-blessed: V31 (no tree, hedge or wall on the railway, `Gen::tree_kind`, `RAIL_TREE_CLEAR`):
/// howe bank estate near only: the Beckfoot Branch runs through the tile, and a hedgerow tree
/// that stood 0.6 m off the track's middle and the field walls that ran across the line are gone
/// (the wall stops at `RAIL_HEDGE_CLEAR`); its turning heads and road ends lie in other tiles.
/// The rest as they were.
/// Re-blessed (integration F, the map leftovers over the sign font): howe bank estate near, both
/// branches' changes together (its plates and fingerposts in the sign font; no tree or field
/// wall on the Beckfoot Branch); every other line one branch's own value.
/// Re-blessed: the ground stood on is the ground drawn (`roads/tests_height.rs`): every near
/// tile, its ground's mixed squares now cut along the lattice square's diagonal and lying on its
/// two flat triangles, and whatever stands on `ground_y` moved by up to a few centimetres with it
/// (the smooth surface through the corners it was); the far stand-ins that stand on the ground
/// (their boxes, drums and walls) likewise.
/// Re-blessed (integration F, one ground height over the sign font, the clocks and the map
/// leftovers): start, the green, high street and howe bank estate near take both changes (the
/// lettering, and for howe bank the rail clearance, over the ground's two flat triangles a
/// square); the soft hour and raven gill lane deer track, near and far, are new on the ground
/// branch's lattice ground (their clearing, track and pole now stand on `lattice_y`); every other
/// line is the ground branch's own value.
/// Re-blessed: V36 and V40 (`signals.rs`). high street near: its signalled junction's heads
/// without the three glowing lenses baked in (the renderer lights one aspect, `render/signals.rs`)
/// and a solid stop line across each approach in place of the give-way lines. bypass bridge, near
/// and far: the dual's lamp that stood in the railway cutting under the bridge is gone (lamps,
/// poles and signs keep off the railway and out from under its bridges, `signals::off_railway`),
/// so its column and its pool of light on the far stand-in with it. The rest as they were.
/// Re-blessed (integration F, the signals over the cobs): high street near (the signals' unlit
/// heads and stop lines with the lettering and the lattice ground before) and bypass bridge near
/// and far (the lamp out of the railway cutting, on the lattice ground) take both changes; every
/// other line as it was.
/// Re-blessed: V45/V54 (`town/drystone.rs`, `places::cairn`): howe top near, its trig point's
/// windbreak (two ashlar blocks on a brick footing) now a battered dry-stone wall with coping on
/// edge, a tumbled length and a shelter off it, and the cairn a heap of loose stones; its far
/// stand-in and every other tile as they were.
/// Re-blessed (integration F, the moor pass over the light bar): howe top near, both changes (the
/// dry-stone windbreak and cairn; the lattice ground); every other line as it was.
/// Grown: The Quarry's tiles (the crag's west and east halves, the summit, the scree) added at
/// the end, as rebuilt in rugged limestone (`town/rock.rs`, roseberry.md R20); every other line
/// as it was. Against main before the rebuild they hashed: crag 0x22cc62be0574d5f3 /
/// 0xa20c45aaf4e1b7d1 (near, far: the blocks, beds and slabs for the broken face, its scree
/// skirt and colliders, the fallen blocks, pavement and boulders; the far stand-in the coarse
/// face for the boxes), crag east 0x4f3785ff114d34d2 / empty (near as the crag; far: the face's
/// stand-in now reaches into it), summit 0x7dee2b8e278e8e86 (near: the cap's pavement, boulders
/// and the pit's walls; far as it was), scree 0xbecde3f269fa3f27 (near: the fallen blocks; far
/// as it was).
/// Re-blessed (integration F, The Quarry's crag over the moor pass): the four quarry tiles are not
/// the crag branch's values, for three causes, each checked by a build: (1) the lattice ground
/// (main with the ground and crag branches alone gives every far value here exactly); (2)
/// T_LIMESTONE and T_LIMESTONE_TOP are slots 14 and 15 after T_PITCH here, not 1 and 2, and a
/// tile's hash takes in its texture ids (that tree with the two slots renumbered so gives the
/// crag, crag east and scree near values here exactly); (3) the summit's trig point has the moor
/// pass's cairn and the shelter wall of its `crowded` case in place of the old windbreak.
/// Re-blessed: V43 (the copy-paste on facades): the heights near (each tower's foot tagged on a
/// few bays from `tex/decals.rs`, picked by where the bay is, the bays' "NE" gone from the
/// texture) and howe bank estate near (Howe Bank Parade: its flats' buff or red brick picked by
/// where each is instead of every third bay, an agent's board on one flat over it at most, the
/// estates' list's second empty shop now the charity shop); far stand-ins and every other tile as
/// they were.
/// Re-blessed (integration F, the decals over the pop watcher): the heights and howe bank estate
/// near take both changes (the agents' boards and tags placed by where they are; the lattice
/// ground, and for howe bank the lettering and rail clearance); every other line as it was.
/// Re-blessed: the field hedges (`town/hedge.rs`, `tex/hedge.rs`): start, high street, howe bank
/// estate near (their garden hedges' leaf sprays moved from the trees' atlas to the hedges',
/// `Parts::veg`, matt; the sheep put down a little further from hedges and walls, `graze_ok`)
/// and bypass bridge near (its field hedges as hedgerows on the new atlas at three levels, field
/// gates, ditches, hedgerow oaks and ashes, footprint colliders); the far stand-ins of high
/// street, howe bank estate and bypass bridge, which hold a few field boundaries' far ridges
/// (`far_hedges`) where there were none. The green, staithe bank terraces, the heights, hare
/// ings, howe top and blea rigg mine as they were.
/// Re-blessed (integration F, the hedgerows over the rest): start, high street, howe bank estate
/// and bypass bridge near, and high street, howe bank estate and bypass bridge far, take both
/// changes (the shaped hedgerows near, the far map's hedge ridges; over the lattice ground, the
/// lettering, signals and rail clearance before); the soft hour and raven gill lane deer track,
/// near and far, likewise (the hedges round the pines' fields). The merge keeps the far ridges,
/// as the tile's hedges, off the railway and out of the farmsteads (`far_hedges`): without that,
/// howe bank estate far is 0x259b687607040f04, a ridge across the Beckfoot Branch. Every other
/// line as it was.
const GOLDEN: &[(&str, u64, u64)] = &[
    ("start", 0x0d80376f619653ab, 0xa88d215d2742d813),
    ("the green", 0x884b65ab6e1bd0a4, 0x6a22427e66cb412c),
    ("high street", 0xd73f16f21ee162fc, 0xac7d156488723ec9),
    ("staithe bank terraces", 0x72779d5cea299b82, 0xf97986198e3886c5),
    ("the heights", 0x496a7f33f1b9c1b1, 0xca97f32f223de009),
    ("howe bank estate", 0xae8f9d92936dd7df, 0xf55882629c5bbbe3),
    ("bypass bridge", 0xcfbebb31b6a5e5a9, 0x74276293fc31419d),
    ("hare ings", 0x3aed54e7022d2e80, 0x51522236395725a5),
    ("howe top", 0x82f9bba8e6adfb81, 0x51522236395725a5),
    ("blea rigg mine", 0x6926485b9dca033b, 0x51522236395725a5),
    ("the soft hour", 0xd6590184fd3d50a2, 0x39cb43bd39ff4abc),
    ("raven gill lane deer track", 0x1076a33f4c9deb49, 0x775fe7f65b8dc666),
    ("the quarry crag", 0x89fd312256861726, 0x12b4ab6065aa820a),
    ("the quarry crag east", 0xa9dd38bf092a72d5, 0xa0d9e48b9dc778d0),
    ("the quarry summit", 0x35f378ead8f1a886, 0x51522236395725a5),
    ("the quarry scree", 0xea5a2137d5118901, 0xa15948993fa4b83a),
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
/// `cargo test -p chore_core --release shop_fronts_where -- --ignored --nocapture`.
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
        let owner = n.plots_in(b.6[0] - 40.0, b.6[1] - 40.0, b.6[0] + 40.0, b.6[1] + 40.0).into_iter().map(|i| &n.plots[i as usize]).find(|p| roads::poly_contains(&p.corners(), b.6)).map(|p| format!("{:?} of {}", p.kind, if p.edge == u32::MAX { n.layout.places[p.place as usize].name.clone() } else { n.name(p.edge).to_string() }));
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
/// bypass, the A-roads into town, the villages' streets, the lanes past the farms).
pub(crate) fn roadside_tiles() -> Vec<(i32, i32)> {
    use super::*;
    let n = roads::net();
    let mut v = town_tiles();
    for (e, ed) in n.edges.iter().enumerate() {
        let e = e as u32;
        if ed.class.pavement() <= 0.0 && lamp_spots(n, e).is_empty() && crate::sim::parking::edge_spots(e).is_empty() {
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
/// or a yard (its whole outline), and no car left at the kerb anywhere but at its own road's
/// kerb: its outline out of every other road's carriageway and every junction, and on its own
/// road between the kerb and the middle (a lamp, a sign, a post: `every_sign_and_post_keeps_off_the_carriageway`).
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
    let (mut props, mut parked, mut kerb) = (0, 0, 0);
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
    for e in 0..n.edges.len() as u32 {
        let own = &n.edges[e as usize];
        for sp in crate::sim::parking::edge_spots(e) {
            kerb += 1;
            let spec = sp.kind.spec();
            let pts = outline(sp.x, sp.z, sp.h, spec.len - 0.1, spec.w - 0.1);
            let others = pts.iter().map(|q| n.clearance(*q, |ed| traffic(ed) && !std::ptr::eq(ed, own), |c| c.half())).fold(f32::MAX, f32::min);
            if others < 0.0 {
                bad.push(format!("a {:?} at the kerb of {} {:.2} m into another road or a junction at {:.1}, {:.1}", sp.kind, n.name(e), -others, sp.x, sp.z));
            }
            // on its own road: on its own side, clear of the middle (out at the kerb, or with two
            // wheels up on the flags)
            let hit = n.nearest_where(sp.x, sp.z, 20.0, |k, _| k == e).expect("a kerb car by its road");
            let near = hit.off.abs() - spec.w * 0.5;
            if near < 0.2 {
                bad.push(format!("a {:?} at the kerb of {} comes within {near:.2} m of its middle at {:.1}, {:.1}", sp.kind, n.name(e), sp.x, sp.z));
            }
        }
    }
    for b in &bad {
        println!("{b}");
    }
    println!("{} tiles: {props} bins, postboxes, boards and benches, {parked} cars parked off the road, {kerb} at the kerb; {} in a road", cells.len(), bad.len());
    assert!(bad.is_empty(), "{} things stand in a carriageway", bad.len());
}

/// A road drawn far off, put before everything else in `network.txt` so that every edge and
/// junction of the network is numbered afresh: a lane off the South Road 2.6 km south of the
/// town, beyond every tile of `TILES` and of the landmarks' tiles.
const FAR_ROAD: &str = r#"road lane "Test Lane" : -40,2600 -300,2700 -560,2650"#;

/// The near and far hash of each tile (`tile_hashes`) and a hash of the cars left at the kerb
/// in it (`sim::parking::kerb_spots`), over the ordinary tiles and the landmarks'.
fn stable_tiles() -> Vec<(&'static str, u64, u64, u64)> {
    let tiles: Vec<_> = TILES.iter().chain(crate::town::places::tests::TILES).copied().collect();
    tile_hashes(&tiles)
        .into_iter()
        .zip(&tiles)
        .map(|((name, a, b), t)| {
            let (ci, cj) = crate::grid::cell_of(t.1, t.2);
            let mut h = Hash(0xcbf2_9ce4_8422_2325);
            for k in crate::sim::parking::kerb_spots(ci, cj) {
                [k.x, k.z].map(|x| h.m(x));
                h.k(k.h);
                h.bytes(format!("{:?}", k.kind).as_bytes());
                h.n(k.color as i64 ^ (k.panel as i64) << 24 ^ (k.wreck as i64) << 48);
            }
            (name, a, b, h.0)
        })
        .collect()
}

/// Run by `placement_is_stable_under_a_far_road` in a process of its own, with `FAR_ROAD` put
/// before the network: prints each tile's hashes and the number of the edge under a point of the
/// High Street.
#[test]
#[ignore]
fn far_road_tile_hashes() {
    let n = crate::roads::net();
    println!("EDGE {} {}", n.edges.len(), n.nearest(-640.0, -556.0, 10.0).map_or(u32::MAX, |h| h.edge));
    for (name, a, b, k) in stable_tiles() {
        println!("TILE {name}|{a:016x}|{b:016x}|{k:016x}");
    }
}

/// Placement does not hang on how the network's edges are numbered: with a road added 2.6 km
/// off before everything else in `network.txt` (`FAR_ROAD`, in a process of its own), which
/// numbers every edge and junction afresh, every tile of the town and of the landmarks is built
/// the same, near and far, and the same cars are left at its kerbs. The Quarry's five roads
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
        .env("CAG_TEST_NETWORK_BEFORE", FAR_ROAD)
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
    let there: Vec<(String, u64, u64, u64)> = text
        .lines()
        .filter_map(|l| l.strip_prefix("TILE "))
        .map(|l| {
            let v: Vec<&str> = l.split('|').collect();
            let x = |s: &str| u64::from_str_radix(s, 16).unwrap();
            (v[0].to_string(), x(v[1]), x(v[2]), x(v[3]))
        })
        .collect();
    assert_eq!(there.len(), here.len());
    let mut moved = vec![];
    for (a, b) in here.iter().zip(&there) {
        assert_eq!(a.0, b.0);
        for (what, x, y) in [("near", a.1, b.1), ("far", a.2, b.2), ("kerb cars", a.3, b.3)] {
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
