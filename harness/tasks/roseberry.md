# Roseberry Topping (the Topping on the west fields)

A replica of Roseberry Topping for Skelby's countryside. **Read `docs/ROSEBERRY.md` first.** It
has the research, the profile tables (section 6.4), the feature positions in game coordinates,
and the must-have, nice-to-have and skip lists.

**The decision.**
- Summit at **(−1950, 250), 146 m**, at **0.55 scale** for both height and distance, turned
  **+70°**.
- The collapsed face looks game north to north-north-east, at Moor Road.
- A saddle at about 100 m (−1856, 508) joins it to a raised north end of Blea Rigg.
- Keld Lane plays the A173, and Cold Keld plays Newton-under-Roseberry.

**Before you start.** Features are frozen while the AGILE.md refactor epics run, so get the
author's go-ahead. Also ask the author to settle the in-game name: keep "Roseberry Topping" or
use a Skelby name (`docs/ROSEBERRY.md` section 8). These tasks say "the Topping".

**Checks for every task** (`core/MAP.md`):

    cargo test -p chore_core --release roads:: plan
    CAG_SLOT=<yours> harness/roads-picture.sh      # harness/out/roads/town.png, overview.png, close-*.png
    cd harness && node hw.mjs build && node hw.mjs run topping

The scenario `topping` (R1) holds every shot named below. Keep the before and after shots side by
side for each task.

- [x] **R1 Scenario `topping.hw` and its shots.** (Built as `quarry.hw`, the shots named
  `quarry-*`: the author named the hill The Quarry.) There is no hill yet, so the shots show the
  empty fields; that is the "before". Add these at `time 13` unless a time is given (`photo`
  heights are above the ground at each point; `harness/docs/game.md`):
  - `topping-from-market-place`: `photo -600 2 -560 -1950 0 250`
  - `topping-from-the-green`: `photo -40 2 -40 -1950 0 250`
  - `topping-from-the-pier`: `photo 230 3 -520 -1950 0 250`
  - `topping-from-the-bypass`: `photo -1430 2 80 -1950 0 250`
  - `topping-face-from-moor-road`: `photo -1800 2 -585 -1950 -10 228`
  - `topping-face-close`: `photo -1905 2 -110 -1950 -8 228`
  - `topping-summit-to-town`: `photo -1950 2 250 -600 0 -600`
  - `topping-summit-to-works`: `photo -1950 2 250 -40 30 -1090`
  - `topping-summit-trig`: `tp -1950 262`, then `orbit 200 8 2 1.2`
  - `topping-steps-from-col`: `photo -1856 2 508 -1903 0 379`
  - `topping-car-park`: from the car park, looking up the lane at the hill
  - `topping-shooting-box`: `placecam` on the folly once it exists
  - `topping-dawn-from-howe-top`: `time 6.25`, `photo -1560 5 -1240 -1950 0 250`
  - `topping-dusk-from-market-place`: `time 21.3`, the same view as `topping-from-market-place`

  Fixed when the scenario runs to the end on the WebGPU client and gives every shot listed.

