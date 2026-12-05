# Skelby Town Hall: a Gothic town hall at the head of Bank Top

The author: "Research Middlesbrough town hall, its gothic style, its visual asthetic, decide a
place it would work well in Skelby once a blender model has been built."

The research and the siting decision are `docs/townhall/report.html` (sources linked; what is
estimated or was not found is marked). The brief for the model is
`docs/townhall/MODEL_BRIEF.md`. This file is the work that follows, in order. None of it is
started: the report changed no map, code or golden.

Scenery only: no story, no job, no interior, no change to how anything drives. The building is
Skelby's own, inspired by the real one's style: no real name, arms, motto or inscription on it.

**The site** (report, "Recommendation"): the north side of the High Street where it becomes
Staithe Bank, at the Bank Top signals, beside Bank Top Gardens. Tried on the build machine with
an empty site and not committed: `place townhall "Skelby Town Hall" -344,-600` with a 60 m site
lands at (-344, -597), ground 9.3 m, facing about 6 degrees west of south, stand point
(-348, -563). A 64 m site does not fit there (the layout stood it back 80 m, across Staithe
Steps). The tower goes on the south-east corner at about (-322, -571), on the line of Bank Top.

Before any of it: the author's answers to the open questions at the foot, the first three at
least.

## Done (2026-12-03)

Built to the author's answers at the foot, which override the tasks below where they differ:

- One whole baked model, exterior only (answer 9): `assets/town_hall.py` builds the building
  from modules baked once and set down many times on one 2048 atlas, and exports it whole as
  `prop_townhall` (parts `body`, `mid`, `fine`: its levels of detail). So there is no
  `map/src/town/townhall.rs`, no kit placed with `model0_part` and no tiling stone: the place
  kind (`map/src/town/places/townhall.rs`) sets the model down, adds the dials, the box
  office's sign and bills (`T_TOWNHALL`, `map/src/tex/townhall.rs`), the lights, the solid
  boxes and the far stand-in (TH4's table, moved to the masses as built). The smaller parts are
  drawn by distance through `Parts::veg` (textured, 85 m and 200 m), not `Parts::near`.
- The model's z = 0 is the lowest ground under it (the east side), not `Gen::level`: the land
  buries the foot of the west end instead of a plinth standing 2 m out of the ground at the tower.
- TH5 with the gardens drawn up to the main road (answer 4). Goldens moved: `page_map.told`
  (`areas`, `lm`) and the tile `staithe bank terraces` (ground, plots, far).
- TH6: the scenario's cameras are the author's list (Bank Top's far end, the High Street,
  Staithe Bank, The Ship Launch, the porch, the box office and its bills, the dials at night,
  Howe Top) and the sight lines listed below; a walk at three walls and a car at the porch.
- TH7: measured on the build machine only (see the commit); the MacBook Air is still to do.

The second pass (2026-12-03, the author: "work on improving this"), which supersedes two lines
above (there is now a tiling stone, and the land no longer buries the west end):

- The walling is the model's part `ashlar`, box-mapped onto `T_TOWNHALL_ASHLAR` (a generated
  6 m repeat of sooted ashlar, about 170 texels to the metre); the carved work stays on the atlas.
- The four figures are modelled (robed, with heads, arms and their attributes) in wider niches
  with a dark recess; shots `figures`, `figure-close`.
- The tower's stages drop 3 m so that a slender octagonal spire runs 32 to 43.6 m, with lucarnes
  at its foot and slimmer corner pinnacles; the finial stays at 44.5 m. Shot
  `spire-from-the-street`.
- The hall stands 1.2 m up on a base course; the stairs, railings, boards and box office stand
  on the paving's fall (`the_hall_stands_on_its_ground` in the place kind holds it to the land).
- The house at the Church Street corner is gone: a green from the pavements to the hall's site.
- Still open: the figures are pale and simple at 5 m (good at 10 to 20); the shadow passes
  still take the model's `fine` part (keeping `fine` and `mid` out needs a change in the
  client or core, not made here).

## To do, in order

- [x] TH1 The model. `assets/town_hall.py`, to `docs/townhall/MODEL_BRIEF.md`: a kit of parts
  (hall bay, pavilion bay, office bay, buttress, porch, gable, flèche, tower foot, tower top,
  clock hands, carriage arch and gates, figures and niches, cresting, railings, lamps), with
  the plain masses as an unexported reference. Start with `quick=1` previews of the untextured
  masses and parts from 300 m at eye height and get the outline agreed before any baking.
  Done when the six things the brief says must read at a distance do, in previews from the
  south and the south-west, and the part list matches the brief's.
