# The map (user request)

- [x] **M1 The first view must not change.** See S1: all 81 cells are made before the first
  frame; the distant map (M3) is also built on the first frame.
- [x] **M2 A fixed, authored heartland with procedural edges.** Done: see "What was built" below.
  Original note: Today every block is derived from
  a hash of its coordinates: the same every session, but nobody chose it. The user wants "a map
  that's baked in, and the edges of it procedurally generated as we move towards the furthest
  edges". Make the central region (roughly 3 km square round the start: the home estate, the
  green, a town centre, the works, the seafront, a ring of farms and the nearest moor) a designed
  layout stored as data in the repo (a district-and-landmark plan plus a height map, editable by
  hand), built once into mesh packs that the client streams, with named landmark places (a pub,
  the scrapyard, the market, the horse fair field, a church, a viaduct). Beyond its border keep
  the current procedural generation, blended across a few blocks so the join does not show.
  Fixed when: the plan file exists and changing it changes the map; two sessions show the same
  heartland; jobs can name real places; `terrain`/`districts` scenarios still pass.
- [x] **M3 Distant land matches near land.** `render.rs` `Far` + `town/far.rs`: out to 24 blocks
  (1.9 km) every block is drawn from the same plan and rules as the real cell: its ground in the
  real texture with the carriageways between blocks at their class's width, buildings as boxes
  with roof colours (semis, terraces, towers by their real number of floors, parades, sheds,
  cooling towers, stacks, the gas holder, the church and spire, the viaduct, the mast, the
  engine house, the pier, floodlights), woods as blobs, hedges and walls as strips, the beck
  as a line of water. The boxes are 0.5 m smaller than the real buildings so they are hidden
  inside them once the cell loads; trees and hedges are left out wherever the real cell is
  loaded. Rebuilt every 320 m of travel (about as much work as the old plain mesh). Both
  clients. Scenarios `far`, `map-aerial` (`whole-town-from-very-high` is nearly all stand-ins).

**What was built for M2** (the plan is `map/data/*.txt`, the format `map/MAP.md`):
Skelby, 38 x 38 blocks. The Front with Coronation Amusements and Skelby Pier; Staithe Bank's
terraces climbing 20 m to the town centre (High Street, Skelby Market Place, the Post Office,
St Hilda's, the bus station, The Wagon and Horses, Savemore); Skel Beck running down a valley
across the north of the town with a stone bridge face at every road; Beckfoot Works on the flat
beyond it with Hartwell's Yard, the power station's cooling towers, the gas works and the Beck
Lane football ground; council estates on the edges (Whinney Garth, the home estate, with The
Green and the wagon; Carr Lane; Langrigg with its school; Howe Bank) and The Heights' tower
blocks; allotments, the cemetery, the Fair Field and Cob Close on the southern edge; farms,
woods and lanes all round; Skelby Moor to the north-west with the Raven Howe mast and a trig
point, Blea Rigg to the south-west with the ruined engine house; the brick Skelby Viaduct over
the beck's gill west of town; The Quarry on the west fields between them (a hill modelled on
Roseberry Topping, `network.txt` `hill`, `docs/ROSEBERRY.md`, scenario `quarry`), its collapsed
face to Moor Road, Keld Wood below it, the shooting box on its shoulder, a car park on Keld Lane
and a saddle to Blea Rigg's raised north end. Three main roads (Langrigg Road, Moor Road - High Street - Staithe
Bank, Coast Road). `M` in the game shows the map. Scenarios `map-aerial`, `landmarks`, `border`,
`far`.

Still wrong, roughly by how much it shows:

