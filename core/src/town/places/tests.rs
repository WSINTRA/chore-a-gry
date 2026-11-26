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
/// Re-blessed: turning heads and road ends kerbed (`graph::head_kerb`, `end_kerb`): whinney
/// garth shops near (the turning heads in it, Chapel Road's by the shops among them: a kerb face round each, its pavement joined to the
/// street's, the street's own strips stopped at the head, and the site paved only to the back of
/// the head's pavement, `Net::clearance`) and kwik valu near (the end of Lamp Street: a kerb
/// across it and the pavement round it); far stand-ins and every other tile as they were.
/// Re-blessed: the scrapyard's stacks (`scrap_stacks`): hartwell's yard near tile only. Its
/// scrapped cars are whole shells now (panels and doors in faded colours, no wheels or glass), each
/// lying on the roof of the one below by the shells' bounds and the bottom one on the concrete,
/// drawn from where each stack stands instead of the tile's random sequence, the side stacks
/// turned along their fences as their colliders always had them; far stand-in as it was.
/// Re-blessed: the allotments rebuilt (`places/allot.rs`): pigeon bank allotments near (the beds
/// on allotment soil, the planting in `Parts::veg`, carpet, compost bins, baths, barrows, forks,
/// sheds turned to their plots with padlocks, and the field hedge that ran through the site
/// taken out) and far (its sheds and tall rows as stand-ins, where it had none); nothing else.
/// Re-blessed (integration E, the allotments over the garage doors): pigeon bank allotments near
/// only, as T_ALLOT and T_SOIL moved one slot on (both branches took T_CRAG + 1; the garage doors
/// kept it). With the branch's slot numbers the tile hashes to its own 0xac364dbb95ca9e0b.
/// Grown: the two supermarkets' tiles (`town/superstore.rs`: the shop windows, the lobby and the
/// automatic doors, whose leaves are hashed with the tile); every other tile as it was.
/// Re-blessed: V35 (`town/sitepave.rs`): a site is paved only round what its builder lays with
/// `top`, and where a street comes onto it its paving and surfaces are cut along the back of the
/// pavement instead of in whole 2 m squares: whinney garth shops (its car park and grass not over
/// paving, the turning head at Chapel Road's end cut along its pavement), pigeon bank allotments,
/// market place, bus station, hartwell's yard, power
/// station, gas works, beck lane ground, cemetery: their paving no longer laid under their own
/// tarmac, grass and concrete, near tiles only; far stand-ins as they were. St hilda's (whose
/// tile holds none of its surfaces) and the rest as they were.
/// Re-blessed (integration E, the site paving over the rest): market place, bus station, power
/// station, gas works, beck lane ground and cemetery near hash to the site paving branch's own
/// values; whinney garth shops (garage doors), pigeon bank allotments (the allotments, their
/// slots), hartwell's yard (the scrap stacks), kwik valu and savemore supermarket (the doors and
/// windows) are new near hashes for each branch's change with the site paving's; every far
/// stand-in as it was.
/// Re-blessed: Beck Lane Ground rebuilt as a 90s all-seater (`town/stadium.rs`,
/// docs/STADIUM.md): its site 104 m square instead of 64 (`layout::site_half`), so it stands
/// further back from Beckfoot Road and the tile holds the stands, roofs, pitch and frontage in
/// place of the walled pitch and its pylons (near); its far stand-in is new (the stands, roofs and
/// pitch as blocks and the floodlights as specks, where there was none: far). Every other tile
/// as it was, the car park beside it (`area carpark`) included, which lies in the tiles east.
/// Re-blessed (integration E, the stadium over the rest): beck lane ground near 0x8d20a01ed6cbc129
/// (the branch's) -> new: the stadium's three texture slots moved after the allotments' (T_CLAD,
/// T_SEATS, T_PITCH = T_SOIL + 1 to + 3; with the branch's numbers it hashes 0xb9ffb8eb45654715)
/// and the site paving's rule (paved only round the builder's own surfaces, cut along the road)
/// now applied to the new ground's site. Its far stand-in is the branch's; every other tile as
/// it was.
/// Re-blessed: the sign font's lowercase `p` redrawn (`tex::FONT_LOWER`; it read as an `f`, "The
/// Shif Launch"): whinney garth shops near (its name board, "Shops") and st hilda's church near
/// (the "ALL 50p" cards in a shop window there, `shopfronts.rs`); far stand-ins and every other
/// tile as they were.
/// Re-blessed: V44, the sign font (`signfont.rs`): near tiles only, every one with lettering in
/// geometry: the name boards (whinney garth shops, pigeon bank allotments, st hilda's church,
/// cemetery: in the serif face), the plates, fingerposts and fascias (market place, bus station,
/// hartwell's yard, beck lane ground, station, mallone's warehouse, kwik valu, savemore
/// supermarket). Boards and plates keep their size; far stand-ins and the tiles with no lettering
/// (power station, gas works, viaduct, pier, coble landing, fair field, the prison) as they were.
/// Re-blessed (integration F, the map leftovers over the sign font): whinney garth shops near
/// (its lettering in the sign font; its turning heads kerbed) and kwik valu near (its fascia and
/// plates in the sign font; the end of Lamp Street kerbed), both branches' changes together;
/// every other line one branch's own value.
/// Re-blessed: the ground stood on is the ground drawn (`roads/tests_height.rs`): every near
/// tile, its ground's mixed squares now cut along the lattice square's diagonal and lying on its
/// two flat triangles, and whatever stands on `ground_y` moved by up to a few centimetres with it
/// (the smooth surface through the corners it was); the far stand-ins that stand on the ground
/// (their boxes, drums and walls) likewise.
/// Re-blessed (integration F, one ground height over the sign font and the map leftovers): the
/// near tiles with lettering (whinney garth shops and kwik valu with their kerbs too, pigeon bank
/// allotments, market place, st hilda's church, bus station, hartwell's yard, beck lane ground,
/// station, mallone's warehouse, cemetery, savemore supermarket) take both changes; every other
/// line, near and far, is the ground branch's own value.
/// Re-blessed: more cobs (`core/src/coats.rs`): the fair field near 0x7df7c025a18c2807 -> new: a
/// second tether line of nine cobs behind the first, one in each coat that line did not have,
/// and every cob there with markings of its own (the tile hash now takes in each horse's
/// markings); its far stand-in and every other tile as they were.
/// Re-blessed (integration F, more cobs over one ground height): fair field near, both changes
/// together (the second tether line and the markings; the lattice ground they stand on); every
/// other line as it was.
/// Re-blessed: V36 (`signals.rs`): bus station near, whose tile holds two heads of the signals at
/// High Street x Carr Lane x Church Street: their lenses no longer glow in the tile (the renderer
/// lights one aspect) and that junction's approaches have solid stop lines. Every other tile as it
/// was.
/// Re-blessed (integration F, the signals over the cobs): bus station near, both changes (the
/// signals' unlit heads and stop lines; the lettering and lattice ground before); every other
/// line as it was.
/// Re-blessed: V47 (`town/works.rs`): power station near (cooling towers of weathered concrete
/// on raked legs, the banded chimney with its lights, the turbine hall and boiler house, coal
/// stock and conveyor, the switchyard and a pylon, the palisade) and gas works near (the gas
/// holder in two lifts of riveted plate in its guide frame, the mains, valves and governor house,
/// the palisade); V51: pigeon bank allotments near (the sheds' water butts ribbed, a lid and a
/// tap). Far stand-ins and every other tile as they were.
/// Re-blessed (integration F, the moor pass over the light bar): power station, gas works and
/// pigeon bank allotments near take both changes (the rebuilt works and the ribbed water butts;
/// the lattice ground, and for the allotments the sign font's board); every other line as it was.
/// Re-blessed: V43 (the copy-paste on facades): whinney garth shops, market place and st hilda's
/// church near (their parades' flats' brick picked by where each is instead of every third bay,
/// at most one agent's board a parade from `tex/decals.rs`, an empty shop's board on its fascia
/// and tags on its shutter, a single shop's left-hand neighbour found across a short gap), and gas
/// works near (its shed's units lose the painted "DAZ", a tag on one by where it is); far
/// stand-ins and every other tile as they were.
/// Re-blessed (integration F, the decals over the pop watcher): whinney garth shops, market place
/// and st hilda's church near take both changes (boards, tags and empty-shop fronts; the
/// lettering, kerbs and lattice ground); gas works near the rebuilt works with the decals
/// branch's tag on its shed's brick (`shed(.., true)`, as that branch gave the old gas works'
/// shed); every other line as it was.
/// Re-blessed: the field hedges (`town/hedge.rs`, `tex/hedge.rs`): near and far, pigeon bank
/// allotments (Cob Close's hedge beside it and the hedges of the fields round Whinney Ings as
/// hedgerows on the new atlas, their gates and colliders), viaduct, station, coble landing,
/// cemetery and savemore supermarket (field hedges, or garden hedges' sprays, in or near them,
/// the sheep put down further off; the far map's hedge ridges where field boundaries cross
/// their tiles). Every other tile as it was.
/// Re-blessed (integration F, the hedgerows over the rest): pigeon bank allotments, viaduct,
/// station, coble landing, cemetery and savemore supermarket, near and far, take both changes
/// (the hedgerows and the pastures' tidy hedges near, the hedge ridges far; over the lattice
/// ground, lettering and the rest before). Every other line as it was.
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
