//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::town::graph::tests::{check, tile_hashes};

/// The landmarks: the market, the church, the bus and railway stations, the scrapyard, the
/// works, the football ground, the viaduct, the pier, the quay and the warehouse, the fair
/// field, the cemetery, the allotments, a parade of shops, HMP North Sands' two cell blocks
/// either side of its gate, and the two supermarkets (the tiles their doors are in).
pub(crate) const TILES: &[(&str, f32, f32)] = &[
    ("whinney garth shops", -125.0, 41.0),
    ("pigeon bank allotments", -110.0, 343.0),
    ("market place", -595.0, -606.0),
    ("st hilda's church", -509.0, -719.0),
    ("bus station", -692.0, -509.0),
    ("hartwell's yard", -276.0, -996.0),
    ("power station", -39.0, -1092.0),
    ("gas works", -523.0, -1148.0),
    ("beck lane ground", -780.0, -1034.0),
    ("viaduct", -1320.0, -900.0),
    ("station", -1351.0, -513.0),
    ("pier", 250.0, -520.0),
    ("coble landing", 112.0, -880.0),
    ("mallone's warehouse", 196.0, -1014.0),
    ("fair field", -290.0, 432.0),
    ("cemetery", -424.0, 370.0),
    ("hmp north sands north wing", 174.0, -2168.0),
    ("hmp north sands south wing", 178.0, -2100.0),
    ("kwik valu", -1081.3, -506.4),
    ("savemore supermarket", -433.2, -510.3),
];

/// What each tile hashed to (near, far) when this was written. To re-bless, as
/// `graph::tests::GOLDEN` says: `TILE_GOLDEN=1`, paste the printed table, and explain the change
/// in the commit message, not here.
const GOLDEN: &[(&str, u64, u64)] = &[
    ("whinney garth shops", 0xfdff703f6a8d9ff0, 0xf1b31008f230d542),
    ("pigeon bank allotments", 0x17863902c0138507, 0x3e99e86ae0c9b94c),
    ("market place", 0x6fc6038f85ad6fcd, 0xfbd33c210d2a0cc3),
    ("st hilda's church", 0x05806ae938c815a4, 0x4d7f987f8d637920),
    ("bus station", 0x04b07ed3da76939b, 0x573bf759e5556992),
    ("hartwell's yard", 0x2a5c93adbbd3e9a5, 0x51522236395725a5),
    ("power station", 0x28a01d69e588880c, 0x8ce9d446b6b2fe35),
    ("gas works", 0x57e76a61e0ef2292, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0x18b4191b968c8d38, 0x9ef79ba7ca1832c7),
    ("viaduct", 0x39a3434bd5ca23cc, 0xa3ebb94066eed084),
    ("station", 0x3d16883dc288924b, 0xcc379e97849fda53),
    ("pier", 0x32173019606989ee, 0x51522236395725a5),
    ("coble landing", 0xaa252fdb1fad0762, 0xb04e0686be69116c),
    ("mallone's warehouse", 0x2252807f3decfd12, 0x3feba9b90be94513),
    ("fair field", 0xb3f39119c041e5ac, 0x51522236395725a5),
    ("cemetery", 0xb86ee3823ac9782c, 0x1273e9ed5a9a7069),
    ("hmp north sands north wing", 0x34b3c6476032eda7, 0x51522236395725a5),
    ("hmp north sands south wing", 0x62ec0914ecb45974, 0x51522236395725a5),
    ("kwik valu", 0x2c46fc8e380b16c3, 0x51522236395725a5),
    ("savemore supermarket", 0x7b82e1b6cd5e8e55, 0x597cd92585489f07),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}

