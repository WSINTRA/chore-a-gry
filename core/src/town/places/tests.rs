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
    ("whinney garth shops", 0xaa9c10ef4e6f9894, 0x232530a7c0c6f65e),
    ("pigeon bank allotments", 0x824aa64a6dc6d253, 0x51522236395725a5),
    ("market place", 0x6a0a791ae8384af3, 0x02e255f0d9713b4a),
    ("st hilda's church", 0x35809d2ed3187325, 0x9af5d5abba65b5ac),
    ("bus station", 0xcf63cd2e4cb541fc, 0x573bf759e5556992),
    ("hartwell's yard", 0x7790f2ab22a615c1, 0x51522236395725a5),
    ("power station", 0x77e9cc4a86e9daab, 0xa960d954bb2cf674),
    ("gas works", 0x54873a75b1221e2d, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0xfa0371406cbba569, 0x51522236395725a5),
    ("viaduct", 0x3e395391aa00b201, 0x51522236395725a5),
    ("station", 0x63c13cbc3316dbf1, 0x51522236395725a5),
    ("pier", 0x5b3ea7378179c10c, 0x51522236395725a5),
    ("coble landing", 0xcb64e86586e69f07, 0x334e0eb79fe5ab34),
    ("mallone's warehouse", 0x9f85a9a2b618448f, 0x3feba9b90be94513),
    ("fair field", 0xb55c282d802c5fed, 0x51522236395725a5),
    ("cemetery", 0x6e37a795dcaa838a, 0x51522236395725a5),
];

/// Characterisation: every landmark's tile is built as it was.
#[test]
fn every_golden_tile_of_the_landmarks_is_built_as_it_was() {
    check(&tile_hashes(TILES), GOLDEN);
}
