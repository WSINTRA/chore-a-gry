# Golden history (frozen)

The goldens (the told stream in `core/src/app/tests.rs`, the tile hashes in
`core/src/town/graph/tests.rs` and `core/src/town/places/tests.rs`, the texture slots in
`core/src/tex.rs`) used to carry a paragraph in the test for every re-bless. Those chronicles
were taken out of the code (docs/MAINTENANCE_REVIEW.md, M4): a re-bless is explained in its
commit message, not in the test, and not here. Do not add to this file.

Most of the old notes are already in commit messages (`git log -S'<old value>'`, or
`git log -i --grep=re-bless`). The ones below said something no commit message did (a field
list, a correction, a branch's own value), so they are kept as they were written, each with
the commit whose message comes nearest. The full chronicles as they last stood are in
`git show ba8e8ad:core/src/app/tests.rs` (and the same for the other three files).

## The told stream: `app::tests::what_the_page_is_told_is_as_it_was`

- (V17/V14: the scene has 3 nodes fewer at the start, field hedges and their trees and the
  street lamps being placed anew; nothing else told changes. 01-out now sets `cob.gone` as it
  begins, so `story_flags` and the save's `sf=` carry it from the scene's start; V24: the
  snapshot's new `humans_in_walls`. Kerb parking in the simulation: the snapshot's new `parked`,
  `parked_wrecks`, `car_parked`; the tiles' old kerb cars are gone (207 cars at the first frame,
  now 156) and with them their random draws on cell load, so traffic, traps and people differ
  from there on. HMP North Sands' gatehouse: 01-out starts him at the wicket in its arch, so
  from the story's start at frame 530 on where he is, what is ahead of him, the cut's camera and
  what follows differ; the 530 frames before are told as they were. P42's stand-down: from the
  scene's second frame (532) the heat of 1 is let go and the lookouts are held (`heat`,
  `heat_points`, `gang_lookouts`, the HUD's `level` and `cool`, the fight panel's `bias`, the
  siren in `audio`), so the police and the gang lad they would have sent never come (`humans`,
  `cars`, `nodes`) and the traffic drawn after that differs (a horse and trap at frame 610:
  `traps`, `trap_dist`, `hooves`); frames before the scene are told as they were. 01-out keeps
  the prison road clear of traps (`clear kerb 250 traps`): that trap, drawn 202 m from him on
  the Coast Road, is a car instead (the same draws: `cars` as before; `traps`, `trap_dist`,
  `hooves`, `nodes`)) (nearest commit message: `92fad67`)
- the fights and travel merge: the snapshot's new `way` field (empty all run); with it taken out
  the stream is byte-identical (nearest commit message: `8d54abf`)
- P33/P37: the snapshot's new `fx_stand_ins` (0 all run); diffing TOLD_DUMP against the last
  golden's stream, that field is the only change (the knockdown, shop and hat changes tell
  nothing here) (nearest commit message: `7acb1d5`)
