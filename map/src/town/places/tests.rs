//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::footing::{self, Asker, Hint};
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
    ("whinney garth shops", "ground", 0x3775fcb1d7be5693),
    ("whinney garth shops", "carriageway", 0xf91fb35f80a4c299),
    ("whinney garth shops", "pavements", 0xcaeca047693bd16a),
    ("whinney garth shops", "furniture", 0xad9de479ad7e81c9),
    ("whinney garth shops", "site shops", 0x448a51d8efaead80),
    ("whinney garth shops", "far", 0x2f83e9af2179ff9a),
    ("pigeon bank allotments", "ground", 0x53e58fd341888f61),
    ("pigeon bank allotments", "carriageway", 0x864074ef796e7098),
    ("pigeon bank allotments", "pavements", 0xb4a3fba7c6393f89),
    ("pigeon bank allotments", "areas", 0x4f8c5479cb5caf29),
    ("pigeon bank allotments", "country", 0x2df9aca5f70f25d7),
    (
        "pigeon bank allotments",
        "site allotments",
        0xae6aae5f8e4fba01,
    ),
    ("pigeon bank allotments", "far", 0x3965fa4a79233d9d),
    ("market place", "ground", 0x473a713e75262076),
    ("market place", "carriageway", 0x61ad49d465750ae1),
    ("market place", "pavements", 0xe938bdfd4f8aa6f8),
    ("market place", "furniture", 0x1fb23eded3e47d62),
    ("market place", "plots", 0xc4030ba529cf9914),
    ("market place", "site market", 0x7277322ec530c0f8),
    ("market place", "far", 0x7b931d929da62d5b),
    ("st hilda's church", "ground", 0xee1845b458083e6e),
    ("st hilda's church", "carriageway", 0xc6f62401b895890f),
    ("st hilda's church", "pavements", 0x6c64fd821b3eda45),
    ("st hilda's church", "plots", 0x4c533c768fd2f35b),
    ("st hilda's church", "site church", 0xdc3d08b2bfff6627),
    ("st hilda's church", "far", 0xae378914475d5248),
    ("bus station", "ground", 0x568f5d45f7d7a661),
    ("bus station", "carriageway", 0xc4bb9fe0e759f4e6),
    ("bus station", "pavements", 0x1c750398f15b1d9b),
    ("bus station", "furniture", 0xd7f6c7d282f780ee),
    ("bus station", "site busstation", 0x50e08114f089fabf),
    ("bus station", "far", 0x10ae4d845ea0ed0a),
    ("hartwell's yard", "ground", 0xe85383eb0fb1edb2),
    ("hartwell's yard", "carriageway", 0x9d9cd57ccca45890),
    ("hartwell's yard", "pavements", 0xff82205703186851),
    ("hartwell's yard", "site scrapyard", 0x82c8a3c9e51fe50a),
    ("hartwell's yard", "far", 0x5441a958f1a17445),
    ("power station", "ground", 0x7869a89220df3252),
    ("power station", "carriageway", 0x8c4c626237bef000),
    ("power station", "pavements", 0x2df86d6ccd057786),
    ("power station", "site power", 0xf9b940f54b930e8c),
    ("power station", "far", 0xfc3ed8922c870995),
    ("gas works", "ground", 0xba545a7e10604037),
    ("gas works", "site gasworks", 0x8a17041c85da1dab),
    ("gas works", "far", 0x5c5416cb874be245),
    ("beck lane ground", "ground", 0xd714ec2df87169e9),
    ("beck lane ground", "site football", 0xdab41a9314e9ca81),
    ("beck lane ground", "far", 0xeb5f321462f74a8f),
    ("viaduct", "ground", 0xedd8c79ec65fe540),
    ("viaduct", "carriageway", 0xb747b918859d0feb),
    ("viaduct", "pavements", 0xc9bebc2b13bde74e),
    ("viaduct", "structures", 0x40814bd20b879b67),
    ("viaduct", "areas", 0x17a45db42af604a8),
    ("viaduct", "country", 0xeaa966a2e115ceaf),
    ("viaduct", "far", 0xe2d729e4f53bbdec),
    ("station", "ground", 0xef1376b3179037c0),
    ("station", "carriageway", 0xf7f76751944e2507),
    ("station", "pavements", 0x9c266b1f08d718b2),
    ("station", "furniture", 0xa3299d49e4f70702),
    ("station", "country", 0x9a690fe63200a043),
    ("station", "site station", 0x1ebb230bdb49a104),
    ("station", "far", 0x73d10a205f194c36),
    ("pier", "ground", 0xea74410faabad796),
    ("pier", "far", 0x5441a958f1a17445),
    ("coble landing", "ground", 0x60a95c19ddc8a830),
    ("coble landing", "furniture", 0x88b5ef217bc174a6),
    ("coble landing", "country", 0x255af3dd0bd70ad7),
    ("coble landing", "site harbour", 0x164bada444dcafe7),
    ("coble landing", "far", 0x82414557633f8b74),
    ("mallone's warehouse", "ground", 0xa11a0f797e9e973b),
    ("mallone's warehouse", "site docks", 0x61724fb0aed9a7f5),
    ("mallone's warehouse", "far", 0xa6538560fc216b2b),
    ("fair field", "ground", 0x1177aca894ec5002),
    ("fair field", "site fair", 0x1962f8113eb32d89),
    ("fair field", "far", 0x5441a958f1a17445),
    ("cemetery", "ground", 0xf88fb71666b1fad2),
    ("cemetery", "carriageway", 0x82da29f641e91da8),
    ("cemetery", "pavements", 0xa1aaa2141ca014b7),
    ("cemetery", "country", 0x08f54556b1bd661e),
    ("cemetery", "site cemetery", 0xbba743e839d6f5c9),
    ("cemetery", "far", 0x09ce6d3b69b97a33),
    ("hmp north sands north wing", "ground", 0x9569c713f7777b16),
    ("hmp north sands north wing", "areas", 0x120eb557cbe990dc),
    ("hmp north sands north wing", "far", 0x5441a958f1a17445),
    ("hmp north sands south wing", "ground", 0xc8fa430dcef15baa),
    ("hmp north sands south wing", "areas", 0xacebd00ca45858b6),
    ("hmp north sands south wing", "far", 0x5441a958f1a17445),
    ("kwik valu", "ground", 0x7867d7588cffe59e),
    ("kwik valu", "carriageway", 0x21d70391379962de),
    ("kwik valu", "pavements", 0xee00ce048b75c037),
    ("kwik valu", "furniture", 0x9fe38799a6f625ec),
    ("kwik valu", "site supermarket", 0x2b893db224dbb589),
    ("kwik valu", "far", 0x5441a958f1a17445),
    ("savemore supermarket", "ground", 0x39195ebc8dbe759f),
    ("savemore supermarket", "furniture", 0x6c4d2e09215fca3b),
    ("savemore supermarket", "country", 0xb208c94d78aad609),
    ("savemore supermarket", "plots", 0x43d416bac2e5ddc2),
    (
        "savemore supermarket",
        "site supermarket",
        0x0805fa18f506a089,
    ),
    ("savemore supermarket", "far", 0x950ff82d1ddd83cf),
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
    let pl = n
        .layout
        .places
        .iter()
        .find(|p| p.kind == "scrapyard")
        .expect("Hartwell's Yard is on the map");
    let stacks = scrap_stacks(&F::facing(pl.x, pl.z, pl.face));
    let sh = shells();
    assert!(stacks.len() >= 10, "{} stacks", stacks.len());
    let (mut heights, mut flat) = (std::collections::BTreeSet::new(), 0);
    for (x, z, _, cars) in &stacks {
        assert!(
            (2..=4).contains(&cars.len()),
            "a stack of {} at ({x:.0}, {z:.0})",
            cars.len()
        );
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
                    let gap = s
                        .body
                        .v
                        .iter()
                        .chain(&s.paint.v)
                        .map(|v| {
                            car.m
                                .transform_point(&nalgebra::Point3::from(v.position))
                                .coords
                        })
                        .map(|p| p.y - scrap_floor(p.x, p.z))
                        .fold(f32::MAX, f32::min);
                    assert!(
                        (-0.07..=0.02).contains(&gap),
                        "the bottom car at ({x:.1}, {z:.1}) is {gap:.3} m off the concrete"
                    );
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
    let k = n
        .place_index("pigeon bank allotments")
        .expect("the allotments are on the map");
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
    let spot = crate::roads::named::find("Pigeon Bank Allotments").unwrap();
    let plots = plan(&c);
    let marks = [
        ("seat", 3.4, 12.2),
        ("stand", 1.5, 10.3),
        ("butt", 6.5, 14.5),
        ("brazier", 4.6, 10.4),
        ("handcam", 2.8, 9.9),
        ("kettlecam", 3.85, 7.2),
    ];
    for (name, right, fwd) in marks {
        let (wx, wz) = spot.front(right, fwd);
        // back into the site's frame (a free frame: x along (ex, ez))
        let (dx, dz) = (wx - c.ox, wz - c.oz);
        let (x, z) = (dx * c.ex + dz * c.ez, -dx * c.ez + dz * c.ex);
        let p = plots.iter().find(|p| p.stage && p.sx * x > 0.0).unwrap();
        let (w, t) = (x.abs() - 2.4, -z - 2.2);
        println!("scene 04's {name}: site x {x:.1} z {z:.1}, plot w {w:.1} t {t:.1}");
        assert!(
            w < STAGE_GRASS.1 && t > STAGE_GRASS.2 && t < STAGE_GRASS.3,
            "{name} at w {w:.1} t {t:.1}: off the staged grass"
        );
        for b in &p.beds {
            assert!(
                !(w > b.w0 && w < b.w1 && t > b.t0 && t < b.t1),
                "{name} in a bed of {:?}",
                b.crop
            );
        }
    }
    for p in plots.iter().filter(|p| p.stage) {
        for b in &p.beds {
            assert!(
                b.t1 <= STAGE_LOW || b.crop.height() <= LOW,
                "{:?} between the scene and the gate",
                b.crop
            );
            assert!(
                b.t1 <= STAGE_GRASS.2 || b.t0 >= STAGE_GRASS.3 || b.w0 >= STAGE_GRASS.1,
                "a bed on the staged grass"
            );
        }
        assert!(
            p.beds.iter().any(|b| b.crop == Crop::Beans
                && b.t1 <= STAGE_GRASS.2
                && b.t1 > STAGE_GRASS.2 - 2.0),
            "no bean row behind the bale"
        );
        assert!(!p.greenhouse && p.bath.is_none() && p.barrow.is_none());
    }
    // the site has its bean rows and a plot or two dug over and left
    for p in &plots {
        println!(
            "plot {} {} {}: {:?}",
            p.sx,
            p.sz,
            p.k,
            p.beds.iter().map(|b| b.crop).collect::<Vec<_>>()
        );
    }
    assert!(
        plots
            .iter()
            .filter(|p| p
                .beds
                .iter()
                .any(|b| matches!(b.crop, Crop::Beans | Crop::Wigwams)))
            .count()
            >= 6
    );
    assert!(plots
        .iter()
        .any(|p| p.beds.iter().filter(|b| b.crop == Crop::Dug).count() >= 2));
}

