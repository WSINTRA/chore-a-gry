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
    ("whinney garth shops", 0xaa32024238e3febb, 0x232530a7c0c6f65e),
    ("pigeon bank allotments", 0x2d3bf4a7e72f8d62, 0x51522236395725a5),
    ("market place", 0x1d3b70fdf81eedfc, 0x02e255f0d9713b4a),
    ("st hilda's church", 0x9ed942ceac00f4ff, 0xaebb5a93b4ff274c),
    ("bus station", 0x49fa2ed5756b3c62, 0x573bf759e5556992),
    ("hartwell's yard", 0x69029374a7a8dcc4, 0x51522236395725a5),
    ("power station", 0x2c520644931ce047, 0xa960d954bb2cf674),
    ("gas works", 0x46af5af72b73e75d, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0x2de0074a5e9ddabd, 0x51522236395725a5),
    ("viaduct", 0xd3dc0baf85aba752, 0x09060cd0e443dad1),
    ("station", 0x65b4e65d61ba2f02, 0x51522236395725a5),
    ("pier", 0x68915bd3bda262ca, 0x51522236395725a5),
    ("coble landing", 0xf10ab99129cd907a, 0xd860dbe58cf1e6ec),
    ("mallone's warehouse", 0x22dded00a9528c8d, 0x3feba9b90be94513),
    ("fair field", 0xb55c282d802c5fed, 0x51522236395725a5),
    ("cemetery", 0x7508e574cf5b9e9e, 0x51522236395725a5),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}