- P24/P26/P28/P29 town (sites cleared of the roads, traffic out of dead ends, bends curved, the
  follow camera's ball): the map's sites (`places` lm/net), the job boards and the job's place,
  `props`, `parked` 31 -> 40 with `parked_seen` and `cars` (kerb spots by the moved sites),
  `gang_lookouts`, the camera (`cam`, `cam_yaw`, `heading`, `x`, `z`, `y`, `ahead`), the fight
  there (`box_*`, `onlookers`, the fight panel) and the traffic's draws after (`humans`,
  `nodes`, `traps`, `trap_dist`, `bus_dist`, `g*_dist`, `sheep_dist`, `horse_dist`, HUD `blips`,
  audio, radio). The branch's own TOLD_DUMP against its base differs in the same 45 fields; only
  `parked_seen` (the kerb cars' field) is new here (nearest commit message: `ec02d81`)
- the hand-overs (P10: once under way, traffic comes on only out of sight; the snapshot's new
  `trap_pops`, 0 all run): from frame 22 one car fewer comes on (`cars`, `nodes`), a trap later
  (`traps`, `trap_dist`, `hooves`), and the random draws after differ: the spar goes otherwise
  (`box_*`, the fight panel, `hurt`, `sfx` thud, `onlookers`), the camera and his position by
  hundredths, the people and the traffic about (`humans`, `g*_dist`, `horse_dist`, `sheep_dist`,
  `bus_dist`, `parked_seen`, HUD `blips`, audio, radio). The branch's own TOLD_DUMP against its
  base differs in the same kinds of field (38; the extra here are main's `sheep_dist`,
  `bus_dist`, `parked_seen` and more of the spar's) (nearest commit message: `3f4fc75`)
- cut staging P13-P21: `nodes` one more all run (the call box's receiver under Ladjo's palm,
  shown only with the `phone` gesture); 01's release cut closes its set (P13), so from frame 547
  the car that came on by the prison road does not (`cars`), and the draws after put out a
  passer-by more from 589 (`humans`). The branch's own TOLD_DUMP against its base (e48a39c)
  differs in exactly these three fields (its note that it was byte-identical was wrong) (nearest
  commit message: `302e38f`)
- fight readability (harness/tasks: the creative review's #15): the 530 frames up to the spar at
  frame 90 are told as they were; from frame 91 the fight camera is the new, closer one (`cam`,
  `cam_yaw`), the snapshot's new `box_foe_move box_foe_wind box_hitstop box_keys box_keys_shown
  box_story box_set` and the fight panel's `keys story set` are there all run, the cross and
  body shot wind up longer and a clean blow holds the world for 2-4 frames (so the snapshot's
  `t` runs that much behind the clock from the first one landed), the spar goes otherwise
  (`box_*`, the fight panel's `foe` and `gd`, `sfx` gains `punch` and `block`), the first
  fight's key strip marks the save dirty once more (`save` 5 -> 6, each with the new `bk=` and
  `bg=`), and the random draws after differ (`humans`, `cars`, `nodes`, `traps`, `trap_dist`,
  `parked_seen`, `bus_dist`, HUD `blips`, audio, radio, hooves). Compared field by field against
  the base's TOLD_DUMP: nothing differs before frame 91 (nearest commit message: `35af0f4`)
- townsfolk and the busker: the page is told a new `busker` panel every frame (`vol` 0, `pan` 0:
  nobody is busking where this run goes) and the snapshot carries `busker_d` (-1), `busker_vol`,
  `busker_pan`; passers-by and people at places are now and then one of the townsfolk of their
  district (`sim::folk_look`: their look, no random draw), so `nodes` differs (a pram, a trolley
  or a guitar on some), and the pensioners and mums walk slower (`sim::walk_pace`), so from the
  first such walker the people's places, the traffic that waits for them and the draws after
  differ (`humans`, `cars`, `traps`, the HUD's `blips`, the audio). The V29 fix (a pushing car
  stops for a kerb car square ahead) tells nothing new here: the hash is the same with and
  without it (nearest commit message: `13d517a`)
- the stray dogs (`strays.rs`): the snapshot's twelve new fields (`strays`, `stray_dist`,
  `strays_off`, `strays_hit`, `stray_pops`, `stray_act`, `strays_barking`, `strays_chasing`,
  `strays_moving`, `stray_barks`, `stray_scatters`, `stray_chases`); no pack's haunt is near
  where this run goes, so they read 0 (-1, "") all run. TOLD_DUMP against its base (164e4be),
  line by line and field by field, differs in exactly these fields: `nodes`, the traffic and the
  people are byte-identical (the strays' own ids and dice draw nothing from theirs) (nearest
  commit message: `a827ca9`)
- visemes M3/M8: the snapshot's new read-only `lips` and `lips_other` (the gap between the
  middles of the lips, mm); with those two taken out of the snapshot the stream hashes to the
  last golden (0xf65fda438a5dd64c), so nothing else told changes (no take plays here) (nearest
  commit message: `62c5f0f`)
- "Till the fair" (story/director/days.rs, G7, G8): the snapshot's new `story_day story_daytext
  story_offer story_offers story_want story_want_x story_want_z story_bark` (empty or 0 all run)
  and `kit` (0); the save's new `kit=0`; the story panel's new `day` (""); the lent van's toast
  no longer names a giver ("HOT LOAD: A VAN LENT FOR 30% OF THE TAKE"). TOLD_DUMP against its
  base differs in exactly these and nothing else (nearest commit message: `19f1b23`)
- integration D, the days over the horsebox: TOLD_DUMP against the horsebox merge's differs in
  the fields the branch's own differs in against its base (the snapshot's `story_day
  story_daytext story_offer story_offers story_want story_want_x story_want_z story_bark kit`,
  the story panel's `day`, the saves' `kit=`, the lent van's toast) and nothing else (nearest
  commit message: `19f1b23`)
- The Quarry (harness/tasks/roseberry.md): frame 1's `places` (the hill's places, paths, car
  park and terrace; the farms moved; the lanes kept off the hill), and five authored roads more
  renumber the network's edges, on whose numbers the kerb cars, the traffic's routes and the
  lamps hang, so the run's draws differ from the first frames: the traffic and people about
  (`cars`, `nodes`, `humans`, `g*_dist`, `horse_dist`, `sheep_dist`, `bus_dist`, `parked_seen`,
  HUD `blips`, audio, `hooves`, radio), the spar (`box_*`, the fight panel, `sfx` thud and step)
  and one call more (3884). The branch's TOLD_DUMP against its base differs in those kinds of
  field (nearest commit message: `14f2cb9`)
- stable placement keys (harness/tasks/map.md M16: what is placed along a road, at a junction,
  on a plot or at a place draws on where it is, not its number; traffic and the police choose
  among the roads and junctions about by their keys): frame 1's `places` (the map's `net`
  bounds, its squares now on a lattice of their own), and from frame 0 the kerb cars (`parked`,
  `parked_seen`), the props, the traffic's draws (`cars`, `traps`, `trap_dist`, `horses`,
  `horse_dist`, `hooves`, `nodes`), so the run after: the gang's lookouts, the spar (`box_*`,
  the fight panel, `hurt` 3 calls not 1, `sfx` one more), his position and the camera by
  hundredths, the job's place, the people about (`humans`, `g*_dist`, `sheep_dist`, `bus_dist`,
  `light`, `onlookers`), HUD `blips`, audio, radio (3887 calls). (The Quarry's own value above
  did not match its own tree: 0x878992ee1dc6a72f at 30ff12e; this is against that) (nearest
  commit message: `33d0d18`)
- the site paving and the pubs (visual.md V35): the run is at the Drovers Arms. The page is told
  the beer garden's new `garden` panel every frame (640 calls more, 5167 in all) and the
  snapshot's `garden_*` fields; the pubs' garden benches are no longer props (`props` 128 ->
  122, two pubs loaded) and the match on the screen and the drinkers' pints are nodes (`nodes`);
  from frame 37 the evening's drinkers come into the Drovers Arms' garden (`humans` 22 -> 30),
  and the random draws after differ: the traffic (`traps`, `trap_dist`, `hooves`, `cars`), the
  spar (`box_*`, the fight panel, `hurt` 1 call not 2, `sfx` one fewer), his position and the
  camera by hundredths, the kerb cars (`parked`, `parked_seen`), the car he mounts (`car_*`),
  HUD `blips`, audio, radio. Every other line is told as it was (TOLD_DUMP against the merge's
  own, field by field) (nearest commit message: `14f2cb9`)
- Beck Lane Ground rebuilt (docs/STADIUM.md): frame 1's `places` only, its `areas` with the car
  park (`area carpark`) and its `lm` with the ground's point where its larger site stands (-770,
  -1013, was -774, -1036). The car park takes works plots, which renumbered the plots after
  them, and the hot-load job's cones (`catalog::lot_spot`) and the jobs' choice among plots
  (`find_plots`) were drawn on the plot's number: now on `plot_key`, so this run is otherwise as
  it was (checked against the base with TOLD_DUMP: the base with that change alone tells the
  same as before, and adding the car park changes only `places`) (the branch's value was
  0xbde2f96396b65a7d) (nearest commit message: `33d0d18`)
- the soft clocks (`clocks.rs`): the snapshot's four new fields (`clocks_d`, `clocks_vol`,
  `clocks_tick`, `clocks_found`) and nothing else: TOLD_DUMP with those fields taken out of
  every snapshot hashes to the value before (0xe42393a1813990a6); the run never comes near the
  clearing, and the map's `lm` leaves the clocks out (nearest commit message: `af16459`)
- V31 (no wood on the railway): TOLD_DUMP against the base differs only in the snapshots'
  `nodes` (3 fewer: far stand-ins along the line whose only content was the wood over it, now
  empty and not made) (nearest commit message: `c1b89f9`)
- the ground stood on is the ground drawn (`roads/tests_height.rs`): every snapshot gains
  `ground_rescues ground_rescue far_gap cam_ground hoof_sink`, and the heights it tells (`y`,
  `car_y`, `car_tilt`, `cam`) move by up to a few centimetres in town, the ground now being the
  lattice's two flat triangles a square and not the smooth surface through them (the base's
  value was 0xe42393a1813990a6) (checked in integration F: the branch's TOLD_DUMP against its
  base 175c09a, field by field, differs in those five new fields, `y` in 4 snapshots, `cam` in
  3, `car_y` and `car_tilt` in 1 each, all by a centimetre or a tenth of a degree, and also in
  the job panel's marker height `mk` (7 calls, a centimetre: it stands on the ground); nothing
  else) (nearest commit message: `7acb1d5`)
- pops (playthrough.md P57, P58: `sim/pops.rs`, what comes, goes or jumps within 80 m of the
  camera in sight): the snapshot's new `pops` (0 all run), `pop_last`, `people_pops` (1 from
  frame 166, the lad `gang lookout` puts down 16 m off; 6 from 461, where `stealth off` lets the
  docks' people back) and `horses_near` (0, 2 for the nine frames at The Green). TOLD_DUMP
  against its base (175c09a, 0xe42393a1813990a6) differs in those four fields only, in each of
  the 640 snapshots; with them taken out the lines are the same. (The crowd's wait for the
  camera to be off a spot when the day turns draws nothing and does not happen here: the hour is
  set once, at frame 0) (nearest commit message: `cf0fed4`)
- the field hedges (`town/hedge.rs`): TOLD_DUMP against the base differs in the snapshots'
  `sheep` (one to three fewer wherever the player is, e.g. 134 -> 132: put down clear of the
  hedges' reach, `graze_ok`) and `nodes` (a few dozen more, e.g. 1054 -> 1075: the hedges'
  levels of detail are nodes of the cells' planting) only (nearest commit message: `eba3ffd`)

## The ordinary tiles: `town::graph::tests::GOLDEN`

- Re-blessed: the garage doors (`Gen::garage_front`, `tex/garage.rs`): howe bank estate's near
  tile, whose garage courts now have openings with brick reveals, doors from the doors' atlas
  and T-handles in place of flat coloured boxes; its far stand-in as it was. Nothing else
  differs (the random draws the old door colours took are still made). (nearest commit message:
  `55bae78`)
- Grown: the soft clocks (`clocks.rs`, `town/clocks.rs`): the soft hour (the clearing, its dead
  oak, watches, stump and fallen limb, its trees taken out; far: the oak's grey pole) and raven
  gill lane deer track (the tile north of it, where the deer track leaves the lane: the track's
  pieces and the trees kept off it; far as before). Every other line as it was; hashing the 143
  tiles from (-34, -20) to (-22, -10) before and after, only these two differ. (nearest commit
  message: `36ac505`)
- Re-blessed: V31 (no tree, hedge or wall on the railway, `Gen::tree_kind`, `RAIL_TREE_CLEAR`):
  howe bank estate near only: the Beckfoot Branch runs through the tile, and a hedgerow tree
  that stood 0.6 m off the track's middle and the field walls that ran across the line are gone
  (the wall stops at `RAIL_HEDGE_CLEAR`); its turning heads and road ends lie in other tiles.
  The rest as they were. (nearest commit message: `ba8e8ad`)
- Re-blessed (integration F, the map leftovers over the sign font): howe bank estate near, both
  branches' changes together (its plates and fingerposts in the sign font; no tree or field wall
  on the Beckfoot Branch); every other line one branch's own value. (nearest commit message:
  `33d0d18`)
- Re-blessed: the ground stood on is the ground drawn (`roads/tests_height.rs`): every near
  tile, its ground's mixed squares now cut along the lattice square's diagonal and lying on its
  two flat triangles, and whatever stands on `ground_y` moved by up to a few centimetres with it
  (the smooth surface through the corners it was); the far stand-ins that stand on the ground
  (their boxes, drums and walls) likewise. (nearest commit message: `f7ab44f`)
- Re-blessed (integration F, one ground height over the sign font, the clocks and the map
  leftovers): start, the green, high street and howe bank estate near take both changes (the
  lettering, and for howe bank the rail clearance, over the ground's two flat triangles a
  square); the soft hour and raven gill lane deer track, near and far, are new on the ground
  branch's lattice ground (their clearing, track and pole now stand on `lattice_y`); every other
  line is the ground branch's own value. (nearest commit message: `7acb1d5`)
- Grown: The Quarry's tiles (the crag's west and east halves, the summit, the scree) added at
  the end, as rebuilt in rugged limestone (`town/rock.rs`, roseberry.md R20); every other line
  as it was. Against main before the rebuild they hashed: crag 0x22cc62be0574d5f3 /
  0xa20c45aaf4e1b7d1 (near, far: the blocks, beds and slabs for the broken face, its scree skirt
  and colliders, the fallen blocks, pavement and boulders; the far stand-in the coarse face for
  the boxes), crag east 0x4f3785ff114d34d2 / empty (near as the crag; far: the face's stand-in
  now reaches into it), summit 0x7dee2b8e278e8e86 (near: the cap's pavement, boulders and the
  pit's walls; far as it was), scree 0xbecde3f269fa3f27 (near: the fallen blocks; far as it
  was). (nearest commit message: `1b25624`)
- Re-blessed (integration F, the decals over the pop watcher): the heights and howe bank estate
  near take both changes (the agents' boards and tags placed by where they are; the lattice
  ground, and for howe bank the lettering and rail clearance); every other line as it was.
  (nearest commit message: `6ae7f9e`)
- Re-blessed: the field hedges (`town/hedge.rs`, `tex/hedge.rs`): start, high street, howe bank
  estate near (their garden hedges' leaf sprays moved from the trees' atlas to the hedges',
  `Parts::veg`, matt; the sheep put down a little further from hedges and walls, `graze_ok`) and
  bypass bridge near (its field hedges as hedgerows on the new atlas at three levels, field
  gates, ditches, hedgerow oaks and ashes, footprint colliders); the far stand-ins of high
  street, howe bank estate and bypass bridge, which hold a few field boundaries' far ridges
  (`far_hedges`) where there were none. The green, staithe bank terraces, the heights, hare
  ings, howe top and blea rigg mine as they were. (nearest commit message: `eba3ffd`)

## The landmarks' tiles: `town::places::tests::GOLDEN`

- Re-blessed: V35 (`town/sitepave.rs`): a site is paved only round what its builder lays with
  `top`, and where a street comes onto it its paving and surfaces are cut along the back of the
  pavement instead of in whole 2 m squares: whinney garth shops (its car park and grass not over
  paving, the turning head at Chapel Road's end cut along its pavement), pigeon bank allotments,
  market place, bus station, hartwell's yard, power station, gas works, beck lane ground,
  cemetery: their paving no longer laid under their own tarmac, grass and concrete, near tiles
  only; far stand-ins as they were. St hilda's (whose tile holds none of its surfaces) and the
  rest as they were. (nearest commit message: `14f2cb9`)
- Re-blessed: Beck Lane Ground rebuilt as a 90s all-seater (`town/stadium.rs`, docs/STADIUM.md):
  its site 104 m square instead of 64 (`layout::site_half`), so it stands further back from
  Beckfoot Road and the tile holds the stands, roofs, pitch and frontage in place of the walled
  pitch and its pylons (near); its far stand-in is new (the stands, roofs and pitch as blocks
  and the floodlights as specks, where there was none: far). Every other tile as it was, the car
  park beside it (`area carpark`) included, which lies in the tiles east. (nearest commit
  message: `173e6eb`)
- Re-blessed: the ground stood on is the ground drawn (`roads/tests_height.rs`): every near
  tile, its ground's mixed squares now cut along the lattice square's diagonal and lying on its
  two flat triangles, and whatever stands on `ground_y` moved by up to a few centimetres with it
  (the smooth surface through the corners it was); the far stand-ins that stand on the ground
  (their boxes, drums and walls) likewise. (nearest commit message: `f7ab44f`)
- Re-blessed: more cobs (`core/src/coats.rs`): the fair field near 0x7df7c025a18c2807 -> new: a
  second tether line of nine cobs behind the first, one in each coat that line did not have, and
  every cob there with markings of its own (the tile hash now takes in each horse's markings);
  its far stand-in and every other tile as they were. (nearest commit message: `e79609c`)
- Re-blessed (integration F, more cobs over one ground height): fair field near, both changes
  together (the second tether line and the markings; the lattice ground they stand on); every
  other line as it was. (nearest commit message: `ca97f48`)
- Re-blessed: V36 (`signals.rs`): bus station near, whose tile holds two heads of the signals at
  High Street x Carr Lane x Church Street: their lenses no longer glow in the tile (the renderer
  lights one aspect) and that junction's approaches have solid stop lines. Every other tile as
  it was. (nearest commit message: `b57995e`)

## The texture slots: `tex::tests::GOLDEN`

- Re-blessed and grown (V46, V45, V47): the crop and the moor (23, 24) mottled finely, with
  nothing in a repeat to stand out from above (the crop's rows soft, its canopy closed), and
  three slots at the end: T_RUBBLE, T_HOLDER, T_TOWER (`tex/works.rs`); every other line as it
  was. (nearest commit message: `e16c75f`)