- [x] **M4 The grid shows.** Superseded by M14: the town is built on the road network of
  `map/data/network.txt` and the lattice, `roads.txt` and `tools/townplan.py` are gone. What
  follows is the history. What was done on the lattice: `roads.txt` can leave a road out
  (`none`), make it a `track` or a `path`, or `merge` a rectangle of blocks into one holding;
  about 840 stretches are left out, 260 are tracks and 210 paths (`tools/townplan.py` drafts
  them, seeded, checking that everything left can be reached). Traffic keeps to the roads that
  are there and out of dead ends (`world::neighbors`, `through_node`; tests
  `the_roads_that_are_left_still_join_up`, `traffic_keeps_to_the_roads_that_are_there`); fields
  run across missing lanes and are cut by hedges on no grid, woods spill over, the town's
  closed streets are back yards, greens and works yards; the map and the distant stand-ins
  follow. `map-aerial` (`viaduct-low`, `skelby-moor-and-the-mast`, `fair-field-and-the-south-
  edge-of-town` against `harness/out/before-town/`), `t-junction`. Still wrong, and not to be
  fixed on the lattice: no road bends; the terraces and the centre are still islands of 64 m in
  16 m of tarmac (`town-centre-looking-north`); every estate block is the same two rows of
  semis (no closes or crescents); Staithe Steps is a level cobbled path with no steps; the
  viaduct still runs due north; the coast is a ruled line; outside the plan the lattice is whole.
- [ ] **M5 Landmarks are plain.** `landmarks`: the church has no buttresses or tracery and its
  windows are dark panes; the scrapyard's crane is a few yellow boxes and its heaps are brown
  blobs (`scrapyard-inside`); the bus station has no buses; the football stand has no seats or
  crowd; the market stalls have no traders (nobody stands at a landmark: pedestrians only walk
  the pavements); the fair has horses, wagons and traps but no people; the pub's lettering is
  mirrored on its second bay (an old fault of `pub_house`). Partly done: the sign font has lower
  case, digits and the apostrophe ("HARTWELL'S", "St Hilda's Church"), every pub has its own
  name on a fascia, and the places have people (M12). The rest stands.
- [x] **M6 The beck is a ditch.** It winds and widens into pools (`world::beck_course`), runs
  through the block edges where no road crosses, has eight road bridges, six narrow stone
  footbridges on paths, stepping stones here and there, and trees that follow its banks; east
  of Coast Road it runs walled through the Coble Landing (cobles hauled out on a cobbled hard,
  net sheds, the kipper house) and out of an arch in the sea wall across the sands, with the
  working cobles drawn up beside it (`town/water.rs`). `beck`. Still wrong: flat blue water with
  no flow; the bridge arches are still dark rectangles; a footbridge is a causeway with a
  painted arch, not a span; the stepping stones are decoration (he wades); nothing floats; the
  channel is the same V in town as in the fields except at the Landing.
