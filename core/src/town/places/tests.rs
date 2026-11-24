//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::town::graph::tests::{check, tile_hashes};

/// The landmarks: the market, the church, the bus and railway stations, the scrapyard, the
/// works, the football ground, the viaduct, the pier, the quay and the warehouse, the fair
/// field, the cemetery, the allotments, a parade of shops.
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
];

/// What each tile hashed to when this was written (see `graph::tests::check` to update it).
const GOLDEN: &[(&str, u64, u64)] = &[
    ("whinney garth shops", 0x31004f4fe47ea3c6, 0x232530a7c0c6f65e),
    ("pigeon bank allotments", 0xe8c753a081730c19, 0x51522236395725a5),
    ("market place", 0x62dd233a75c8ca56, 0x02e255f0d9713b4a),
    ("st hilda's church", 0xf16e6944c7d86077, 0xaebb5a93b4ff274c),
    ("bus station", 0xb80673dc1ab79d8e, 0x573bf759e5556992),
    ("hartwell's yard", 0xcca4958edcc84b71, 0x51522236395725a5),
    ("power station", 0xc46152bcd08e6724, 0xa960d954bb2cf674),
    ("gas works", 0x54873a75b1221e2d, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0x2f553e87cace91d5, 0x51522236395725a5),
    ("viaduct", 0xa80b1cc4aa1685ce, 0x8dfd0f34993adc51),
    ("station", 0x37d12023490eaac8, 0x51522236395725a5),
    ("pier", 0x68915bd3bda262ca, 0x51522236395725a5),
    ("coble landing", 0x23ed60c0991bb5fd, 0x334e0eb79fe5ab34),
    ("mallone's warehouse", 0x90405fd97f7e0ff5, 0x3feba9b90be94513),
    ("fair field", 0xb55c282d802c5fed, 0x51522236395725a5),
    ("cemetery", 0x194961feaf25b8f0, 0x51522236395725a5),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}