/// The allotments' planting stays cheap: under 3,500 triangles a plot (on average) near to (the leaf cards,
/// canes, hoops and netting), a quarter of that from 85 m, less again from 200 m.
#[test]
fn allotments_planting_is_cheap() {
    let c = allotments_frame();
    let (ci, cj) = crate::grid::cell_of(c.ox, c.oz);
    let (_, parts) = crate::town::gen_cell(ci, cj);
    // (the allotments' own atlas: the tile's field hedges are planting too, `town/hedge.rs`)
    let tris: Vec<usize> = parts
        .veg
        .iter()
        .map(|l| {
            l.iter()
                .filter(|(t, _)| *t == crate::tex::T_ALLOT)
                .map(|(_, g)| g.t.len())
                .sum()
        })
        .collect();
    let plots = super::allot::plan(&c).len();
    println!(
        "allotments planting, triangles near / from 85 m / from 200 m: {tris:?} ({} a plot near)",
        tris[0] / plots
    );
    assert!(tris[0] < plots * 3500, "{tris:?}");
    assert!(tris[1] * 3 < tris[0] && tris[2] * 3 < tris[1], "{tris:?}");
}

/// The highest surface of atlas `t` a tile draws over a point, if any.
fn drawn_y(parts: &crate::meshgen::Parts, t: usize, x: f32, z: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for (_, g) in parts.tex.iter().filter(|(k, _)| *k == t) {
        for tri in &g.t {
            let [a, b, c] = tri.0.map(|i| g.v[i as usize].position);
            let det = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            if det.abs() < 1e-9 {
                continue;
            }
            let s = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / det;
            let u = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / det;
            if s >= -1e-4 && u >= -1e-4 && s + u <= 1.0 + 1e-4 {
                let y = a.y + (b.y - a.y) * s + (c.y - a.y) * u;
                best = Some(best.map_or(y, |b: f32| b.max(y)));
            }
        }
    }
    best
}

