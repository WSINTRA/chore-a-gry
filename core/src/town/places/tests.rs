//! Characterisation of the landmarks' builders: golden hashes of the tiles that hold the named
//! places of `town/places.rs` (the hashing is `town/graph/tests.rs`'s).
use crate::town::graph::tests::{check, tile_hashes};

/// The landmarks: the market, the church, the bus and railway stations, the scrapyard, the
/// works, the football ground, the viaduct, the pier, the quay and the warehouse, the fair
/// field, the cemetery, the allotments, a parade of shops, and HMP North Sands' two cell blocks
/// either side of its gate.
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
];

/// What each tile hashed to when this was written (see `graph::tests::check` to update it).
/// Re-blessed: P37: whinney garth shops, market place and st hilda's church near tiles (the
/// parades' yard doors and bins on the ground, `Gen::parade_backs`; st hilda's also its shops'
/// fronts, `row_shop`); far stand-ins as they were.
/// Re-blessed: P24/P26: whinney garth shops and st hilda's church (paved off Chapel Road,
/// Lowther Street; whinney's far stand-in too), market place (the Post Office moved, its walls
/// reach the tile), hartwell's yard (edge numbers). The first three also carry P37's parade
/// backs and fronts, so their near hashes are new to this merge; hartwell's yard is the town
/// branch's own.
/// Re-blessed: the new shop fronts (`town/shopfronts.rs`, `tex/fronts.rs`): whinney garth shops,
/// market place and st hilda's church near tiles (the parades' fronts drawn from the estates' and
/// the town's lists, the High Street rows' from the High Street's, and what they put out: the
/// barber's pole, the bookshop's box, the swing boards); far stand-ins as they were.
/// Re-blessed: the takeaways (`shopfronts::takeaway`: Parmos, Cedar Grill and Cheggs joining the
/// lists, no two takeaways side by side): whinney garth shops, market place and st hilda's church
/// near tiles (their parades' fronts move along the longer lists); far stand-ins as they were.
/// Re-blessed: the swing boards solid again (`Gen::swing_board`'s collider, taken off while the
/// traffic by the Post Office was chaotic): whinney garth shops, market place and st hilda's
/// church near tiles (one collider box more per board); far stand-ins as they were.
/// Re-blessed (integration D): the third facade atlas's slot number moved from T_BUS + 1 to after
/// the named cast's atlases (T_CAST_MORE, merged first); with T_ATLAS3 put back at T_BUS + 1 these
/// near tiles hash to the shop branch's values exactly. Nothing else differs.
/// Re-blessed: The Quarry (roseberry.md): whinney garth shops, market place, st hilda's church,
/// bus station, hartwell's yard, power station, station: edge numbers (five authored roads more:
/// lamps' sides, bins, postboxes), the fingerposts' arm for The Quarry, and a lamp kept out of
/// another road (`lamp_spots`).
/// Re-blessed (integration D, The Quarry over the rest): bus station, hartwell's yard, power
/// station and station hash to the Quarry branch's own values; whinney garth shops, market place
/// and st hilda's church, changed by both the Quarry (edge numbers, the fingerposts' arm) and the
/// shop fronts (the town's list, the third atlas), are new near hashes for the two together, their
/// far stand-ins the Quarry's.
/// Re-blessed: stable placement keys (see `graph::tests::GOLDEN`): whinney garth shops, pigeon
/// bank allotments, market place, bus station, hartwell's yard, fair field, cemetery (near), st
/// hilda's church (near and far): the street furniture, kerb cars, houses' kinds and shops round
/// them, drawn from where things are instead of their numbers; the rest as they were.
/// Re-blessed (integration D, stable placement keys over the rest): every tile the branch's own
/// value but whinney garth shops, market place and st hilda's church near, whose shops take their
/// fronts from the shop fronts' lists keyed by `plot_key` (the values its author computed in a
/// scratch merge, regenerated here).
/// Re-blessed: the garage doors (`Gen::garage_front`, `tex/garage.rs`): whinney garth shops' near
/// tile, whose row of lock-ups behind the parade is built with openings, doors from the doors'
/// atlas and T-handles in place of the painted facade slot; its far stand-in as it was.
/// Re-blessed (integration E, the garage doors over stable placement keys): whinney garth shops
/// near only, the branch's own change (the lock-ups behind the parade) on the keyed fronts.
/// Re-blessed: the scrapyard's stacks (`scrap_stacks`): hartwell's yard near tile only. Its
/// scrapped cars are whole shells now (panels and doors in faded colours, no wheels or glass), each
/// lying on the roof of the one below by the shells' bounds and the bottom one on the concrete,
/// drawn from where each stack stands instead of the tile's random sequence, the side stacks
/// turned along their fences as their colliders always had them; far stand-in as it was.
const GOLDEN: &[(&str, u64, u64)] = &[
    ("whinney garth shops", 0x26b928d0c18a707e, 0x958ffacbaec5e30e),
    ("pigeon bank allotments", 0x1d7770584b1976cf, 0x51522236395725a5),
    ("market place", 0xf2d4819c8c91df6f, 0xfbd33c210d2a0cc3),
    ("st hilda's church", 0x06b276d7689a3b0a, 0x355b10d72237b614),
    ("bus station", 0xd489bf913c6f0abd, 0x573bf759e5556992),
    ("hartwell's yard", 0x0057543dc009cda2, 0x51522236395725a5),
    ("power station", 0xa6d95bb2714b30e0, 0x8ce9d446b6b2fe35),
    ("gas works", 0x6891d8dee41c5e8b, 0xbdc249c2eb5da3a5),
    ("beck lane ground", 0x2de0074a5e9ddabd, 0x51522236395725a5),
    ("viaduct", 0x9aa05beeaf9edca7, 0x09060cd0e443dad1),
    ("station", 0xfe01ce8a8ad82967, 0x205c757a2e5c2e5d),
    ("pier", 0x9ce5d14f12243641, 0x51522236395725a5),
    ("coble landing", 0x1690547375e03956, 0xd860dbe58cf1e6ec),
    ("mallone's warehouse", 0xfd39cf616b635c52, 0x3feba9b90be94513),
    ("fair field", 0x7df7c025a18c2807, 0x51522236395725a5),
    ("cemetery", 0x56dc09b9826bdb86, 0x51522236395725a5),
    ("hmp north sands north wing", 0x55007a699c49181e, 0x51522236395725a5),
    ("hmp north sands south wing", 0x3beda9e04f7a954e, 0x51522236395725a5),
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