/// What each layer of each landmark's tile hashed to when this was written. To re-bless, as
/// `graph::tests::GOLDEN` says: `TILE_GOLDEN=1`, paste the printed lines, and explain the change
/// in the commit message, not here.
const GOLDEN_LAYERS: &[(&str, &str, u64)] = &[
    ("whinney garth shops", "ground",
        0x68a975e58bc20eef),
    ("whinney garth shops", "carriageway",
        0x9a8da14054ae8d47),
    ("whinney garth shops", "pavements",
        0xbf77425cff64c2e4),
    ("whinney garth shops", "furniture",
        0x1e9a055a1b1bf82a),
    ("whinney garth shops", "site shops",
        0x40ba72e0d03084c4),
    ("whinney garth shops", "far",
        0xf1b31008f230d542),
    ("pigeon bank allotments", "ground",
        0xefbfef5a80cb721f),
    ("pigeon bank allotments", "carriageway",
        0xb2a15b68fe3dd2a4),
    ("pigeon bank allotments", "pavements",
        0xa8198b00c767e1d2),
    ("pigeon bank allotments", "country",
        0x6bb530728a4cc5de),
    ("pigeon bank allotments", "site allotments",
        0xc734465bef1314a9),
    ("pigeon bank allotments", "far",
        0x3e99e86ae0c9b94c),
    ("market place", "ground",
        0x5c6344d3f5799ea2),
    ("market place", "carriageway",
        0xc699634939060423),
    ("market place", "pavements",
        0x04bbddddc6a734ba),
    ("market place", "furniture",
        0x587248deb024ac94),
    ("market place", "plots",
        0xc4030ba529cf9914),
    ("market place", "site market",
        0x3343064c1ba8e4cf),
    ("market place", "far",
        0xfbd33c210d2a0cc3),
    ("st hilda's church", "ground",
        0x8f2c40c7787d8ec5),
    ("st hilda's church", "carriageway",
        0x43982807328f58d9),
    ("st hilda's church", "pavements",
        0x345699245f288adf),
    ("st hilda's church", "plots",
        0xc971f0423ab7409e),
    ("st hilda's church", "site church",
        0xdc3d08b2bfff6627),
    ("st hilda's church", "far",
        0x4d7f987f8d637920),
    ("bus station", "ground",
        0x26ba703fbe332cab),
    ("bus station", "carriageway",
        0xdee66ae05bb85af4),
    ("bus station", "pavements",
        0xa6fab501c83e2d19),
    ("bus station", "furniture",
        0x49a33a90cbdefd80),
    ("bus station", "site busstation",
        0xbd8358da6c872e0e),
    ("bus station", "far",
        0x573bf759e5556992),
    ("hartwell's yard", "ground",
        0xba4ca35afa9163a5),
    ("hartwell's yard", "carriageway",
        0x98970e447a284c72),
    ("hartwell's yard", "pavements",
        0x9555b03e2f1326cb),
    ("hartwell's yard", "site scrapyard",
        0xa515fbd01406d150),
    ("hartwell's yard", "far",
        0x51522236395725a5),
    ("power station", "ground",
        0x3f551a241478c923),
    ("power station", "carriageway",
        0x4f0117f34081fa3e),
    ("power station", "pavements",
        0x040de719976040d4),
    ("power station", "site power",
        0x78b79ddb7d025e02),
    ("power station", "far",
        0x8ce9d446b6b2fe35),
    ("gas works", "ground",
        0xd8a43bce9fa4686a),
    ("gas works", "site gasworks",
        0xb49a64d436df76a2),
    ("gas works", "far",
        0xbdc249c2eb5da3a5),
    ("beck lane ground", "ground",
        0x2934b4312065b3dc),
    ("beck lane ground", "site football",
        0xc8b489a7445dcc26),
    ("beck lane ground", "far",
        0x9ef79ba7ca1832c7),
    ("viaduct", "ground",
        0xbec35bc10506eca2),
    ("viaduct", "carriageway",
        0x6f70d3b119515f25),
    ("viaduct", "pavements",
        0x59176ef8f4af281c),
    ("viaduct", "structures",
        0x1abdadea42d7cd57),
    ("viaduct", "areas",
        0xbb7b281d16584558),
    ("viaduct", "country",
        0x30144da4229fe465),
    ("viaduct", "far",
        0xa3ebb94066eed084),
    ("station", "ground",
        0x5db0c55b3372a586),
    ("station", "carriageway",
        0xddd3ebc791f2e9a6),
    ("station", "pavements",
        0x68b5957c3b42ec37),
    ("station", "furniture",
        0x59ef7a3bb4c518e6),
    ("station", "country",
        0xed438b93e397fbc8),
    ("station", "site station",
        0xabaded270b88b0f0),
    ("station", "far",
        0xcc379e97849fda53),
    ("pier", "ground",
        0x8970fa6fb7df4a82),
    ("pier", "far",
        0x51522236395725a5),
    ("coble landing", "ground",
        0x263ef46eafca6fdc),
    ("coble landing", "furniture",
        0x88b5ef217bc174a6),
    ("coble landing", "country",
        0xafcc22473be9cbbe),
    ("coble landing", "site harbour",
        0x164bada444dcafe7),
    ("coble landing", "far",
        0xb04e0686be69116c),
    ("mallone's warehouse", "ground",
        0x5021c06282fba8cf),
    ("mallone's warehouse", "site docks",
        0x39237812ad9ee55d),
    ("mallone's warehouse", "far",
        0x3feba9b90be94513),
    ("fair field", "ground",
        0x9f7013454b2dbfae),
    ("fair field", "site fair",
        0x993f8961e5d0430e),
    ("fair field", "far",
        0x51522236395725a5),
    ("cemetery", "ground",
        0xdf93321b2b0f308f),
    ("cemetery", "carriageway",
        0xcbaf5e7e1a94655a),
    ("cemetery", "pavements",
        0xc2cbbdd6c1f07fd5),
    ("cemetery", "country",
        0x0636bfd8851b16f1),
    ("cemetery", "site cemetery",
        0x044e40b1561ab742),
    ("cemetery", "far",
        0x1273e9ed5a9a7069),
    ("hmp north sands north wing", "ground",
        0x344bd8858ed50ab8),
    ("hmp north sands north wing", "areas",
        0xd62dc1de0aa7b548),
    ("hmp north sands north wing", "far",
        0x51522236395725a5),
    ("hmp north sands south wing", "ground",
        0xa168cdde0a638bab),
    ("hmp north sands south wing", "areas",
        0xd07a58b47d2a306a),
    ("hmp north sands south wing", "far",
        0x51522236395725a5),
    ("kwik valu", "ground",
        0xd007651c7e968f55),
    ("kwik valu", "carriageway",
        0x91bc8ca4da10abe9),
    ("kwik valu", "pavements",
        0x3bea42618a486b88),
    ("kwik valu", "furniture",
        0xf7255131c5934e5c),
    ("kwik valu", "site supermarket",
        0x8c31bae8316875f9),
    ("kwik valu", "far",
        0x51522236395725a5),
    ("savemore supermarket", "ground",
        0x031583d28428b402),
    ("savemore supermarket", "furniture",
        0xcfb8894bbc3945a0),
    ("savemore supermarket", "country",
        0x9fe8fecc8f7ba076),
    ("savemore supermarket", "plots",
        0x43d416bac2e5ddc2),
    ("savemore supermarket", "site supermarket",
        0x3494663bb9b2c51d),
    ("savemore supermarket", "far",
        0x597cd92585489f07),
];