/// A person stood on the bus station's concourse stands on its paving, not 0.1 m in it: the
/// height people are put at there (`footing`'s `Asker::Feet`) is the paving the tile draws under them,
/// 0.2 above the ground, along the whole island as the ground falls; down on the apron, the
/// apron's height.
#[test]
fn a_person_on_the_bus_station_concourse_stands_on_its_paving() {
    use crate::world::ground_y;
    let n = crate::roads::net();
    let pl = n
        .layout
        .places
        .iter()
        .find(|p| p.kind == "busstation")
        .expect("no bus station");
    let mut tiles = std::collections::HashMap::new();
    for (lx, lz) in [
        (-24.0f32, 2.0f32),
        (-12.0, 5.0),
        (0.0, 5.0),
        (12.0, 8.0),
        (24.0, 3.0),
    ] {
        let [x, z] = crate::roads::spots::local(pl, lx, lz);
        let parts = tiles
            .entry(crate::grid::cell_of(x, z))
            .or_insert_with_key(|&(ci, cj)| crate::town::gen_cell(ci, cj).1);
        let drawn =
            drawn_y(parts, crate::tex::T_PAVE, x, z).expect("no paving drawn on the concourse");
        let stood = footing::at(x, z, Asker::Feet, Hint::NONE).y;
        println!(
            "concourse at {x:.1}, {z:.1}: ground {:.3} paving {drawn:.3} stood {stood:.3}",
            ground_y(x, z)
        );
        assert!(
            (stood - ground_y(x, z) - 0.2).abs() < 1e-3,
            "at {x:.1}, {z:.1}: stood {:.3} above the ground",
            stood - ground_y(x, z)
        );
        assert!(
            (stood - drawn).abs() < 0.02,
            "at {x:.1}, {z:.1}: stood {stood:.3}, the paving drawn at {drawn:.3}"
        );
    }
    // in front of it, on the apron where the buses stand
    let [x, z] = crate::roads::spots::local(pl, 0.0, -6.0);
    assert!(
        (footing::at(x, z, Asker::Feet, Hint::NONE).y - ground_y(x, z) - crate::world::PAVE_Y)
            .abs()
            < 1e-3
    );
}