- [x] **R2 Make room for the hill.** Done: High Rigg Farm to (-1720,-180), Rigg Foot Farm to (-2440,170) west of Keld Lane (Cold Keld's outline reaches z 280, so not (-2450,300)); generated lanes kept 370 m off the summit (`Hill::keeps`); the hill's blocks in landuse.txt and areas.txt (The Quarry, Keld Wood); the fields on the hill take their kind from `Hill::cover`.
  - Move High Rigg Farm (−1960, 40). It would stand in Newton Wood.
  - Move Rigg Foot Farm (−1800, 440). It would stand on the col. Put it on the south-west
    shoulder as the Airey Holme farm, about (−2450, 300), clear of Cold Keld's outline, facing
    Keld Lane.
  - Set `landuse.txt` for the blocks of the hill:
    - `^` above the intake line (about 70 m), so the field generator draws no walls up there;
    - `w` for Newton Wood (R7);
    - `,` pasture for the fields below.
  - Name the blocks in `areas.txt` (for example "Roseberry Common" on the upper hill).
  - Keep the generated lanes (`layout::lanes`) and the farm tracks off the hill. First check
    whether an `area` outline stops the lane mesh. If it does not, add an exclusion for the hill.

  Fixed when:
  - `roads-picture.sh`'s `overview.png` and the `close-*.png` round (−1950, 250) show no lane,
    track or farm inside 350 m of the summit;
  - `cargo test roads:: plan` passes;
  - the two farms' jobs (hay, horses) still work (`job-hay`).

- [x] **R3 The shape of the hill.** Done: `hill "The Quarry" -1950,250 quarry` (`roads/hill.rs`, `core/map/quarry.txt`), the south and south-west shoulders cut short so they come down before Cold Keld; Blea Rigg's north end 118-124 m; tests `the_quarry_stands_where_the_research_puts_it` (146 +- 3, col 100 +- 5, plain 22-42).
  - Add an authored hill on top of `world::terrain_base` (`roads/ground.rs`). Use the `rise` line
    if that work has landed on main. Otherwise add a new `network.txt` line, something like
    `hill "<name>" -1950,250 bearing=70 scale=0.55`, documented in `core/MAP.md`, that reads the
    ray table from `docs/ROSEBERRY.md` section 6.4.
  - Interpolate smoothly between the rays in angle and distance, and take `max(land, hill)` faded
    out at the foot.
  - Leave out `terrain_plan`'s moor roll inside the core, and add a gentler roll of its own.
  - Raise the north end of Blea Rigg in `height.txt` (about rows 28 to 30, columns 9 to 13) so
    that the ground climbs from the col to 120 to 130 m, and the col is a col. Keep moor blocks
    within 25 m of each other.

  Fixed when:
  - the ground at the summit is 146 ± 3 m, at the col 100 ± 5 m, and on the plain beyond 400 m to
    the north and west 25 to 40 m (probe with `tp`, and read the ground height from the
    snapshot);
  - in `topping-from-market-place` and `topping-from-the-green` a crooked cone stands on the
    skyline above the roofs, with the long slope on the left and the steep side on the right;
  - `topping-dawn-from-howe-top` shows it rising out of the low fog;
  - `cargo test -p chore_core --release` passes, including the plan's height tests and
    `town_streets_are_gentle_and_the_front_is_flat`.

- [x] **R4 The collapsed face.** Done (`town/quarry.rs`; rebuilt as limestone in R20): shots `quarry-face-from-the-scree`, `quarry-face-close`.
  - The crag runs from game bearing 330° to 40°, 15 to 35 m from the summit, falling from about
    140 to 125 m. Below it is a scree apron at about 35° down to about 80 m, 140 m out.
  - Limit the heightfield to about 50° (5 m per 4 m cell) and stand rock meshes along the line for
    the near-vertical band. The rock meshes must be solid (`world::Obb`), in sandstone colours,
    jointed into blocks, with no overhangs.
  - Strew blocks over the scree.

  Fixed when:
  - `topping-face-from-moor-road` and `topping-face-close` show a pale, jagged sandstone crag
    over a fan of scree, not a smooth green slope;
  - from `topping-from-the-bypass` the scar shows as a notch in the outline;
  - the player cannot walk up through the crag, but can come down the scree slowly;
  - no stretched or torn ground triangles show in `topping-face-close`.

- [x] **R5 The sandstone cap and the summit.** Done: `place trig "The Quarry"`, outcrops and beds, the pit a `rise`.
  - The narrow summit ridge running game 160° from the summit (to (−1903, 379)) with sandstone
    slabs and outcrops.
  - The summit quarry pit at (−1930, 259).
  - The trig pillar: add `place trig "<name>" -1950,250`. It needs a path within 260 m (R8).
  - Bare, trampled ground about the pillar.

  Fixed when:
  - `topping-summit-trig` shows the white pillar on bare sandstone among rock slabs, with the
    edge of the drop just beyond;
  - `map_overview` lists the place;
  - `every_named_place_can_be_reached` passes.

- [x] **R6 The vegetation zones.** Done (`Hill::cover`; T_BRACKEN, T_SCAR, T_CRAG).

  | Height | Cover |
  | --- | --- |
  | Below 40 m | Pasture and crops |
  | 40 to 90 m, north and west | Newton Wood (R7) |
  | 50 to 120 m elsewhere | Bracken, high and green in August, with sheep grazing |
  | 120 to 146 m | Heather and grass patches, bare sandstone and peat |

  Beyond the col, Blea Rigg is heather moor, in flower (purple).

  Fixed when the far shots (`topping-from-market-place`, `topping-from-the-pier`) show the bands
  (fields, dark wood, bracken green, brown-purple top), and the near shots show the right ground
  under foot.

- [x] **R7 Newton Wood.** Done as Keld Wood (the name keeps to Cold Keld, which plays Newton).
  - Broadleaved wood (oak, birch) on the lower north and west slopes. It runs about from game
    bearing 330° to 50°, 150 to 330 m from the summit, between about 40 and 90 m up. The middle is
    about (−1928, 3).
  - Its upper edge is ragged against the bracken, and a wall runs along its lower edge.
  - A track runs along the outside of the wood, and a gate at (−1902, 58) leads in.

  Fixed when `topping-car-park` and `topping-from-the-bypass` show the hill rising out of a dark
  wood on its steep side, the trees cover the toe of the scree, and the `far` scenario shows the
  wood as a blob.

- [x] **R8 Paths and steps.** Done: Quarry Lane, Keld Wood Path, Quarry Steps, Folly Path, Rigg Path (`graph::hill_path_surface`). Add `road path` lines for:
  - **the west path:** from the car park up the lane (R11), through the wood gate and the wood, out
    onto the open flank, up beside the crag (on its south side) to the ridge;
  - **the east steps:** from the col (−1856, 508) up the summit ridge's east end to the summit, as
    the stepped path (`graph::path_surface` steps it where it climbs);
  - **the south path:** from the summit down past the shooting box (R9) to the fields;
  - **the circuit:** the paths round the north slope back to the wood's edge, as far as there is
    time for.

  Draw them as 1990s scars: wide, pale, braided and gullied where steep, with no neat new stone
  pitching. Check `Class::min_radius` on the zig-zags, check that the gradient tests do not take
  in `path`, and check that the network stays in one piece.

  Fixed when:
  - `topping-steps-from-col` shows rough stone steps climbing to the ridge;
  - you can walk from the car park to the trig and down the east steps without falling through
    or snagging;
  - the paths show as pale lines in `topping-from-the-bypass`;
  - `cargo test roads::` passes.

- [x] **R9 The shooting box.** Done: kind `folly`, `places::folly`, `place_far`.
  - A new place kind (`folly`) at (−2131, 218), on a small levelled terrace (like `pitch`) about
    90 m up.
  - The building: about 4.5 m square, single storey, coursed dressed sandstone on a plinth, a
    moulded cornice, and a square stone ogee dome with a ball finial. A doorway on its downhill
    (west) side and a window in each of the other walls.
  - In 1990s state: no door or shutters, weathered.
  - Give it a builder in `town/places.rs` and a line in `graph::place_far`.

  Fixed when `topping-shooting-box` shows the domed folly on its terrace below the summit, the
  far shots show it as a small light box on the slope, and it does not pop in at 320 m.

- [x] **R10 Walls, fields and gates.** Done: intake and wood walls from the fields, kissing gates, the col's moor wall and gate, the south fence.
  - A dry-stone intake wall round the hill at about 60 to 70 m, with the generated fields below
    it.
  - Kissing gates or stiles where the paths cross the walls.
  - A gate in the wall where the east steps meet the moor wall at the col.
  - A fence line on the south descent.

  Fixed when the near shots show walls stopping below the open hill and gaps or gates wherever a
  path crosses a wall, and the patrol (`patrol-fields-above`) finds no wall or hedge floating on
  the steep ground.

- [x] **R11 The car park and the village approach.** Done: Quarry Car Park with the "National Trust Me Bro" board (our own emblem) and the saying under it; the fingerpost arm "The Quarry".
  - A small gravel car park off Keld Lane at about (−2080, −290). Make it an `area` like `pitch`,
    levelled, with a low stone wall, a bin and an estate or National Trust board (the author
    decides which), and parked cars.
  - A walled lane from it, east to the wood gate (−1902, 58).
  - A fingerpost on Moor Road at Keld Lane with an arm for the Topping.

  Fixed when `topping-car-park` shows the car park with the hill above it, the fingerpost shows
  the arm (`signs` scenario), and the `car`/`trap` can be parked there (`Net::place_spot`).

- [ ] **R12 Making it read from town.** Open, partly done: from the street-level spots named (the Market Place, The
  Green, the pier) the hill is hidden: at 1.6 to 2.3 km its 120 m stands only 3 to 4.5 degrees
  up, lower than the roofs within 100 m (the bus station's canopy, the semis round The Green, the
  terraces behind the Front). It does read as the cone with the crag's pale notch from Carr Lane
  Rec (`quarry-from-carr-lane-rec`, the town view to use), the bypass, Moor Road and Howe Top, and
  the skyline stand-in (R13) draws it from anywhere. Bank Top Gardens is shut in by the terraces. The view from town is the reason for the whole hill.
  - Check the `topping-from-*` shots at noon, dawn and dusk.
  - If the Langrigg terraces or The Heights cut the outline off from the Market Place, choose a
    better spot for the town view: the top of Staithe Bank, or Carr Lane Rec.

  Fixed when the hill is clearly seen as the crooked cone from at least the Market Place, The
  Green and the pier.

- [x] **R13 The skyline stand-in.** Done: `town::hill_cells` drawn by the far map from anywhere, the crag's blocks as stand-ins, the far plane 3.2 km.
  - Add a `graph::place_far` line for the hill: a low-poly silhouette with the crag, the cap and
    the trig, made from the same ray table.
  - Draw it beyond the far map's ring as well: `FAR_R` is about 1.9 km, and the camera's far plane
    (2.4 km, `webgpu/src/sky.rs`) cuts it off from the pier. Either draw it from every tile, as one
    landmark node that is always loaded, or raise the far plane for it alone.
  - It must lie wholly under the real ground once the tiles load (as the house boxes do), so it
    neither pops nor shows through.

  Fixed when:
  - `topping-from-the-green` and `topping-from-the-pier` show the silhouette with the notch of
    the face;
  - driving west on Moor Road from the town centre, it never pops in;
  - `topping-dusk-from-market-place` shows it dark against the afterglow.

- [x] **R14 Traces of the mine and the jet workings.** Done: drift mouth, magazine, spoil heap, tramway trackbed, jet pits (`network.txt` rises, `quarry::mine_traces`).
  - Use Blea Rigg Mine (−1640, 840) as the Topping's ironstone mine.
  - Add a blocked drift mouth, a spoil heap and a ruined powder magazine on the moor side.
  - Add hummocky jet pits near the col at about (−1697, 462).
  - Add the trackbed of the old tramway: a faint embankment running down from the mine towards
    the Skelby and Moors Line.

  Fixed when there is a shot of each (add them to `topping`) and the patrol finds nothing
  floating.

- [-] **R15 (Needs the author's say) The monument on the neighbouring moor.** The author said no (no Cook's monument echo): skipped.
  - An obelisk, about 15 m, on Blea Rigg's top near the trig (−1500, 780): the Cook's Monument
    echo.
  - It is a real man's memorial. The author decides whether it is Cook's, a generic "navigator's
    monument", or left out.
  - It needs a `place_far` line.

  Fixed when the summit shot looking south-east (add `topping-summit-to-blea-rigg`) shows it on
  the skyline.

- [x] **R16 The cap cloud.** Done: `weather.rs`, harness `cap on|rain|off`; the saying on the car park board. "When Roseberry Topping wears a cap, let Cleveland then beware of a
  clap."
  - Now and then, a cloud cap sits on the summit: a soft cloud puff or a local band of fog round
    the top 20 m (WebGPU `sky.rs`, or a billboard in the scene).
  - Rain (`gfx rain`, `gfx wet`) follows within the game hour.
  - Give the harness a command to force the cap.

  Fixed when a `topping-cap-cloud` shot from the Market Place shows the summit hidden in a cap of
  cloud while the slopes below are clear, and a later shot shows rain in town.

- [x] **R17 The summit view.** Done: shots at noon and 22:00; the haze left as it is (see the report).
  - From the trig, the whole town should be in view: the works, the power station's towers, the
    sea and the pier, Raven Howe's mast, Blea Rigg.
  - After dark: the lit windows, the lamps and the red lights on the towers.
  - Tune the haze so the town is not washed out at 1.6 km at noon.

  Fixed when `topping-summit-to-town` and `topping-summit-to-works` (noon, and again at `time 22`)
  show the town laid out below with the sea beyond.

- [ ] **R18 (Needs the author's say) A reason to climb.** This follows `docs/STORY.md`'s rules,
  and its lines go to the voice scripts.
  - A job: a lift for walkers to the Topping car park from the bus station.
  - Or a "walk up for the view": go to the trig, look at the town, and get a line about it.
  - Or a beat in the story: someone meets you at the folly.
  - Dialogue flavour: the cap rhyme, "Odin's hill", Cook climbing it as a lad.

  Fixed when the job or scene can be done start to finish in its own scenario, and the story
  pipeline checks pass (`node harness/story.mjs`).

  **Proposal (not built; the author decides):** an optional walk with Abraham after his first
  lessons, "Up the Quarry". He asks for a lift to Quarry Car Park (the trap or a motor, a
  `Net::place_spot` there already), and the two walk up Keld Wood Path to the trig. At the top he
  points out what is below and gives the Romanes for it (water and the sea, the houses, the
  roads, the country beyond, the horses on Blea Rigg: words checked against the Lav wordbook
  and kratylos.org first), and Ladjo says one plain line about the town that has him down as dirt
  looking small from up here. If the cap is on (`weather::Cap`), Abraham reads the weather, not
  fate: "It's wearing its cap. We'll be wet before we're down." No legend, no Odin: weather lore
  and the view. Reward: the words learnt, nothing else. A scene file in `story/`, a scenario that
  walks it, the lines to the voice scripts.

- [x] **R19 On the map and in the names.** Done: the places on `M` and in `map_overview`, the area names, MAP.md and map.md.
  - The hill's name on the `M` map and in `map_overview`.
  - The area name shows when you stand on it (`world::street_at`).
  - The car park on the page's map.
  - Update `core/MAP.md` (the new line or kind, the `topping` scenario) and the M2 note in
    `map.md`.

  Fixed when `M` shows the name over the hill, and `map_overview` prints it with where
  `place <name>` stands you.

- [x] **R20 Rugged limestone, not brickwork.** The author: "Make the rock less like brickwork.
  It's limestone rugged rock." The crag was a row of boxes with straight edges in a texture of
  bevelled blocks; boxes stood down the scree and slabs on the summit. Done (`town/rock.rs`,
  `tex/limestone.rs`, `T_LIMESTONE`):
  - the face is one sheet of rock standing out from the ground lattice's steep slope, its shape
    built of beds between partings at uneven heights (each set out or back, a soft one well back
    under an overhang), joints across each pair of beds at uneven spacing (each block leaning its
    own way), fissures every 6 to 12 m notching the skyline, the lip broken back, noise over all;
    over the lip it runs back as the rock's top with grikes and dives under the cap; scree
    (`T_SCAR`, laid on as the ground is) is banked against its foot;
  - fallen blocks, the cap's pavement (clints and grikes) and boulders, and the pit's walls are
    broken limestone blocks (`rock::boulder`), placed on jittered grids keyed by position;
  - the texture: thin wandering beds, joints, rain-wash streaks down from the partings, yellow
    and grey-green lichen and white crusts, damp staining in the cracks, pits; a normal map with
    the beds bulging and a roughness map; laid on in world metres along the way each facet looks;
  - colliders: a box every 0.9 m of the face from where the rock stands furthest out at a
    walker's height, back under the cap (`the_crag_is_solid_where_it_stands`); the far stand-in
    is the same face, coarse.

  Shots: `crag.hw` (the author's spot on Keld Wood Path, the face from below and its west end,
  the foot side on, the summit's brink and ridge, the town's skyline, dusk), and `quarry.hw`.