/// Characterisation: every layer of every landmark's tile is built as it was; and (once, as the
/// layers came in) the whole tiles hash as they did.
#[test]
fn every_golden_tile_layer_of_the_landmarks_is_built_as_it_was() {
    let (rows, whole) = crate::town::graph::tests::tile_layers(TILES);
    let old: Vec<(&str, u64)> = GOLDEN.iter().map(|g| (g.0, g.1)).collect();
    assert_eq!(whole, old, "the tiles are not built as they were before the layers");
    crate::town::graph::tests::check_layers(&rows, GOLDEN_LAYERS);
}

/// Hartwell's Yard: every scrapped car in a stack lies on the one below it, by the shells' own
/// bounds, and the bottom one on the concrete under it (no car in the air, none sunk in), and the
/// stacks are not all alike.
#[test]
fn the_scrapyards_cars_lie_on_each_other_and_on_the_ground() {
    use super::{scrap_floor, scrap_stacks, shell_bounds, shells, F};
    let n = crate::roads::net();
    let pl = n.layout.places.iter().find(|p| p.kind == "scrapyard").expect("Hartwell's Yard is on the map");
    let stacks = scrap_stacks(&F::facing(pl.x, pl.z, pl.face));
    let sh = shells();
    assert!(stacks.len() >= 10, "{} stacks", stacks.len());
    let (mut heights, mut flat) = (std::collections::BTreeSet::new(), 0);
    for (x, z, _, cars) in &stacks {
        assert!((2..=4).contains(&cars.len()), "a stack of {} at ({x:.0}, {z:.0})", cars.len());
        heights.insert(cars.len());
        let mut roof = None;
        for (k, car) in cars.iter().enumerate() {
            let s = &sh[car.shell];
            let (bottom, top) = shell_bounds(s, &car.m);
            if top - bottom < 0.85 {
                flat += 1;
            }
            match roof {
                None => {
                    // its lowest points on the concrete: none in the air, none deep in the slab
                    let gap = s.body.v.iter().chain(&s.paint.v).map(|v| car.m.transform_point(&nalgebra::Point3::from(v.position)).coords).map(|p| p.y - scrap_floor(p.x, p.z)).fold(f32::MAX, f32::min);
                    assert!((-0.07..=0.02).contains(&gap), "the bottom car at ({x:.1}, {z:.1}) is {gap:.3} m off the concrete");
                }
                Some(r) => {
                    let gap = bottom - r;
                    assert!((-0.07..=0.03).contains(&gap), "car {k} of the stack at ({x:.1}, {z:.1}) is {gap:.3} m off the roof of the one below");
                }
            }
            roof = Some(top);
        }
    }
    assert!(heights.len() >= 2, "every stack as high: {heights:?}");
    assert!(flat >= 1, "no car crushed flat");
}

