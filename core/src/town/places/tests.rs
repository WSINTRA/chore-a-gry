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
    ("whinney garth shops", 0x255e95c22a392335, 0x35096f4cc1323d3a),
    ("pigeon bank allotments", 0xd372ee07f7982e76, 0xc27f705a148b0c54),
    ("market place", 0x667ff509d39d9612, 0x7b931d929da62d5b),
    ("st hilda's church", 0x794e66253ee4897d, 0xae378914475d5248),
    ("bus station", 0xa4e4fc38864f40ec, 0x10ae4d845ea0ed0a),
    ("hartwell's yard", 0x6c2fe50dfb608880, 0x5441a958f1a17445),
    ("power station", 0x5c51a1d5a4320edf, 0xfc3ed8922c870995),
    ("gas works", 0x625031cd1b673149, 0x5c5416cb874be245),
    ("beck lane ground", 0xa6e60032aed6128a, 0xeb5f321462f74a8f),
    ("viaduct", 0x2db8437435648a6f, 0xe2d729e4f53bbdec),
    ("station", 0xcba8ba5f9d5564fa, 0xce9fe0c73e1d046b),
    ("pier", 0xe8b4deeae2e3eff7, 0x5441a958f1a17445),
    ("coble landing", 0xb84515febe59c573, 0x82414557633f8b74),
    ("mallone's warehouse", 0x1a37b5630f2eedd9, 0xa6538560fc216b2b),
    ("fair field", 0x3a58aceebb43849e, 0x5441a958f1a17445),
    ("cemetery", 0xcab3e2115d515e75, 0xfa8be46b819c8889),
    ("hmp north sands north wing", 0xf335408763735c53, 0x5441a958f1a17445),
    ("hmp north sands south wing", 0xecf0a6467c713171, 0x5441a958f1a17445),
    ("kwik valu", 0xf1cf9e23f5016a5c, 0x5441a958f1a17445),
    ("savemore supermarket", 0x0441258295ec8f9f, 0x950ff82d1ddd83cf),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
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
