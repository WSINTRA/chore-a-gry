//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::town::graph::tests::{check_layers, tile_layers};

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

/// What each layer of each landmark's tile hashed to when this was written. To re-bless, as
/// `graph::tests::GOLDEN` says: `TILE_GOLDEN=1`, paste the printed lines, and explain the change
/// in the commit message, not here.
const GOLDEN: &[(&str, &str, u64)] = &[
    ("whinney garth shops", "ground",
        0xf74f705c47523f7c),
    ("whinney garth shops", "carriageway",
        0x049dad5e7c47b1c9),
    ("whinney garth shops", "pavements",
        0x2f7092e4ff481bd6),
    ("whinney garth shops", "furniture",
        0x8f35a98cb075f1c4),
    ("whinney garth shops", "site shops",
        0xb7e8c7ccd113c30f),
    ("whinney garth shops", "far",
        0x35096f4cc1323d3a),
    ("pigeon bank allotments", "ground",
        0xa26679ee05e3241e),
    ("pigeon bank allotments", "carriageway",
        0x5d7909de3c0bc826),
    ("pigeon bank allotments", "pavements",
        0xfc926d9819ea2190),
    ("pigeon bank allotments", "country",
        0x2df9aca5f70f25d7),
    ("pigeon bank allotments", "site allotments",
        0x0970298527e5fc9c),
    ("pigeon bank allotments", "far",
        0xc27f705a148b0c54),
    ("market place", "ground",
        0x2d7e042cf4679ec1),
    ("market place", "carriageway",
        0x61ad49d465750ae1),
    ("market place", "pavements",
        0xe938bdfd4f8aa6f8),
    ("market place", "furniture",
        0x1fb23eded3e47d62),
    ("market place", "plots",
        0xc4030ba529cf9914),
    ("market place", "site market",
        0x80535f657be852c4),
    ("market place", "far",
        0x7b931d929da62d5b),
    ("st hilda's church", "ground",
        0x4827c5704535c314),
    ("st hilda's church", "carriageway",
        0xf2ef9c2c1fb7ec17),
    ("st hilda's church", "pavements",
        0x36f37f0e4dc48105),
    ("st hilda's church", "plots",
        0x4c533c768fd2f35b),
    ("st hilda's church", "site church",
        0xdc3d08b2bfff6627),
    ("st hilda's church", "far",
        0xae378914475d5248),
    ("bus station", "ground",
        0x2c3164f3fb3d84ec),
    ("bus station", "carriageway",
        0xc4bb9fe0e759f4e6),
    ("bus station", "pavements",
        0x1c750398f15b1d9b),
    ("bus station", "furniture",
        0xd7f6c7d282f780ee),
    ("bus station", "site busstation",
        0x5c38a5e86470e6bb),
    ("bus station", "far",
        0x10ae4d845ea0ed0a),
    ("hartwell's yard", "ground",
        0xf37bc95b8b394588),
    ("hartwell's yard", "carriageway",
        0x9d9cd57ccca45890),
    ("hartwell's yard", "pavements",
        0xff82205703186851),
    ("hartwell's yard", "site scrapyard",
        0x22a1b45be506c78f),
    ("hartwell's yard", "far",
        0x5441a958f1a17445),
    ("power station", "ground",
        0x7869a89220df3252),
    ("power station", "carriageway",
        0x8c4c626237bef000),
    ("power station", "pavements",
        0x2df86d6ccd057786),
    ("power station", "site power",
        0xf9b940f54b930e8c),
    ("power station", "far",
        0xfc3ed8922c870995),
    ("gas works", "ground",
        0x6a243bd2fd057913),
    ("gas works", "site gasworks",
        0x39cdebb3fcff2c6c),
    ("gas works", "far",
        0x5c5416cb874be245),
    ("beck lane ground", "ground",
        0xd714ec2df87169e9),
    ("beck lane ground", "site football",
        0xdab41a9314e9ca81),
    ("beck lane ground", "far",
        0xeb5f321462f74a8f),
    ("viaduct", "ground",
        0xedd8c79ec65fe540),
    ("viaduct", "carriageway",
        0xb747b918859d0feb),
    ("viaduct", "pavements",
        0xc9bebc2b13bde74e),
    ("viaduct", "structures",
        0x9cc0d666dc61e1f0),
    ("viaduct", "areas",
        0x17a45db42af604a8),
    ("viaduct", "country",
        0xeaa966a2e115ceaf),
    ("viaduct", "far",
        0xe2d729e4f53bbdec),
    ("station", "ground",
        0xda09d671682e93ab),
    ("station", "carriageway",
        0x5561e7fba29424d0),
    ("station", "pavements",
        0x20ff96f9e8e86805),
    ("station", "furniture",
        0x59ef7a3bb4c518e6),
    ("station", "country",
        0x506de209c5f43c63),
    ("station", "site station",
        0x0eec951e15a11344),
    ("station", "far",
        0xce9fe0c73e1d046b),
    ("pier", "ground",
        0xea74410faabad796),
    ("pier", "far",
        0x5441a958f1a17445),
    ("coble landing", "ground",
        0xa17ddd51850f1bed),
    ("coble landing", "furniture",
        0x88b5ef217bc174a6),
    ("coble landing", "country",
        0x255af3dd0bd70ad7),
    ("coble landing", "site harbour",
        0x164bada444dcafe7),
    ("coble landing", "far",
        0x82414557633f8b74),
    ("mallone's warehouse", "ground",
        0xada171950e44e7a9),
    ("mallone's warehouse", "site docks",
        0xcef08e6b99418840),
    ("mallone's warehouse", "far",
        0xa6538560fc216b2b),
    ("fair field", "ground",
        0x1177aca894ec5002),
    ("fair field", "site fair",
        0x1962f8113eb32d89),
    ("fair field", "far",
        0x5441a958f1a17445),
    ("cemetery", "ground",
        0xf88fb71666b1fad2),
    ("cemetery", "carriageway",
        0x82da29f641e91da8),
    ("cemetery", "pavements",
        0xa1aaa2141ca014b7),
    ("cemetery", "country",
        0x1b29d8530a0fb194),
    ("cemetery", "site cemetery",
        0x0d270e933ff3c554),
    ("cemetery", "far",
        0xfa8be46b819c8889),
    ("hmp north sands north wing", "ground",
        0x9569c713f7777b16),
    ("hmp north sands north wing", "areas",
        0x120eb557cbe990dc),
    ("hmp north sands north wing", "far",
        0x5441a958f1a17445),
    ("hmp north sands south wing", "ground",
        0xc8fa430dcef15baa),
    ("hmp north sands south wing", "areas",
        0xacebd00ca45858b6),
    ("hmp north sands south wing", "far",
        0x5441a958f1a17445),
    ("kwik valu", "ground",
        0x5ba87ca974d23b28),
    ("kwik valu", "carriageway",
        0xc986dd52b1e48320),
    ("kwik valu", "pavements",
        0x2f231a48a3424136),
    ("kwik valu", "furniture",
        0xf7255131c5934e5c),
    ("kwik valu", "site supermarket",
        0x0431d935ee16efde),
    ("kwik valu", "far",
        0x5441a958f1a17445),
    ("savemore supermarket", "ground",
        0x65bc13f735847935),
    ("savemore supermarket", "furniture",
        0x6c4d2e09215fca3b),
    ("savemore supermarket", "country",
        0xb208c94d78aad609),
    ("savemore supermarket", "plots",
        0x43d416bac2e5ddc2),
    ("savemore supermarket", "site supermarket",
        0xe34c61eadbeab8be),
    ("savemore supermarket", "far",
        0x950ff82d1ddd83cf),
];

/// Characterisation: every layer of every landmark's tile is built as it was.
/// The town's kinds of place (`places::KINDS`) and the layout's sites (`roads::sites::SITES`)
/// name the same kinds, in the same order.
#[test]
fn every_kind_of_place_has_its_site() {
    let kinds: Vec<&str> = super::KINDS.iter().map(|k| k.name).collect();
    let sites: Vec<&str> = crate::roads::sites::SITES.iter().map(|s| s.name).collect();
    assert_eq!(kinds, sites);
}

#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check_layers(&tile_layers(TILES).0, GOLDEN);
}

/// Hartwell's Yard: every scrapped car in a stack lies on the one below it, by the shells' own
/// bounds, and the bottom one on the concrete under it (no car in the air, none sunk in), and the
/// stacks are not all alike.
#[test]
fn the_scrapyards_cars_lie_on_each_other_and_on_the_ground() {
    use super::scrapyard::{scrap_floor, scrap_stacks, shell_bounds, shells};
    use super::F;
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