- [x] TH2 The bake. `CAG_SLOT=townhall harness/remote.sh blender run assets/town_hall.py` (the
  build machine; never port 9876), then `tools/maps` for `game/assets-webgpu/`. One 2048
  atlas with its normal and roughness maps; 25,000 triangles in the file at most. The soot is
  painted, not left to ambient occlusion. Done when `game/assets/prop_townhall.{hwm,json,png}`
  and the two maps exist, the model is one line in `map/src/meshgen.rs` (`PropModel`,
  `PROP_FILES`), `cargo test --workspace --release` passes (the test that every delivered file
  is the source of something included), and a turnaround at 20 m shows dark stone with pale
  rain-washed streaks and no clean buff walling.
- [x] TH3 The place kind. `map/src/town/places/townhall.rs` (`KIND`: `build`, `far`,
  `skyline: true`), one line at the end of `places::KINDS`, `mod townhall;` in its
  alphabetical place, and one line at the end of `roads::sites::SITES`:
  `Site { name: "townhall", half: 30.0, ..Site::FREE_SITE }`. The builder is
  `map/src/town/townhall.rs`, as `gatehouse.rs` is the prison's: the plain ashlar, the plinth
  (0.3 m at the west end, about 2 m under the tower: `Gen::level`), the string courses and the
  roof slopes in the town's tiling stone and slate, darkened; the kit's parts set along the
  walls with `Gen::model0_part`; the forecourt's flags, the rear yard, the court; solid boxes
  for the front range, the tower, the two wings, the rear range, the porch and its stair
  flanks. No footing provider: nothing of it is stood on but the site's paving. A sooted
  stone texture, if `T_STONE` darkened by vertex colour will not do, is one new line in
  `tex.rs` (and `tools/maps` re-run). The small parts (railings, lamps, boards, cresting,
  figures) go to the tile's near-only parts. Add the kind's row to the table in `map/MAP.md`.
  Done when `cargo test -p chore_map --release` passes (`places/tests.rs` holds the two tables
  in step; no building on a road or its pavement; no site paved over a road) with the kind
  listed and nothing yet placed.
