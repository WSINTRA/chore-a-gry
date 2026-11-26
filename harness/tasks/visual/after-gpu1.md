# Visual: found after the first patrol

Found in play by the author and by the scenarios after the first patrol; shot paths as in
[patrol-gpu1.md](patrol-gpu1.md).

- [x] **V27 Parked cars' tyres sink into the pavement and the kerb.** From the author, 01-out's
  stop-and-search by Whinney Garth Shops: a parked hatchback's rear tyre disappears into the kerb
  and the flags, the body level at road height. Measured (`kerb_wheels_stand_on_what_is_under_them`,
  every wheel of every kerb car in Staithe Bank, Kiln Garth, Whinney Garth Estate and the town
  centre rayed against the tiles' triangles): every kerb car sat 4-5 cm into what is drawn
  (median -4.8 cm), and 83 wheels stood in a kerb's face, sunk up to 19 cm.
  Cause: a kerb car was posed on the ground height plus a fixed perch (+5 cm, roll PAVE_Y / 1.45),
  but the tiles draw the carriageway a skin (4 cm) and the pavement a kerb (14 cm) above the road's
  profile; and its line across the road ignored where its tyres fall: vans on the streets had
  their kerb-side tyres in the kerb's face, 4x4s and wrecks turned from vans on the terraces their
  road-side ones, and a pub's paved site laid over the end of a street sank others.
  Done: `parking::rest_pose` fits each untouched kerb car's height, pitch and roll by least squares
  to the drawn surface (`town::drawn_road_y`) under its four treads (wheels read from the model),
  and both clients pose it by that (`Car::rest`, `render::car_frame`); a wreck sits on its rims,
  each flat tyre a little different. `fit_line` keeps every tread 2 cm clear of the kerb line and
  the outer one clear of the back of the pavement (a van on a street goes two up on the kerb, or
  the spot stays empty), a spot on a bend where a tread would still cross a kerb is left empty,
  and none where a place's paved site runs over the road. Now every wheel is within -2.0..+0.6 cm
  (median -0.7) and none is on a kerb's face. Shots (WebGPU, same steps before and after):
  `out/webgpu/vfix-wheels-before/`, `out/webgpu/vfix-wheels/` (the author's hatchback low at the kerb, Milbank Street's terrace, a
  wreck).
- [x] **V28 Parked cars vanish as he drives the gry's trap past them.** From the author, the cob
  job ("Someone's chored the gry") on Whinney Lane: a parked hatchback and a saloon gone between
  two shots, in plain view. Cause: a kerb car kept 6 m plus half its length clear of any job's
  vehicle, and that took away cars already standing, so the trap he drove cleared every kerb it
  came near. Done: a job's vehicle clears its room once, when it is put down; while he drives it,
  none; and an untouched kerb car is otherwise taken away (too far, on a scene's mark, beside a
  job's vehicle) only when the camera is off it (`Sim::in_sight`). Snapshot `parked_seen`,
  `cars_gone_in_sight` (expected 0 in `job-gry`, which now drives on past the kerbs, and `parked`).


- [x] **V29 Kerb cars hit at Back Staithe Street's dead end on some seeds.** After integration A
  (town P24 sends traffic out of dead ends; parked V27/V28), `kerb_cars_come_and_go…` still fails on
  seeds 14 and 15 of 16: a car turning round in the dead end of Back Staithe Street hits kerb cars.
  The town branch alone failed 6 of 16; the parked branch alone none. Fixed when: all 16 seeds pass
  and no kerb car is hit by traffic turning in a dead end.
  (2026-11-25, townsfolk: with the slower pram and trolley walkers the test's own seed hit it too,
  a Mini pushing on (`Ai::ignore`) in the dead end into a Hatch at -93, -673. A car pushing past
  what holds it up now still stops for a kerb car square ahead of it (`sim/cars.rs`); the test
  passes again. The 16-seed sweep has not been re-run.)
  **Done** (2026-11-26): the sweep is now a test, `kerb_cars_are_not_hit_on_any_of_sixteen_seeds`
  (`sim/parking/tests.rs`, ignored for its 70 s: `cargo test -p chore_core --release kerb_cars_are
  -- --ignored`; `KERB_SEEDS=a-b` sweeps others, `KERB_DEBUG=1` prints who was near each car
  that woke). With the townsfolk change above (a car pushing past what holds it up still stops
  for a kerb car square ahead), seeds 0-15 hit none, nor do 16-63: the cause was `Ai::ignore`
  letting a car turning in the dead end push on into the parked cars; nothing more to change.
- [x] **V30 The police car's light bar throws a white wedge of light up the house wall at night.**
  The GPU probe's estate-night shot (Keld Road at 22:00, a police car beside his hatchback:
  `node gpu/gpuprobe.mjs`, spot `estate-night`), `harness/out/gpu/base720/shots/estate-night.png`:
  a hard-edged white wedge or shaft rises from the light bar up the wall of the house behind. It
  is there both before and after the GPU quick wins (GP2-GP6, GP18), so it does not come from the
  colour grade. Fixed when: the light bar glows and flashes without a wedge or shaft on nearby
  walls.
  Done (2026-11-26). The wedge was not the light bar: with `gfx head_lm 0` it went and with
  `gfx blue_lm 0` it stayed. It was the police car's own headlamps, nosed up to the garden fence
  2-3 m from the house: a spot light is a round cone with no cut-off along its top, so aimed along
  the road (0.07 down, 0.55 rad to its edge) it lit the wall as high above the lamps as below,
  to the eaves. `webgpu/src/lights.rs` now aims a pair of headlamps 0.09 lower and narrower
  (0.16 / 0.40 rad), so the top of the cone is about 15 degrees over the level: on the wall a
  soft pool under the sills; along the road the beam still reaches (`chase-night`). The bar
  itself was rebuilt as a late-90s British one (`assets/cars.py` `x_cop`, `assets/CARS.md`):
  long, low and straight, a black base 15 mm clear of the roof on rubber feet that stand on the
  crowned roof with straps to the door frames, a blue lens over each half, a white box with
  POLICE ahead and behind, rounded end caps; police car and carrier both rebaked. Seen in the
  probe's steps (`estate-night`), in day and night close-ups of both with the lights flashing,
  and in a pursuit after dark.

- [x] **V31 Trees stand on the railway line across Langby Moor.** Seen by the author in play
  (2026-11-25), driving off the Coast Road west of HMP North Sands: a mature tree's trunk stands
  between the rails, with more trees overhanging the track. The tree scatter (`town/dress.rs` /
  the countryside's woods) doesn't keep clear of the rail corridor (`town/rail.rs`). Not urgent:
  if the line is meant to be disused it could stay overgrown, but then it should read as abandoned
  (rust, weeds between the sleepers, no trains), and no trunk should stand between the rails
  where trains run. Fixed when: no tree trunk within ~3 m of a running line's centre (a test over
  all tiles), and a shot down the line at Langby Moor shows a clear cutting, or the line is
  deliberately dressed as disused.
  **Done** (2026-11-26). Trains: none run anywhere in the game yet, but both lines are running
  lines as drawn (`network.txt`: the Skelby and Moors Line to Skelby Station, where V23 plans a
  train; the Beckfoot Branch is the coast line turning down to the works; the closed stretch north
  of the station is Viaduct Road), so the line across Langby Moor (the Beckfoot Branch west of
  HMP North Sands) is kept clear rather than dressed as abandoned. Cause: nothing that plants a
  tree (the woods' ten-metre scatter, hedgerow trees, parks, sites) or a field boundary looked
  for the railway: along both lines 1460 trees, 220 within 8 m of the track's middle and 86 with
  their trunk within 3 m (between the rails at -1224,-1212, -1172,2528 ...). Now `Gen::tree_kind`
  plants none within `RAIL_TREE_CLEAR` (8 m: the bed, the cess and a crown's overhang) of a line
  (`Layout::rail_dist`), field hedges and walls stop `RAIL_HEDGE_CLEAR` (4.5 m) short of it, and
  the far stand-in's wood blobs keep 12 m off. Test `no_tree_stands_on_the_railway` (every tile
  along both lines: 1237 trees, none nearer than 8 m). Shots `mapfix` (WebGPU):
  `v31-langby-moor-along`, `v31-langby-moor-above` (the wood stands back, the hedges stop at
  the line), `v31-howe-bank-along`.

- [x] **V32 The garage doors are flat untextured panels.** Seen by the author in play
  (2026-11-25) on the gry job's garage court on Beck Drive, Whinney Garth Estate: "Need some
  material on those garage doors": grey, green and blue boxes stood on the brick. Done: a
  generated atlas of sixteen doors (`T_GARAGE_DOOR`, `core/src/tex/garage.rs`): steel up-and-over
  doors pressed with horizontal ribs, vertical ribs or vertical grooves in faded council greens,
  greys, blues, a red and browns, chipped, rusting up from the bottom edge and down from the
  handle, dented and kicked, three numbered by hand and two tagged; a bare rusted one and two
  timber side-hung pairs. The relief is in the height field (normal map) and rust, wood, the lock
  and spray paint have roughness of their own. `Gen::garage_front` builds the front of both kinds
  of block (the estates' courts, `garages`; the row behind an estate parade, `garage_row0`):
  brick piers and a course over each opening, the door set 0.1 m back between brick reveals, a
  T-handle (or a padlock) as geometry; each door is picked by a hash of where it stands, never
  the same twice side by side. Scenario `garages` (the three Beck Drive courts, the first the
  gry job's, wide, close and after dark; Larch Walk; the row behind Whinney Garth Shops).
- [x] **V33 Grass meets paving in a saw-tooth edge, seen from above at an angle.** From the author
  (2026-11-25), 03's offer by Whinney Garth Shops (Garbo's "Hay and scrap" close-up): where the
  grass strip between Garth Road's pavement and the shops' paved site meets the paving, the edge
  reads as a jagged saw-tooth, not a straight kerb line. Investigated (talkcam): the ground is cut
  straight there. The cover sampled every 0.25 m changes on one straight line (the site's east
  side, 1.3 degrees off the 4 m lattice, `mixed_ground` cuts it), a shot straight down
  (`photo -88.5 9 39 -89.5 0 43` after `tp -86 45`) shows both edges of the strip straight, and so
  does a low shot along it (`photo -84 1.2 44 -92 0 44`). Only from above at an angle
  (`photo -86.56 2.6 39.96 -88.5 1.0 42.6`, or the cut's own close-up) does the edge turn to
  teeth: the grass texture's relief (its normal map has hard-edged raised patches, lit as little
  terraces with dark pits) and the tufts (`webgpu/src/grass.rs`, cards up to ~0.4 m wide placed
  anywhere in a grass triangle, so those near its edge hang over the paving) make the edge
  ragged. Likely `core/src/tex.rs` `grass()` (softer, smaller relief) or the normal map
  `tools/maps` makes from it, and `grass.rs` (keep a tuft's card inside the grass: narrow it to
  its distance from an edge the grass shares with no other grass triangle). Fixed when: the same
  angled shot shows the grass meeting the paving along a straight line, the tufts stopping at it.
  **Done** (2026-11-26). Relief: `tex::grass` (and the pasture's `field_tile`, which had the same)
  drew its height a hash a texel (0.4-0.8 at a normal strength of 2.5), hard-edged pits and
  plateaus; now soft, fine blades (smooth value noise two by four texels) over a gentle swell at
  1.2, biased level everywhere rather than faded at the edge (the ground's triangles carry no
  distance to an edge to fade by). Tufts: `grass.rs` finds where a tile's grass stops
  (`grass_edges`: each side of a grass triangle, in quarters, beyond which no other grass
  triangle lies, so the seam where the ground's grass runs under a verge's is not an edge) and
  narrows each tuft's card to its distance from that edge less 6 cm, leaving out any narrower
  than 5 cm; the random stream is drawn the same, so tufts away from an edge are where they were.
  A tile is rebuilt when its neighbours' grass changes. Shots `mapfix` (WebGPU):
  `v33-garbo-angle` (the task's angled shot: both edges of the strip straight, tufts stopping at
  the kerb and the paving), `v33-garbo-down`, `v33-garbo-low`, `v33-garth-road-verge`,
  `v33-green-lawn`; `story-03-graft`.
- [x] **V34 Kwik Valu's doors are two black slabs, its windows a house's.** The author: "Better
  doors on Kwik Valu." Done: `town/superstore.rs` (the supermarket builder, moved out of
  `town.rs`) builds the entrance as automatic sliding doors: two glass leaves in brushed
  aluminium with stop strips and "AUTOMATIC DOOR" stickers, fixed panes either side ("MIND THE
  DOORS"), the transom and its sensor with a red light, a coir mat outside and in, and a lit
  lobby behind (trolleys, the newspaper stand, the notice board, the store through the inner
  doorway). The leaves are `meshgen::Slider`s that `render/doors.rs` slides open when the
  player or anybody on foot is within 3.2 m. The windows are two new slots
  (`tex/superstore.rs`: the store behind the glass, strip lights, aisle signs, shelving runs end
  on, a chiller; "2 FOR £1", "BREAD 39p", "LAGER 4 PACK £3.49", a made-up "STAR DRAW" lottery
  card) in place of `F_SUPER`'s curtained house windows; lit after dark. Savemore is built by the
  same builder. After: `harness/out/webgpu/supermarket-doors/` (all).
- [x] **V35 Jagged paving over the road by the Drovers Arms, and the pub a blank brick box.** The
  author's screenshot from a trap at Carr Lane's junction (Carr Lane Estate): the pub's paved site
  met the tarmac in a ragged outline, lobes and loose grey triangles of paving lying in what read
  as the road, its markings cut off; and the pub a big gable with chimneys and nothing else.
  **Done.** The "road" was the pub's car park: `graph::site_paving` paved the whole site at 0.10 m
  over the ground and the builder laid the car park's tarmac at 0.115 m on a grid of its own over
  it, so on bending ground the two crossed and the paving came up through the tarmac in blobs
  and shards over the bay lines (the same under every site's car park, garden, green and
  playground). Now (`town/sitepave.rs`) what a site's builder lays with `top` is kept and the
  site is paved only round it; where a street comes onto a site (St Hilda's, the Wagon and Horses,
  Savemore, Whinney Garth Shops, the Drovers Arms, Langrigg School, The Miners Arms) the paving
  and every surface of the builder's are cut along the back of the pavement square by square (the
  true line, as the ground's cover is), not left in a staircase of whole 2 m squares, and the kerb
  round the square stops where the road comes on. The gable was the side of the house to the car
  park, which faced it with bare brick: the pubs (`town/pubs.rs`) now have the bar's windows and a
  door under a fascia with the name to the road, to the car park and to the beer garden, a window
  on each floor of the far gable with a faded painted sign and some soot, a sign hung from a
  bracket over the pavement and another on the post by the road, each painted from the name (a
  drover and his beast, a wagon, a miner's lamp and pick, a ship), lit windows and a lamp on the
  sign at night. The Drovers Arms' beer garden (`garden.rs`, `render/telly.rs`) has picnic benches
  with the empties and an ashtray, an outdoor screen under a lean-to with an original match on
  it (made-up sides of the town's villages, the score bug, GOAL), drinkers with pints watching it
  who cheer or groan at a goal (`gesture::PINT`, `CHEER`, `GROAN`), the crowd and commentary and
  a cheer on the page, afternoons and evenings. Tests `no_site_paving_lies_in_a_carriageway`,
  `garden::tests`; shots `sitepave` (WebGPU).