- [ ] **M7 Nothing uses the viaduct or the pier.** The viaduct's deck cannot be reached or
  walked. The pier part is done (scenario `front`): the deck is the floor in its footprint
  (`footing`'s `PIER`) for the player, vehicles, bodies and townspeople, closed all round, a ramp
  up from the promenade; a test checks it against the planks drawn. Still: the sands cannot be
  walked under it from the beach. The footing has the level now (whoever is known to be well
  under the deck stays on the sands and is drawn there: `tp x z h 0.5` sets him down under it,
  test `people_on_the_pier_are_on_its_deck`); what keeps him out is the railings, solid from
  the sands up (a `Collider` has a top and no underside: they would be a `world::Keep` that
  goes by the height of his feet, as a bridge's parapets are, `graph::bridges::parapet_keep`).
- [ ] **M8 Stand-ins are guesses where the cell is random.** Partly done: park and hedgerow
  trees, the beck's trees and which market stalls are up are now chosen by hash and agree
  (`park_trees`, `hedge_trees`, `beck_trees`, `town::market_stall`), and the stand-ins know
  about missing roads, inner hedges, the station and the Landing. The rest stands. Original
  note: Park and hedgerow trees are at
  different places in the stand-in and the cell, a town-centre block's second parade is always
  drawn short, and stacked scrap, market stalls, graves and allotment sheds have no stand-in, so
  those change as a cell loads at 320 m (`far` `town-from-a-kilometre-nearer` against
  `town-on-arriving`). Fixed when: the random choices that show from a distance are made by
  hash, as the towers' and the works' now are (`town::tower_floors`, `works_kind`).
- [ ] **M9 The edge of the plan is all moor.** `border` (`north-edge-*`, `south-edge-*`): the
  procedural rules make high rough ground round most of the plan, held down near it
  (`world::CALM`) but still moor and pines, so the designed farmland ends in a ring of
  heather except to the west. Not a seam, but not chosen either. Fixed when: the procedural
  ruggedness is turned down near the plan as its height is, or the plan grows.
- [x] **M10 No street names or signposts.** Every road in town has a name (the authored ones in
  `network.txt`, the generated ones from `map/data/streets.txt`, a list of about 900, then word
  lists; test `every_street_has_a_name_that_can_be_written`). On the road graph
  (`town/signs.rs`): a name plate at the back of the pavement round each corner of a town
  junction of three or more, facing across the street it names, and where a lane leaves a
  bigger road (`plates_at`); a fingerpost where a main or A-road meets others, roundabouts
  included, with arms at any angle (`fingerpost_at`); "SKELBY welcomes careful drivers" where
  each A-road or main road comes into town (`town_signs`); flags with the route at bus stops.
  `names`, `signs`. Still wrong: plates are on posts, never on a wall; at a junction with a
  very short arm the plate can stand in the corner of the next one; the works gates and farms
  lost their boards with the lattice; signs are not lit at night.
- [ ] **M12 People at places are thin.** `people-places`. `core/src/sim/crowd.rs` puts people where
  they would be by the part of the day: traders and browsers at the market, queues at the bus
  station and the stops, drinkers and smokers at the pubs, a queue and a crowd at Beck Lane of
  an afternoon and a kick-about of an evening, dealers at the fair, allotment holders, anglers
  on the pier, walkers on the front, kids on some estate corners, games on the school field.
  They stand, browse, queue, sit, walk a line or run about; they step out of a vehicle's way,
  run from gunfire and come back (four unit tests). Still wrong: a kick-about has no ball;
  leaning has no pose (they stand by the wall), and sitting is the car-seat fold at bench
  height (`render.rs` `stay_pose`, to be reconciled with the skinned characters); nobody has
  anything in their hands (no rod, pint, lead or dog); queues do not shuffle forward and
  nobody boards the bus; the football crowd stands on the grass in front of the stand, not on
  the terracing; the same people are there all day until the part of the day changes; nobody
  speaks. Fixed when: props in hands, a ball, a leaning pose, a queue that moves when the bus
  comes, and barks in the town's voice (`docs/STORY.md`).
- [ ] **M13 The bus is a green van.** `bus`. The 12 Circular (`core/src/sim/bus.rs`) is the panel van
  in a green livery, sent round a loop of junctions made from a named sequence of roads (High
  Street, Staithe Bank, Coast Road, Beckfoot Road, Beck Lane), pulling up beside the shelter of
  each of its seven stops (a shelter, a cage on the road, a flag with the route and a queue,
  placed on the route by name) and standing seven seconds. `spawn bus`, `watch bus` and the
  snapshot's `bus_stop` follow it. Fixed when: it is a bus (a model with a destination blind),
  people get on and off, and the player can ride it (the story's first scene is a bus ride in).
- [x] **M14 The town on a road graph is the town.** Done (this pass): jobs and their boards are
  placed from named places, plots and points beside the roads (`roads/spots.rs`,
  `jobs::boards`, `build_job`); the bus runs a route of graph edges and stops at shelters it
  puts up; name plates, fingerposts and town signs stand at the graph's junctions; every tile
  has its queue at the bus stop, kids on the estates and walkers on the greens; traffic,
  pedestrians, the police and the respawn come from the graph; the bypass goes over Langrigg
  Road and the railway on bridges with embankments, abutments and a level for vehicles
  (`bypass-bridge`); council estates have rows of four, garage courts and back gardens cut to
  fit; landmark sites face their roads at any angle (the works have far stand-ins; the low landmarks pop in at 320 m among the houses' stand-ins); the lattice,
  `roads.txt`, the street numbering, `townplan.py` and `?roads=` are gone; every scenario was
  moved to places, streets and lanes. Still wrong, roughly by how much it shows:
  - [x] **Ground textures change on the 4 m lattice.** Done: a 4 m square whose corners lie on
    different ground is cut along the true line between them (`graph::mixed_ground`).
  - [x] **Junction corners are chamfered.** Done: kerbs curve round each corner with a radius by
    class (`Class::kerb_radius`, the edges cut back by it; `Edge::ma/mb` is the mouth where the
    give-way line goes); roundabouts have a line round the island, broken lines across the
    mouths and a chevron board facing each road in (`new-streets` `staithe-roundabout`). Still:
    AI traffic keeps one speed per class and does not signal or queue well.
  - [x] **The outskirts are finite.** Lanes are now generated to about 6 km out (`layout::lanes`),
    beyond which (and beyond the A-roads' ends at 4 km) there are still no roads: the network is
    built once at start-up, so truly endless lanes would want it streamed.
  - [x] **The estates are thinner than the real thing.** Done: 25 to 27 houses to the hectare on
    every council estate (19 to 22 before; test `estate_density` fails under 24): pairs across
    junction corners, loops 60 m apart, rows of four and six, plots laid short first and gardens
    let out after, tight loop bends eased locally. The closes (Garth Park, Ings Park, Nab Rise)
    are still 7 to 9 to the hectare, which is what most of `estate` `estate-from-the-air` shows.
  - [x] **The pier** is placed by its `place pier` in `network.txt` (`world::pier_z`); it is
    built by the Front's tile (`gen_beach`) only where the promenade runs. The
    viaduct is done: Skelby Viaduct is a `viaduct` line in `network.txt` carrying Viaduct Road
    on arches over Skel Beck (the line north of the station is closed; scenario `viaduct`).
  - [x] **Paving in shade reads blue.** Done on WebGPU (`sky.rs`): the day's white balance is
    warmed along the daylight line (`wb`, `wb_g`), the darker parts keep less colour by day
    (`shade_sat`) and the flat fill is grey by day (`fill_grey`); sunlit colour is unchanged.
  - [x] **The bridge's embankments** take grass, not the crop of the field they rise from
    (`graph::ground_cover`). Still: a vehicle that leaves a deck sideways drops to the ground.
  - [x] **The distant town is black at night; low landmarks pop in at 320 m.** Done: lit
    windows, street lamps with their pools, the Front's illuminations and the power station's
    warning lights as specks on the far map after dark; boxes for the low landmarks where their
    tile is not loaded; stars and a moon (WebGPU, `stars.rs`). Still: no glow in the sky over
    the works (only their lamps), the specks are the same every night.
  - [x] **Town centre and terraces.** Shops in the centre have two or three floors of flats over
    them and walled yards behind (the bare paving inside the blocks is mostly yards now); one
    terraced street end in three is a corner shop; the market place is closed in by shops down
    one side as well as the back (the other side is where the traders' vans stand, which the
    `stall` job uses).
  - Superseded notes from before the switch: `new-aerial`, `new-streets`,
  `new-drive` (they run with `?roads=new`), `harness/out/roads/town.png`. Done: the graph, the
  authored network and the district generators with their tests and map picture; tiles built
  on it (graded ground, road surfaces and junctions, houses at any angle with oriented
  colliders, landmark sites, fields and hedges on no grid, far stand-ins, the page's map);
  traffic following lanes and turn paths and giving way, people on pavements. To do before it
  can be the default, roughly in order:
  - **Jobs and boards** (`jobs.rs`) still find their places and targets by block: boards stand
    at the lattice's coordinates and targets land in gardens. They need `Layout::places` and
    points on edges (`Net::lane`, `Net::route` for distances).
  - **The bypass bridge.** The graph has the grade separation at Langrigg Road (`bridge` in
    `network.txt`, four slip roads, two roundabouts) but `ground_y` has one height per point,
    so the two roads cross on the level without meeting. Needs a deck that vehicles on the
    bypass are held to (a level flag on `Car`, set on the approaches).
  - **Bus, signs, fingerposts, people of ordinary blocks** (`bus::route`, `signs::cell_signs`,
    `signs::street`, `fingerpost_arms`, `town_sign_at`, `crowd::spots` for non-landmark blocks)
    are off on the graph; `world::street_at` and the landmark crowds are on it.
  - **Landmark sites are square to the map**, not to their street, and the landmark builders'
    odd small parts (signs, some props) assume one of four rotations; sites pop in at 320 m
    (no far stand-in). The viaduct stands where the lattice had it and the line is draped on
    the ground either side; railway crossings are on the level.
  - **Ground textures change on the 4 m lattice**, so district and field edges are stepped
    from the air (`new-aerial` `terraces-from-straight-above`).
  - **Junction corners are chamfered**, not radiused; no markings on roundabouts beyond the
    give-way lines; AI traffic keeps one speed per class and does not signal or queue well.
  - **The outskirts are finite**: lanes are generated to about 1.5 km beyond the plan
    (`layout::lanes`) and the A-roads stop there. Beyond is open country with no roads.
  - The lattice-only scenarios (`landmarks`, `job-*`, `bus`, `people-places` ...) need their
    coordinates moved once the above is done, then `roads::on` can default to true and the
    lattice code (`world::road_ns/ew`, `town::frame_town`, `markings`, `sim` spawn code,
    `roads.txt`, `streets.txt` numbering) can go.
- [ ] **M11 The map files are edited as text.** A painter for `network.txt` (roads, districts,
  places over the heights) would make design faster than editing points and redrawing the
  picture.
- [x] **M15 Far landmarks without a longer draw distance.** The Quarry raised the camera's far
  plane from 2.4 to 3.2 km for every view to show the hill from the pier. Done: back to 2.4 km
  (`webgpu/src/sky.rs`). In Bevy 0.20 the far plane only bounds the culling frustum, and neither
  the CPU nor the GPU culling tests it (`intersect_far: false`; five planes in
  `mesh_preprocess`) under a projection with no far plane, so it never cut anything off nor
  cost anything. What is drawn far off is the core's: the skyline, `town::skyline_cells` (every
  `hill`'s tiles and the tiles of any kind in `far::SKYLINE_KINDS`: the cooling towers, Raven
  Howe's mast or The Heights would each be one line), drawn from anywhere as a layer of nodes of
  its own (`render::far` nodes 7 and 8), culled as a whole when out of view. Measured with
  `harness/gpu/gpuprobe.mjs` at the report's eight spots (1280x720, Studio, A/B/C/A): mean frame
  6.57 ms for the Quarry as it was (3.2 km; the two runs 6.54 and 6.60), 6.75 with only the
  plane at 2.4 km, 6.68 with the plane and the skyline layer: all within the run-to-run spread
  (up to 0.7 ms a spot); draws and triangles the same. The `quarry` shots from Carr Lane Rec,
  the bypass, Moor Road and Howe Top are the same before and after. Test
  `the_skyline_is_drawn_beyond_the_square_as_a_layer_of_its_own`.
- [x] **M16 Placement that does not hang on road numbering.** Five new roads numbered the
  edges afresh and lamps' sides, bins, postboxes, kerb cars, the houses' kinds and the traffic's
  draws moved all over the town. Done: every chance choice draws on a key from where the thing
  is (`Net::ekey`, `nkey`, `plot_key`, `place_key`), plots are laid out in key order, the
  network's spatial squares sit on a fixed lattice, and traffic, people and the police pick
  among the roads about in key order. Test `placement_is_stable_under_a_far_road` (a lane 2.6
  km off put first in `network.txt`, in a process of its own: every street and landmark golden
  tile the same near and far, the same kerb cars). Goldens re-blessed once, "stable placement
  keys". MAP.md "Plots" says to key anything new the same way.
- [x] **M17 Nothing stands in a carriageway.** The renumbering showed a lamp 0.1 m into Seam
  Row and a Mini pushing on through a jam into kerb cars. Done, in general:
  `nothing_stands_in_a_carriageway` (every bin, postbox, noticeboard, bench and car-park car off
  every carriageway, every kerb car out of every road but its own and on its own side of it,
  over every tile beside a road with pavements, lamps or kerb cars: 824 tiles) and
  `every_sign_and_post_keeps_off_the_carriageway` now over the same tiles. They found a bench in
  Burnhope Grove (a street across a park: trees and benches now keep 1 m off every road) and two
  telephone poles of Leazes Gate in Moor Road (a pole that would stand in another road is left
  out). Pushing on never ignores a kerb car in its way (`sim/cars.rs`; Back Staithe Street's dead
  end still caught two cars a little over a metre off their line):
  `pushing_on_never_drives_into_a_kerb_car`, 8 seeds x 3 spots (by the Post Office, Garnet
  Street, Back Staithe Street) x 2 minutes.
- [x] **M18 Roads that join are drawn at one height.** After vehicles were stood on the roads as
  drawn (488e77c) the guard listed 13 lips in a carriageway of 0.17 to 0.43 m that a car hopped
  up, and 26 places where two roads were laid one over the other as much as 1.75 m apart (the
  bypass's slip roads, the track along South Road, lanes forking on a slope), across which a
  car was carried on a made-up line within 0.3 m of the graded ground (`WHEELS_OFF`). Done, by
  rule, not place by place (`map/src/roads/ground/meet.rs`, MAP.md "Where roads meet"): the
  lesser road takes the more important road's height wherever its way lies over that road's,
  on the strips and inside the junction they meet at, and eases back to its own line at no more
  than 6% over its own gradient; a junction's middle is that of its through road; a road with a
  lesser one leaving alongside runs straight to where that one's end reaches; a corner's kerb
  climbs by its length; a street is level with its turning head to where its strips stop. All
  13 lips and all 26 places are gone, `WHEELS_OFF` and `ground::graded` with them: a vehicle
  stands on what is drawn and nothing else. Besides: a 24 m generated stub of Dale End Gate
  that doubled Stirk Road into Keld Lane is dropped (`build::split_doubles`); the 1.3 m of Bank
  Top between Whelk Street and Tide Row is drawn (it was stood on and not drawn); a wheel on an
  unpaved corner's verge or on the reservation carried through a slip junction is at the
  carriageway's level (it was 7 cm under, or 6 cm over); the bypass's reservation beam is not a
  solid box over a bridge's span (it stopped a car dead on Langrigg Road underneath). Tests:
  `town::graph::wheels::wheels_stand_on_the_roads_as_they_are_drawn` (the step allowed in half a
  metre down from 0.15 to 0.10 m, no lip, no allowance for roads far apart),
  `roads_that_lie_over_each_other_are_at_one_height`, `sim::lip_tests` (a car driven over each
  of the 37 places both ways on every road there). Picture: `harness/roads-picture.sh` with
  `JUNCTIONS=` those places.
- [ ] **M19 What the wheels guard still lists.** (1) Viaduct Road's small bridge over Hagg Beck,
  (-1650, -1051): at its west end the ground stands 0.54 m over the carriageway (the ground is
  let down no further than `SINK_MAX`), and a car steps 0.52 m on to it. Fixed when
  `wheels_stand_on_the_roads_as_they_are_drawn` lists no place under the ground. (2) Two roads
  that leave a junction side by side (the bypass's slip roads at (-1110, 440), (-1160, 402),
  (-693, 595), (-639, 606)) are each drawn straight from the junction's middle sloping along
  their own line, and part by up to 8 cm across the wider one where both cover the same
  ground. Fixed when the lesser one's surface inside the junction is the other's plane, or the
  junction is one surface. (3) At the mouths of the roundabouts on Langrigg Road and the
  bypass ((-888, 443), (-901, 638), (-198, 677)) and at Pump Road (-4095, -1842) a sliver by
  the kerb between the ring and the square end of a road's strip has nothing laid, and the
  ground there is 10 to 15 cm lower (`EDGE_MAX`). Fixed when the test's "off the edge" list is
  empty. (4) The junctions where a slip road leaves the bypass are drawn from a node on the
  bypass's centre line, so the slip road's own line crosses the reservation: nothing drives
  it, but the junction's outline folds back on itself at the nose (`junction-*.png`).