/// Whatever a named place's builder lays on its site higher than the site's paving is stood
/// on at that height: every surface (`Gen::top`) more than 5 cm over `PAVE_Y`, wherever it is
/// off the roads, is `footing`'s `Asker::Feet` there (declared in `roads::sites::Site::raised`).
#[test]
fn every_raised_surface_a_site_lays_is_stood_on() {
    use crate::world::{ground_y, PAVE_Y};
    let n = crate::roads::net();
    let (mut checked, mut raised) = (0, 0);
    for (k, pl) in n.layout.places.iter().enumerate() {
        let kind = super::place_kind(&pl.kind);
        let Some(build) = kind.build else { continue };
        if pl.half <= 0.0 || kind.site().unpaved {
            continue;
        }
        let (ci, cj) = crate::grid::cell_of(pl.x, pl.z);
        let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
        g.site = Some(crate::town::sitepave::SiteClip::new(n, pl));
        build(&mut g, n, &super::At::new(n, k));
        let sc = g.site.take().unwrap();
        checked += 1;
        for (q, y) in sc.laid.iter().filter(|(_, y)| *y > PAVE_Y + 0.05) {
            raised += 1;
            for i in 1..8 {
                for j in 1..8 {
                    let (a, b) = (i as f32 / 8.0, j as f32 / 8.0);
                    let x = (q[0].0 * (1.0 - a) + q[1].0 * a) * (1.0 - b)
                        + (q[3].0 * (1.0 - a) + q[2].0 * a) * b;
                    let z = (q[0].1 * (1.0 - a) + q[1].1 * a) * (1.0 - b)
                        + (q[3].1 * (1.0 - a) + q[2].1 * a) * b;
                    if n.surface(x, z).0 != crate::roads::Surface::Off {
                        continue;
                    }
                    let up = footing::at(x, z, Asker::Feet, Hint::NONE).y - ground_y(x, z);
                    assert!(up >= y - 1e-3, "{} ({}): a surface laid {y} above the ground at {x:.1}, {z:.1}, stood on {up:.3} above it", pl.name, pl.kind);
                }
            }
        }
    }
    println!("{checked} sites built, {raised} raised surfaces");
    assert!(checked > 10 && raised >= 2);
}