- [x] TH4 The far stand-in. In the kind's `far`, in the site's frame (x along the front and
  positive to the west when the front faces south, z into the site, the front at z = -30),
  each box half a metre inside the real walls. The tower in `FarCell::hard` (it shows from
  kilometres off), the rest in `soft` (drawn only where the tile is not):

  | What | x0, z0, x1, z1 | Height |
  | --- | --- | --- |
  | hall | -12.5, -23.5, 16.5, -8.5 | 13.0 |
  | hall roof (a box to two thirds of the ridge) | -12, -19, 16, -13 | 19.5 |
  | west pavilion | 17.5, -24.1, 24.5, -7.9 | 14.0, and 18.6, -22, 23.4, -10 to 21.0 |
  | east pavilion | -20, -24.1, -13.5, -7.9 | 14.0, and -18.9, -22, -14.6, -10 to 21.0 |
  | tower shaft | -28.5, -27, -21, -19.5 | 34.5 |
  | spire | a four-sided prism at (-24.75, -23.25), 3.2 m to the corners | 34.5 to 43.5 |
  | west wing | 13.5, -8, 24.5, 19.5 | 9.5 |
  | east wing | -20, -8, -9.5, 19.5 | 9.5 |
  | rear range | -9.5, 10.5, 13.5, 19.5 | 9.5 |

  The four dials as pale squares on the shaft by day and as specks in `FarCell::lit` after
  dark (as the power station's red lights are). These numbers follow the brief's masses: check
  them against the builder's constants once TH3 is in, and keep the two in step. Done when the
  scenario `far`'s shot `town-from-howe-top` shows the tower over the east end of the High
  Street, the walk-up shots (`town-from-above-the-viaduct` to `town-on-arriving`) show no pop
  and no stand-in through the real walls at 320 m, and the tower is drawn from the pier and
  from the mast (`skyline`).
- [x] TH5 The siting. One line at the end of `map/data/network.txt`:
  `place townhall "Skelby Town Hall" -344,-600`. Then `CAG_SLOT=townhall
  harness/roads-picture.sh` and look at `town.png` and a close crop: the site between Church
  Street, the High Street, Staithe Steps and Bank Top Gardens, clear of every pavement, The
  Ship Launch's site untouched. What gives way by itself: about nine generated plots on the
  High Street's north side between Church Street and the signals, and about ten on Church
  Street's east side south of the Steps. If the author says so (question 4), draw Bank Top
  Gardens (the `area park` line) down to the High Street's pavement east of the site, to take
  out the three houses left between the tower and the gardens; that moves the gardens' trees.
  Re-bless the told goldens the map moves (`TOLD_BLESS=1`; read the diff; "the map moved").
  Done when `cargo test --workspace --release` passes, `map_overview` prints the hall at
  about (-344, -597) and The Ship Launch where it was (-259, -612), the story pipeline's tests
  pass (`node harness/story.mjs`), and scene 08 still plays (`story-08-the-ordeal`: the pub's
  door mark is 60 m from the hall).
- [x] TH6 The shots. A scenario `town-hall` (`harness/scenarios/town-hall.hw`), `hud off`,
  `time 11`: `place town hall` then `orbit` for the front and the porch close up; fixed
  cameras (`tp`, `photo`) for the sight lines the site was chosen for: up Bank Top from
  (-328, -300) at head height; down the High Street from the Beck Lane signals (-860, -558);
  up Staithe Bank from (-130, -560) and from the Coast Road roundabout (80, -560); from the
  end of the pier (230, -520); from Bank Top Gardens (-280, -640); from the air over the
  court; and at `time 22` the lit dials from Bank Top. Add `place town hall` to `landmarks`.
  Done when every shot shows what its name says, the tower stands on Bank Top's centre line
  within a carriageway's width, nothing floats or is buried along the plinth on the downhill
  side, nobody walks or drives through it (a walk at each wall and a drive at the forecourt in
  the scenario), and the author has looked at the shots.
- [x] TH7 The frame rate. On the build machine and on the MacBook Air, before TH5 and after:
  `node gpu/gpuprobe.mjs --spots centre-street,high-street-night`, and a new spot
  `town-hall` (the Bank Top signals, looking at the front) in `harness/gpu/gpuprobe.mjs`;
  `node gpu/drive.mjs` along the High Street and down Staithe Bank for hitches as the tile
  comes in. Done when GPU busy time and the main thread's time at the two old spots are within
  the run-to-run spread of before, the new spot is no heavier than `centre-street`, no frame
  over 50 ms is added to the drive, and textures in the centre are up by no more than the one
  atlas set.

## Open questions for the author

1. **The site.** A (the head of Bank Top, recommended), B (the corner of The Heights at the
   Beck Lane signals: free, the highest ground, but beside the flats) or C (facing the market
   where The Wagon and Horses stands: rejected in the report)? Or somewhere else?
2. **The size.** A 44.5 m tower and a 54 m front (about 0.85 of the real one), or the real
   51.8 m? St Hilda's is 30 m to its cross and the cooling towers 34 m.
3. **Soot.** As dark as the real one was in the 1990s (recommended), or cleaned?
4. **The gardens.** May Bank Top Gardens be drawn down to the High Street beside the hall, so
   that the three houses between the tower and the gardens go? And the one house left at the
   Church Street corner: keep it?
5. **The figures.** The Sea, Iron, the Land and Learning are proposed in place of the real
   hall's four. Others?
6. **The clock.** Should it tell the game's time (the hands are parts of their own, and the
   day's clock exists), strike the hours, and be lit after dark? Each is a small feature of
   its own, not part of this pass.
7. **The name.** "Skelby Town Hall" on the map and the HUD. Any name on the building itself
   (the sign font on a board), or none?
8. **Signs and the bus.** An arm on the fingerposts ("Town Hall")? The 12's stops stay as
   they are (High Street and Bank Top, 150 m either side) unless a stop is wanted at the door.
9. **Life.** No job board, no crowd and no pigeons are planned. Anybody on the steps?
10. **Scene 08.** The Ship Launch is next door and will have the hall behind it. Agreed?
11. **How it is built.** Walls and roofs in code with a baked kit of carved parts, as the
    prison gatehouse is (recommended: the walls keep the town's texture density), or one
    whole baked model?

## Estimated or not found (from the report)

- Only the real tower's height (170 ft) is published. Plan sizes are measured from
  OpenStreetMap, heights from photographs.
- No 1990s photograph was found; the dark stone is taken back from photographs of 2005 to
  2019. No stone-cleaning date and no quarry were found.
- The list entry was read from a mirror, paraphrased, not from Historic England's page.
- The sight lines are worked from the map's heights and road lines; nothing was shot in the
  game.

## The author's answers (2026-12-03)

1. Site: the head of Bank Top (site A).
2. Tower: scaled (44.5 m, about 0.85), as fits the site.
3. Stone: soot-dark.
4. Bank Top Gardens: yes, extend them to remove the three houses between the tower and the gardens.
5. The four figures: the Sea, Iron, the Land and Learning.
6. The clock: broken, stopped at 1:37 on every dial, and lit at night. It does not tell the game's
   time and does not strike.
7. On the building: a box office on one of its sides, with posters for coming comedians and shows:
   "Chubby Frown", "The Verge", "Arctic Chunkies" (the author's invented acts; no real names,
   likenesses or logos).
8. The hall standing behind The Ship Launch in scene 08: acceptable.
9. One whole baked model (not code plus a kit).

## The author's answers (2026-12-05)

Kept as they are: the finial stays at 44.5 m, the stone's tone stays as it is, and the figure of
Learning keeps her book and lamp.