/// Pigeon Bank Allotments' frame, as `graph::build_site` gives it the builder.
fn allotments_frame() -> crate::town::F {
    let n = crate::roads::net();
    let k = n.place_index("pigeon bank allotments").expect("the allotments are on the map");
    let pl = &n.layout.places[k];
    crate::town::F::facing(pl.x, pl.z, pl.face)
}

/// Scene 04 is staged on the allotments (`story/scenes/04-the-old-man.txt`): its marks (metres
/// right of and in from the gate, copied here) land on the grass kept clear on a staged plot, or
/// on the path beside it; nothing tall grows between them and the gate; and a bean row stands
/// behind the old man's bale for the close-ups.
#[test]
fn allotments_keep_scene_04_staged() {
    use super::allot::{plan, Crop, LOW, STAGE_GRASS, STAGE_LOW};
    let c = allotments_frame();
    let spot = crate::story::places::find("Pigeon Bank Allotments").unwrap();
    let plots = plan(&c);
    let marks = [("seat", 3.4, 12.2), ("stand", 1.5, 10.3), ("butt", 6.5, 14.5), ("brazier", 4.6, 10.4), ("handcam", 2.8, 9.9), ("kettlecam", 3.85, 7.2)];
    for (name, right, fwd) in marks {
        let (wx, wz) = spot.front(right, fwd);
        // back into the site's frame (a free frame: x along (ex, ez))
        let (dx, dz) = (wx - c.ox, wz - c.oz);
        let (x, z) = (dx * c.ex + dz * c.ez, -dx * c.ez + dz * c.ex);
        let p = plots.iter().find(|p| p.stage && p.sx * x > 0.0).unwrap();
        let (w, t) = (x.abs() - 2.4, -z - 2.2);
        println!("scene 04's {name}: site x {x:.1} z {z:.1}, plot w {w:.1} t {t:.1}");
        assert!(w < STAGE_GRASS.1 && t > STAGE_GRASS.2 && t < STAGE_GRASS.3, "{name} at w {w:.1} t {t:.1}: off the staged grass");
        for b in &p.beds {
            assert!(!(w > b.w0 && w < b.w1 && t > b.t0 && t < b.t1), "{name} in a bed of {:?}", b.crop);
        }
    }
    for p in plots.iter().filter(|p| p.stage) {
        for b in &p.beds {
            assert!(b.t1 <= STAGE_LOW || b.crop.height() <= LOW, "{:?} between the scene and the gate", b.crop);
            assert!(b.t1 <= STAGE_GRASS.2 || b.t0 >= STAGE_GRASS.3 || b.w0 >= STAGE_GRASS.1, "a bed on the staged grass");
        }
        assert!(p.beds.iter().any(|b| b.crop == Crop::Beans && b.t1 <= STAGE_GRASS.2 && b.t1 > STAGE_GRASS.2 - 2.0), "no bean row behind the bale");
        assert!(!p.greenhouse && p.bath.is_none() && p.barrow.is_none());
    }
    // the site has its bean rows and a plot or two dug over and left
    for p in &plots {
        println!("plot {} {} {}: {:?}", p.sx, p.sz, p.k, p.beds.iter().map(|b| b.crop).collect::<Vec<_>>());
    }
    assert!(plots.iter().filter(|p| p.beds.iter().any(|b| matches!(b.crop, Crop::Beans | Crop::Wigwams))).count() >= 6);
    assert!(plots.iter().any(|p| p.beds.iter().filter(|b| b.crop == Crop::Dug).count() >= 2));
}

/// The allotments' planting stays cheap: under 3,500 triangles a plot (on average) near to (the leaf cards,
/// canes, hoops and netting), a quarter of that from 85 m, less again from 200 m.
#[test]
fn allotments_planting_is_cheap() {
    let c = allotments_frame();
    let (ci, cj) = crate::grid::cell_of(c.ox, c.oz);
    let (_, parts) = crate::town::gen_cell(ci, cj);
    // (the allotments' own atlas: the tile's field hedges are planting too, `town/hedge.rs`)
    let tris: Vec<usize> = parts.veg.iter().map(|l| l.iter().filter(|(t, _)| *t == crate::tex::T_ALLOT).map(|(_, g)| g.t.len()).sum()).collect();
    let plots = super::allot::plan(&c).len();
    println!("allotments planting, triangles near / from 85 m / from 200 m: {tris:?} ({} a plot near)", tris[0] / plots);
    assert!(tris[0] < plots * 3500, "{tris:?}");
    assert!(tris[1] * 3 < tris[0] && tris[2] * 3 < tris[1], "{tris:?}");
}
