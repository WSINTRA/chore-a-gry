//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::town::graph::tests::{check, tile_hashes};

/// The landmarks: the market, the church, the bus and railway stations, the scrapyard, the
/// works, the football ground, the viaduct, the pier, the quay and the warehouse, the fair
/// field, the cemetery, the allotments, a parade of shops, and HMP North Sands' two cell blocks
/// either side of its gate.
const TILES: &[(&str, f32, f32)] = &[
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
];

/// What each tile hashed to when this was written (see `graph::tests::check` to update it).
const GOLDEN: &[(&str, u64, u64)] = &[
    ("whinney garth shops", 0x7fc0a5175818d890, 0xc23cb087618e9de2),
    ("pigeon bank allotments", 0xc39607f3ee9082ed, 0x51522236395725a5),
    ("market place", 0xea684162c0b2a422, 0x55e797b26807b89a),
    ("st hilda's church", 0x7a3e0bb1963cae02, 0x3095a52080dc4d15),
    ("bus station", 0x4506e22736864c36, 0x0eb119ac4e798ce7),
    ("hartwell's yard", 0x01ccce86545dfdd6, 0xc54cc7e0c9bbbc70),
    ("power station", 0x032461d5e1caf34d, 0xe2fa5966c782c584),
    ("gas works", 0x176e7d094fcaad44, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0xa9d7813b48a050e9, 0x51522236395725a5),
    ("viaduct", 0x9421fad48d6b54de, 0x8dfd0f34993adc51),
    ("station", 0x1458d1e02019df0a, 0x205c757a2e5c2e5d),
    ("pier", 0x9ce5d14f12243641, 0x51522236395725a5),
    ("coble landing", 0x3dce54029701f607, 0x334e0eb79fe5ab34),
    ("mallone's warehouse", 0x70cd779744a50286, 0x3feba9b90be94513),
    ("fair field", 0xb55c282d802c5fed, 0x51522236395725a5),
    ("cemetery", 0x6657c7646cab6254, 0x51522236395725a5),
    ("hmp north sands north wing", 0x55007a699c49181e, 0x51522236395725a5),
    ("hmp north sands south wing", 0x3beda9e04f7a954e, 0x51522236395725a5),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}
