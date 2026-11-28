# Playthrough: The town as he walks it

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P26 A building stands across the High Street pavement by the Post Office.** `gpu-1/01-out`
  1:43-1:58 (`frames/t00104.jpg`), `08-the-ordeal` 1:59 and both WebGL runs: the gable reaches the
  kerb at (-496, -573) and he walks into it for 12-24 s (the report's `blocked on the way` finding).
  Likely `map/src/town/graph.rs` (a plot or building over the pavement). Fixed when: `blocked`
  findings there are gone.
  **Done.** The gable was the Post Office's front parade, square to the map instead of to its
  site (P24's fix turns it). Checking every site and building against the roads found more: the
  sites are stood back from the authored roads only at 20 points round their edge before the
  districts' streets are laid out, and those streets keep only their centre lines 3 m off a
  site. The Post Office's site reached over Dorman Street, The Miners Arms' stood across School
  Lane (its walls in the carriageway), six more over streets; Cold Keld Farm's barn stood on Keld
  Lane and Carr House Farm's house on a lane. Fix: a site an authored road runs deep into is
  searched clear of every authored road's pavement before the streets (`layout::build`); after
  them it is moved a little if it can be (`layout::resite`: the Post Office 4 m, The Ship Launch
  8 m; nothing else moves) and otherwise is paved and kerbed only off the roads
  (`graph::site_paving`: St Hilda's, the Wagon and Horses, Savemore, Whinney Garth Shops, the
  Drovers Arms, Langrigg School, The Miners Arms), and a railing that would cross a carriageway
  is left open there (Langrigg School's fence across Moss Road); farms face their nearest road,
  stand back from every road and take their track from the gate (`layout::stand_farms_back`).
  Tests `town::graph::tests::no_building_stands_on_a_road_or_its_pavement` (4,700 buildings over
  the town's 631 tiles) and `every_named_site_is_paved_off_the_roads`. Shots: `fix-town`
  01/02/05/06, before in `out/fix-town-before/fix-town/`, after on both clients
  (`out/webgpu/fix-town/`, `out/fix-town/`).
- [ ] **P27 Vehicles parked on pavements and in odd places.** `01-out` 3:32 Herring Street, two cars
  wholly on the pavement (`frames/t00212.jpg`); `gl-1/01-out` 2:01 a van across the pavement nose
  to a wall; `04-the-old-man` a purple hatch on the allotment path (`ev/e000007.jpg`); `06-market-day`
  3:38 a saloon in the middle of the Market Place, which the stall job's "stock from the van"
  marker points at (`frames/t00218.jpg`); Sophi's van with wheels on the pavement (0:32, 4:04).
  Re-check after the parked-cars merge. Fixed when: none of these in a re-run.
  Seen again in batch `ptE` (2026-11-26, main `175c09a`): `continuous` 2:16-2:56 Forge Street
  (-764, -475), two cars nose-on across the pavement and a wheelie bin close it; the walk home in
  01 is blocked 40 s (the game's `way` goes round walls, not cars) and jumps
  (`frames/t00150.jpg`); `06-market-day` 0:32 Sophi's van drives along the pavement at 11 km/h
  (`frames/t00032.jpg`).
  Partly fixed (integration H, 2026-11-26), left open: Forge Street: cars up on the pavement
  leave a 0.9 m walkway (parking.rs walk_by). 06: a parked kerb van was adopted as Sophi's
  (adopt_vehicle now skips untouched parked cars); her van's mark is now along the kerb. The
  older cases (Herring Street, 04's allotment path, the Market Place saloon) are not re-checked.
  Note: `sim::carry::tests::a_crowd_with_prams_never_overlaps_and_still_gets_about` is
  seed-fragile. Since M7 (per-subsystem streams, integration I) it runs seeds 41 and 46. Over
  seeds 30-59, 9 fail its kerb ratio (pram-pushers off the kerb more than the others: 42, 44,
  45, 49, 50, 52, 53, 59) or its stuck ratio (33); none overlaps by more than 0.031 m. (Seeds
  32, 40 and 49 also put a pram in a house wall on the High Street (-742, -612), where a parked
  van leaves 0.86 m; fixed by `Sim::out_of_walls`.) The kerb ratio is the open fault.
  Seen again in batch `gpu-2026-11-27` (2026-11-27, main `0cf9068`): `01-out` 2:10
  (`frames/t00130.jpg`) and along Seam Row 4:08-4:50; `04-the-old-man` 0:04, a red car on the
  allotment grass by the gate, behind Ladjo in all his close-ups (and in `days-tue`, `days-wed`,
  `days-thu` 0:00, `frames/t00001.jpg`); `09-the-exchange` 4:44 and 5:04, vans half on the
  Forge Row pavement (`frames/t00284.jpg`, `t00304.jpg`), 0:02 a red car on a front lawn
  (`ev/e000114.jpg`); `06-the-horse-fair` 4:12 a red van on the pavement by Whinney Garth
  shops (`frames/t00252.jpg`); `07-the-approach` 5:08 a car on the pavement in Unity Terrace
  (`frames/t00308.jpg`).
- [x] **P28 A fingerpost stands in the middle of a junction; Sophi's van drives through it.**
  `gpu-1/06-market-day` 1:36 (`frames/t00096.jpg`). Likely `map/src/town/signs.rs`. Fixed when:
  every fingerpost stands on a pavement or verge.
  **Done.** The post went 6 m along the first road out from the junction, on its right; where
  that road's corner is still the junction's (Garth Road coming up to Staithe Bank, five arms) it
  stood on the junction's tarmac. Fix: `Net::clearance` (how far a point is outside every
  carriageway, roundabout ring and plain junction's rim, `Net::junction_rim`); the fingerpost
  takes the first spot along the roads out that is half a metre clear (`signs::off_carriageway`),
  so do the name plates; guard-rail panels in a carriageway are left out (Langrigg School's gate,
  the High Street signals by Coble Row), the promenade lamps on The Front stand clear of its kerb
  and the town signs' boards half a metre from the kerb. Tests
  `town::signs::tests::fingerposts_and_name_plates_stand_off_the_carriageway` and
  `town::graph::tests::every_sign_and_post_keeps_off_the_carriageway` (every post, sign, lamp,
  pole, cabinet and railing panel in the town). Shots: `fix-town` 03/04 before and after.
- [x] **P29 Follow camera inside things.** A fingerpost and lamp posts (`03-graft` 1:56,
  `frames/t00116.jpg`), tree foliage (`05` 2:07, `t00127.jpg`), a stall awning (`06-market-day`
  3:42), the fair's tent and the varder (`06-the-horse-fair` 1:48, 2:30), racking (`10` 1:10), an
  escorting constable (`09` 7:28). Likely `core/src/sim/camera.rs` (collide with props, trees and
  people). Fixed when: none of these frames show the inside of a thing.
  **Done** for what is solid and for people (the other agents' cut shots are theirs). The camera
  cast a ray back from him and stopped 0.4 m short of what it hit: a ray slips past a post or a
  lamp column by a hand's breadth, and a fingerpost's arms were not solid at all. Now a 0.3 m
  ball is cast (`World::cast_sphere`), against buildings, walls, posts, lamps, signs, the
  fingerposts' arms (`Cell::screens`: the camera keeps out of them, nobody walking under bumps
  into them) and the people about; with no room behind him it looks down from higher over him
  (`Cam::lift`); it comes in at once and eases back out (2.5/s), so a post passing behind him
  does not make it jump. The over-the-shoulder point keeps out of a wall beside him. Tree
  foliage, stall awnings, the fair's tent and racking are not solid and are not covered. Test
  `sim::camera::tests::the_follow_camera_keeps_out_of_posts_arms_and_walls`; scenario
  `follow-camera` (walking by the fingerpost, along the High Street's lamps, back to a yard wall,
  driving), before `out/fix-town-before/follow-camera/`, after `out/webgpu/follow-camera/`.
  Playthrough `fix-town` (01, 03, 08 on WebGPU): all three finish, no fires, heat 0, no
  `blocked` at the Post Office (08 walks past it at 2:00 without a stop). Left: walking under a
  glass bus shelter the camera stops above its roof, which then fills the view
  (`fix-town/08-the-ordeal/frames/t00116.jpg`).
- [x] **P30 The passenger ride in 06 overshoots the market by 2.5 minutes.** `gpu-1/06-market-day`:
  the ride's lines end at 0:52; the van passes Skelby Market Place at 2:18 and drops him on Lowther
  Street at 3:22 (`frames/t00138.jpg`, `t00202.jpg`). Likely `story/scenes/06-market-day.txt` mark
  `drop`, `core/src/driven.rs`. Fixed when: the ride ends at the market soon after the lines.
  (Done: the ride arrived only within 11 m of the mark, and `drop` is 5 m back from the market's
  front on its own ground, 12 m and more from the lane; the van passed it, drove on with no route
  left and came back round by chance. It now pulls up at the point of the road it is driving
  along that is nearest the mark (`Driven::stop`), the first time it gets there:
  `driven::tests::she_pulls_up_at_the_market_the_first_time_she_gets_there`.)
- [x] **P31 Getting stuck on the way.** The ride home from the fair stops against the Fair Field
  hedge for 30 s (`06-the-horse-fair` 1:58-2:28, `frames/t00125.jpg`; the run jumped); the trap
  backs and fills by a bench on The Green (`03-graft` 4:42); the `cover1` mark in 10 is behind the
  racking (0:44-1:06, `frames/t00050.jpg`); he walks into the wall beside the store-room door
  (`10` 0:28). Some may be the driver; check each with the video. Fixed when: no `travel` findings
  in those runs.
  (Done. All four were the driver steering a straight line off the road graph: into the Fair
  Field's hedge (the nearest road is across it), at a bench, at the store room's wall beside its
  door and behind the racking. The game now finds a way round what is solid (`Sim::clear_way`,
  `core/src/sim/way.rs`, harness command `way` and snapshot field `way`): through a field's
  gate or a doorway; the driver follows it for the stretches off the road graph, asks it again
  when stuck, and starts a journey over when he is pulled out of the seat. `sim::way::tests`
  (a gateway in a thin wall, from the open and hard against it; out of the store room by its
  door). The way round off the road is taken at a walk (at a trot over the pavement the mare ran a
  walker down and brought the police). Batches `fix-fights` (06-market-day, 10: the floor stage
  4 s, was 44 s) and `fix-fights-b` (03, 06-the-horse-fair: the ride home walks across the Fair
  Field to its gate and on home, 164 s): no `travel` finding.)
- [x] **P32 He walks through the trap's wheel and shafts to board it.** `gpu-1/02-the-green` 2:54
  (`frames/t00174.jpg`), `02-the-green-try1` 4:15 (`t00255.jpg`). Likely `core/src/sim.rs`
  boarding point for traps. Fixed when: he walks round to the seat.
  (Done: `Sim::try_enter` took anybody closer in than the door's line as being on the wrong side
  and sent him round the far corner, across the trap; a trap's step is always on his side, so he
  went through the wheel or the shafts. Now one on the right side steps out to the door's line
  and goes along it, or round the near corner from off an end; `sim::tests::he_walks_round_to_the_trap_step_not_through_the_wheel_or_the_shafts`
  tries 144 starts round a trap; scenario `mount-trap`.)
- [ ] **P71 A trap through a hedge and through a car; a scrambler parked inside the cob.** Batch
  `gpu-2026-11-27`: `06-the-horse-fair` 2:12-2:14 (`frames/t00132.jpg`, `t00134.jpg`, video
  133.2-134.6 s) on the drive home the horse and trap go through a hedge in Fair Field;
  `03-graft` 6:06-6:08 (`frames/t00366.jpg`, `t00368.jpg`) a passing trap's horse drives through a
  red car on Garth Road; `02-the-green` 6:38 (`frames/t00398.jpg`) at the Beck Drive garages a
  red scrambler stands inside the found cob, the horse's legs through the bike. Likely the traps'
  steering and collisions with hedges and parked cars, and the parked motos' spots not kept off a
  scene's vehicle mark (`core/src/scramblers.rs`, `story/scenes/02-the-green.txt`). Fixed when:
  none of these in a re-run; a hedge stops a trap.
- [ ] **P72 The Vertical Pier is not on the far map.** Scenario `front` shot 15
  `vertical-pier-from-the-coble-landing` (run 2026-11-27 on main `0cf9068`, and the same in the
  author's own run in slot `front`; the shots were then named `spire-*`, the tower's first
  name): from (112, 5, -872) looking at the tower (183, 14, -440), 437 m off, Skelby Pier stands
  on the horizon at the left but there is no tower at the middle of the frame, where a 30 m
  tower would stand well over the roofs. Its far stand-in (`spire::far`) is not drawn, or not
  where the tower is. Shots 16 and 17 (`vertical-pier-from-whinney-lane`,
  `vertical-pier-from-staithe-bank`) look into a terrace's roof and a pub's front at 5-6 m
  height, so they show nothing of it either (the scenario's cameras: put them higher or further
  back). Fixed when: shot 15 shows the tower over the roofs, and 16 and 17 see it.
- [ ] **P73 Mirror slabs of water stand out of the slope by Raven Howe Road.** Batch
  `gpu-2026-11-27`, `07-the-approach` 9:02-9:12 (`frames/t00542.jpg`, `t00546.jpg`, `t00548.jpg`):
  on the moor road's right bank a flat sky-reflecting water surface at one height cuts through the
  sloping ground in jagged slabs. Likely a pond or puddle level laid over a slope
  (`map/data/` water, `ground.wesl` puddles). Fixed when: no reflecting slab shows on the slope.
