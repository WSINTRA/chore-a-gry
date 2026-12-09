# Maintainability backlog

The maintainability report (`tools/maint/REPORT.md`, re-run with `sh tools/maint/run_all.sh`)
scored the code **4.4 / 10** on 2026-11-22 (main `9ed1b4d`). After the docks/stealth merge it
measured **4.2** (main `0c58e5e`): 781 outside writes to `Sim` fields and 6 contract mismatches.

This file breaks the report's tasks into chunks of work. **Each chunk is one commit.**
Features are frozen until the epics marked *checkpoint* are done.

## Working agreement

- **Refactor only.** No gameplay, look or story changes. A chunk passes when behaviour is
  unchanged: the same scenarios pass and the contact sheets look the same.
- **Every commit:** `cargo test -p chore_core --release` passes on the Studio
  (`harness/remote.sh test`).
- **Quick set:** for any chunk that touches `app.rs`, `js.rs`, `main.js` or `hw.mjs`, run
  `smoke radio stealth`. (The WebGL client was retired on 2026-11-25: the WebGL runs named in
  this file's chunks and notes are history, and nothing replaces them.)
- **Full set:** at the end of every epic run the regression set, on the Studio with its own
  `CAG_SLOT`.
  - `--client webgpu`: `smoke districts night people people-places joints boxing gang moves
    stealth escape docks radio fire trap enter-car job-scrap story-01-out story-02-the-green
    story-03-graft story-04-the-old-man story-05-crossing-over story-06-market-day
    story-06-the-horse-fair`
- **After each chunk:** re-run `sh tools/maint/run_all.sh` and add a row to the score log at the
  bottom. Tick the chunk here in the same commit.
- **Mechanical moves stay separate.** A file moved or split goes in its own commit, apart from
  any behaviour or interface change, so that the diff can be reviewed.
- **Compatibility shims.** A moved item can keep a `pub use` re-export at its old path, so that
  callers move later. Remove the shims in a chunk of their own.
- Commit trailer: `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

## Epic 0: Baseline

- [x] **0.1** The analysis scripts are in `tools/maint/`, with the baseline report (the report's
  REPO path now defaults to the repo root).

## Epic 1: Deterministic test stepping (report task 1; fixes the flaky tests)

The sim steps on wall-clock time and the harness times out on wall-clock time, so results depend
on frame rate.

- [x] **1.1 Fixed-step mode in the core.** (`App::fixed_step`, `FIXED_DT`, `App::snapshot_json`;
  test `fixed_step_runs_the_same_whatever_the_frame_rate`. `contracts.py` now reads
  `snapshot_json`, and `docs.py` no longer counts the analysis scripts' own TODO words.)
  - `App` gets a fixed-step switch. When it is on, `frame()` advances exactly 1/60 s of sim time
    per call, whatever `real_dt` is.
  - Add a unit test: two `App`s with the same seed, stepped for N frames with different `real_dt`
    values, give identical snapshots.
- [x] **1.2 Seeded randomness in test mode.** (Found already so: the sim draws everything from
  one `Sim::rng`, seeded with `app::SEED`, and the effects have their own fixed seed; nothing
  in the core reads the wall clock but `real_dt`. Added: the `seed <n>` command, which reseeds
  both, and the test `the_same_seed_gives_the_same_game`, which runs 600 frames twice in one
  process, where each `HashMap` gets different hash keys.)
  - Every RNG the sim uses (traffic, dispatch, peds, crowd, jobs, gang) comes from one seed that
    the harness sets, e.g. `seed <n>`.
  - Nothing reads wall time inside the sim.
  - Test: the snapshot hash after 600 frames is stable across runs.
- [x] **1.3 The page and harness use sim time.** (Done with a game clock rather than `t`:
  `t` is the simulation's time, which `speed 0` stops and `speed 0.2` slows, so a `wait` under
  `speed 0` would never end. The snapshot now carries `clock` (`App::clock`: seconds of frames
  run, not slowed by `speed`), the page gets it every frame (`hw.clock`) and the harness's timed
  steps all count it (`hwTest.after`), not just `wait` and `until`: `hold`, `fire`, `tap`,
  `mouse`, `burst` and the pause after a command too. Under `?auto=test` the game also only
  starts stepping once it is ready (`hw.active`), so that runs start alike. Known residue: the
  Fyrox client runs a burst of catch-up updates after its long first frame, so a WebGL run
  starts a few seconds of clock in; the clock counts them, so it does not matter to timing.)
  - `?auto=test` turns fixed step on in both clients.
  - The snapshot carries the sim time `t`. `wait` and `until` in `hw.mjs` count sim seconds;
    `fps` alone stays wall-clock.
  - Document this in `harness/README.md`.
- [ ] **1.4 Flake burn-down.**
  - Run `smoke` and `job-tarmac` 20 times on each client. Fix any scenario timing that relied on
    the old behaviour.
  - Done when both pass 20/20 on both clients and `score.py` shows `deterministic stepping: yes`.
  - *End of epic: run the full set.*
  - Found (20 runs per scenario per client, *before* = main `3c8b251`, *after 1.3* = `9b767fe`):

    | | before | after 1.3 | after 1.4 |
    |---|---|---|---|
    | webgl smoke | 20/20 | 14/20 | see the score log |
    | webgl job-tarmac | 20/20 | 14/20 | |
    | webgpu smoke | 16/20 | 20/20 | |
    | webgpu job-tarmac | 20/20 | 17/20 | |

    With the game on a fixed step the runs come out nearly the same each time, so what was left
    were two places where a scenario sat on a knife edge, not a frame-rate dependence:
    - `job-tarmac` released the throttle when `until job_dist < 21` saw it, but snapshots came
      every 0.25 s, so he braked anywhere in about 2.5 m and stopped 5.5 to 9.9 m short of a drive
      whose radius is 9 m. Now the game sends a snapshot every frame under `?auto=test` and
      `until` looks every frame, so he stops at the same point each run; and the scenario brakes
      from 18 m (it stops 6.8 m short, on both clients, every run).
    - `smoke` raised the heat on Garth Road among the houses, where the police, sent from
      junctions out of sight, often lost him (13 s unseen at heat 2) before reaching him: a
      chance of the game, which the old timing happened to win on WebGL and lose on WebGPU. The
      scenario now stands him on The Green (`tp -40 -44 0`) first, in the open (8/8 WebGL, 4/4
      WebGPU in a trial).
    - `score.py` detects the fixed step (`App::fixed_step` from the page and the harness's
      `after`) and shows `deterministic stepping: yes`.

## Epic 2: Checked string contracts (report task 2)

- [x] **2.1 Unknown commands fail loudly.** (`js::error` is `console.error`; an unknown vehicle
  for `spawn` fails too. README rows for `hp`, `cash`, `weapon`.)
  - An unknown command in `App::command` logs `console.error`, which fails the harness run.
  - Fix the current mismatches that `contracts.py` lists (for example `cash` and `weapon` are
    undocumented).
- [x] **2.2 One command list.** (`app::COMMANDS`; test
  `the_command_list_agrees_with_the_harness_and_its_readme` also checks each has an arm.)
  - Add a `pub const COMMANDS: &[&str]` in the core, next to the dispatcher.
  - A core test `include_str!`s `harness/hw.mjs` and `harness/README.md` and asserts that
    `PASS_THROUGH`, `COMMANDS` and the README rows are the same set.
- [x] **2.3 Snapshot keys are a schema.** (`app::SNAPSHOT_KEYS`; test
  `every_snapshot_field_is_listed_and_documented` also checks every listed key turns up in some
  snapshot. `contracts.py` reads the list, which names the guards' `g0_`..`g3_` keys that are
  made by `format!`: that cleared the last 4 mismatches.)
  - Collect the snapshot keys into one list.
  - A test asserts that every key is documented in the README.
  - In `hw.mjs`, `expect` and `until` fail when a field is `undefined` instead of passing
    vacuously.
  - Fix any scenario this exposes.
- [x] **2.4 Bridge check.** (`js::tests::the_page_bridge_agrees_with_main_js`; `score.py` now reports
  `schema-checked: yes` when the command list, the key list and this test exist. The change is
  test-only code, so the quick set was left to the end-of-epic run.)
  - A test asserts that every `window.hw` function declared in `js.rs` exists in `main.js`, and
    the reverse.
  - Done when `contracts.py` reports 0 mismatches.
  - *End of epic: run the full set.*

## Epic 3: Leaf utility modules (report task 3; breaks most of the big cycle)

- [x] **3.1 `core/src/math.rs`.** (Bit-identical and merged: `smooth` (render, docks, fx), `smooth01`
  (sim, roads::ground, and boxing's one-argument `smooth`), `mix` for vectors (boxing). Kept apart:
  `wrap_angle` (world: whole turns) and `wrap_angle_euclid` (render: `rem_euclid`); `hash`
  (world), `hash_n` (fx), `hash_xz` (town::dress); `mix` (vectors) and `mix3` (tex's colours).
  Also `v3`, which goes with `V3`. Shims: `world::{hash, wrap_angle, Rng}`, `meshgen::{v3, V3}`,
  `render::{rot_x, rot_y, rot_z, smooth}`, `sim::lerp_angle`, `tex::mix`.)
  - Move `rot_x/y/z`, `smooth`, `smooth01`, `lerp_angle`, `wrap_angle`, `mix`, `hash`, `Rng` and
    `V3` into it.
  - Merge the duplicates (`smooth` ×4, `hash` ×3, `mix` ×3, `wrap_angle` ×2, `smooth01` ×2) only
    where they are bit-identical. Where they differ, keep the variants under distinct names.
  - Old paths re-export the new items.
- [x] **3.2 `core/src/grid.rs` and `core/src/sun.rs`.**
  - `grid.rs` takes `CELL`, `road_x`, `road_z` and `cell_of`; `sun.rs` takes `DEFAULT_HOUR` and
    `sun_at`. (Shims: `world::{CELL, road_x, road_z, cell_of}`, `app::{DEFAULT_HOUR, sun_at}`.)
  - ~~Done when `python3 tools/maint/whatif.py` reports a largest cycle of 17 or fewer components
    for the current tree.~~ *Plan corrected:* while the shims stand the callers still name the old
    modules, so the cycle only shrinks in 3.3, and the criterion moves there. And 17 is out of
    reach now: it was measured at `9ed1b4d`, before `docks` and `stealth` joined the cycle. With
    exactly the items of 3.1 and 3.2 taken out of the graph, the current tree's largest cycle is
    19 (whatif.py's own list leaves `sun_at` out and gives 22). The target is 19.
- [x] **3.3 Move callers and drop the shims.** (Callers in the core and in the WebGPU client
  (`mirror.rs`, `sky.rs`) now name `math`, `grid` and `sun`; tex's colour `mix` is `mix3`
  everywhere. The largest cycle is 19 of 32; `gfx, meshgen, models, tex` are a cycle of 4 of
  their own.)
  - Every caller imports from the new modules, and the epic's re-exports are deleted.
  - Done when the largest component cycle in the report is 19 or fewer (see 3.2).
  - *End of epic: run the full set.*

## Epic 4: Keyed HUD and one key table (report task 4)

- [x] **4.1 The HUD becomes a JSON object with named fields.**
  - `main.js` reads the HUD by name. No `f[N]` index reads remain.
  - (`App::hud_json`; the map's blips are `[kind, x, z]` arrays. Test
    `the_page_reads_the_hud_by_names_it_has` checks every `h.<name>` main.js reads is written, on
    foot and in a car. `contracts.py` reports a keyed HUD.)
- [x] **4.2 One key table.**
  - `js::KEYS` (name to bit) is exported to the page. The `main.js` key map and `hwTest.bits`
    are built from it.
  - Name bits 512, 1024 and 2048. The Fyrox desktop mapping uses the same constants.
  - (`K_2`, `K_3`, `K_4`; the page gets the table once from `App::new` through `hw.keyTable`;
    main.js keeps only which keyboard key is which name (`KEYNAMES`), and the mouse buttons and
    the `?auto=` drivers use the names too. Test `the_key_table_covers_every_key`.)
  - *End of epic: run the full set.*

## Epic 5: Shrink the public surface (report task 5) — *checkpoint: stop and report here*

- [x] **5.1** Delete the unused core re-exports in `game/src/lib.rs:6`. (It keeps a private
  `use chore_core::{js, tex}`, the two it names; nothing outside the crate used the others.)
- [x] **5.2** Make the over-exposed items in `story::*` and `jobs` private (list in
  `tools/maint/out/surface.md`). (39 items made `pub(crate)`, not private: several are named
  from other files' tests or through `use super::*`, which the list's word search misses. Left
  `pub`: types that are the types of `pub` fields or results (`Target`, `Offer`, `Cast`, `Scene`'s
  parts ...), which would only move the warning, the two dead methods `errors_in` and
  `scene_id`, and all of `story::gen`, which only the story pipeline's (ignored) tests call.)
- [x] **5.3** Do the same for `sim`, `sim::moves`, `fight` and `boxing`. (41 items. Left `pub`:
  the types of `pub` fields and results (`Spec`, `Weapon`, `Rocket`, `Heli`, `Cam`, `Venue`,
  `BoutStage`, `MoveSpec`, `StyleSpec`) and the unused `fight::v3z` and `Sim::watchers`.)
- [x] **5.4** Do the same for `tex`, `town`, `roads` and the rest. (95 items. Left `pub`: the
  types of `pub` fields and results (`Runner`, `Stop`, `BusStop`, `Turf`, `Puppet`, `Vertex`,
  `Influence`, `CarInfo`, `Plan`, `Search`, `SearchStage`, `Deck`, `Aware`, `Guard`, `Dog`,
  `TexOut`), items nothing calls (`is_live`, `cuboid_rep`, `parse_hwm`, `takes_block`,
  `cells_outside`, `chaikin`, `bounds`, `park_trees`, `hedge_trees`, `MAX_I`, `LANE`,
  `terrain`) and `SNAPSHOT_KEYS`, which only tests read. `score.py` and `contracts.py` find the
  lists whether they are `pub` or `pub(crate)`.)
- [ ] **5.5** Add `#![warn(unreachable_pub)]`, or a `tools/maint` check that does the same job,
  and fix what it finds. *Split in two (5.5a, 5.5b):* `unreachable_pub` finds nothing here,
  because every core module is `pub mod`, so everything is reachable.
  - [x] **5.5a** `tools/maint/pubcheck.py` (in `run_all.sh` and the report): a core item should
    be `pub` only when a client (the two clients, the executors, `tools/maps`) names it or
    reaches it as the type of a `pub` field or result. 99 top-level items no client names
    became `pub(crate)`; the compiler then named the 172 that must stay `pub` (field and result
    types down to `Sim`, `Scene` and `Director`, which the clients reach through `App`).
  - [x] **5.5b** The over-exposed types kept `pub` only because a `pub` field or method shows
    them: lower that field or method too when no client names it. (29 of 42 types, with the 35
    fields and methods that showed them. Still `pub`, as a client reaches them: `Venue`,
    `Vertex`, `Influence`, `Plan`, `Search`, `Deck`, `Cam`, `Aware`, `Needed`, `Cue`,
    `PropDef`, `Opt`, `TexOut`.) Now 40% of top-level items are `pub` and 40 `pub` items are
    named nowhere outside their file: both targets met (`pubcheck.py`).
  - Done when the pub share of top-level items is 55% or less and there are 40 or fewer pub items
    never used outside their file.
  - *End of epic: run the full set, then stop and report the score log.*

## Epic 6: Take the docs out of the merge path (report task 6)

- [x] **6.1** Split the command and snapshot tables in `harness/README.md` into
  `harness/docs/<subsystem>.md`, or generate them from Epic 2's lists. The README keeps the prose
  and an index. (Split, not generated: `COMMANDS` and `SNAPSHOT_KEYS` are names only, and the
  meaning of each is prose that would have to move into `app.rs`, the busiest hub, to be
  generated. Nine files (`game animals jobs story fight gang stealth prejudice moves`), each with
  a `## Commands` table and a `## Snapshot fields` section, rows moved verbatim; the README keeps
  an index of the files. The two contract tests read every `harness/docs/*.md` at test time, so a
  new subsystem adds a file without touching the README's tables or the tests; `contracts.py` and
  `docs.py` read the folder too.)
- [x] **6.2** Split `harness/TASKS.md` into `harness/tasks/<area>.md`, with an index. Update
  `CLAUDE.md`'s pointer. (Twelve files, one per old section, lines moved verbatim (the joined
  files diff clean against the old list); the index is `harness/tasks/README.md`. Pointers fixed
  in `CLAUDE.md` (which now also names `harness/docs/`), the root and harness READMEs,
  `docs/STORY.md`, `docs/STORY_PIPELINE.md`, `tools/maps` and `history.py`.)

## Epic 7: Narrow the client API (report task 7)

- [x] **7.1** Replace `App::new(sky_dome: bool)` with `App::new(Caps { sky_dome, lod,
  time_of_day, sprites, lights })`. Fyrox declares what it does not draw instead of silently
  ignoring it. (`gfx::Caps`, with `Caps::FULL` for a client that draws everything; `Render`
  keeps the caps in place of its `time_of_day` flag. Each use of the old `!sky_dome` now asks
  for what it is about: the trees' levels of detail `lod`, the lamps after dark `time_of_day`,
  `Scene::lights` (cells, the warehouse, police roof lights, fires) `lights`, the effects as
  sprites `sprites`. The two clients pass the same values as before, so nothing changes.)
- [x] **7.2** Add `App::camera()`. No client reads `app.sim.*` any more. (`gfx::Camera`: position,
  target, field of view. `App::sim` is now `pub(crate)`, so the compiler keeps it so.)
- [x] **7.3** Scene contract tests: a reference mirror in the `gfx` tests runs 300 frames of
  `Render` over a real `Sim` and checks the `Changes` invariants (apply order, bones before
  skins, no dangling handles). (`gfx::tests::Mirror`, a client that applies `Changes` in the
  documented order and reads a node only when told to, checks each frame: removals children
  first and only of nodes it has, no slot reused before its removal was seen, bones made before
  their skin in the same frame, relinks only under nodes it has, and at the end of the frame
  that it holds exactly the scene's nodes with their parents and transforms, so that nothing
  changed untold. It follows 300 frames of the game twice, once on each client's `Caps` (walking,
  sprinting, a lineup and a fight, the police, driving; then across the town, a fire, the
  warehouse and its dogs). Six new tests, among them two unit tests of the order and one of the
  caps: eight in `gfx`; `tests.py` counts seven.)
  - Done when there are at least 6 gfx tests.
  - *End of epic: run the full set.*

## Epic 8: Characterisation tests before the big refactors (report task 8)

- [x] **8.1** Golden hashes per texture id in `tex`. (`tex::tests::every_generated_texture_is_as_it_was`:
  FNV-1a over all of each of the 26 generated textures (`T_TARMAC` .. `T_STONE`, the sky among
  them; the ids after are baked PNGs): size, colour, normal, emission and roughness maps, flags.
  The bytes are already quantised, and the hashes came out the same on this Mac and the Studio.
  `TEX_GOLDEN=1` prints a new table for a change that is meant.)
- [x] **8.2** Golden hashes per built tile for `town/graph` and `town/places`, over a fixed set of
  cells. (26 tiles, each the cell a named point is in: ten of streets, estates, terraces, the
  bypass bridge and the country in `town/graph/tests.rs`, sixteen of landmarks in
  `town/places/tests.rs`. Each hashes the cell's contents (colliders, boxes, props, parked cars,
  pickups, horses, coursing) and geometry, and its stand-in from afar, lengths to the millimetre
  and directions and texture coordinates to a thousandth, so a hash does not hang on a float's
  last bit; the same on this Mac and the Studio. `TILE_GOLDEN=1` prints new tables. The tests are
  files of their own beside the module, to keep them out of the merge path of the big files;
  `tools/maint` now counts any `<module>::tests` file as that module's tests, as it did roads'.)
- [x] **8.3** State-machine tests for `story::director`: stage advance, skip, fail and retry.
  (`story/director/tests.rs`, on the real scene `04-the-old-man`: skipped stage by stage, each
  skip counted and moving on in the scene's order, to the scene done; a job stage failed (the
  job dropped and the player walked off) waits, is set up again after two seconds on the same
  stage without being counted, and when done moves the scene on; `story stop` ends a scene and
  its job and keeps what was done, `story reset` forgets it all, an unknown scene does not
  start.)
- [x] **8.4a** `roads::layout` tests. (`roads/layout/tests.rs`: quoted names and points; a bad
  line of `network.txt` is an error naming its line, continuation lines and comments counted
  right; a small town written in the test (two roads at lights, a district of terraces, a
  church) builds its junction, faces and stands back the church, and lays terraces and shops
  inside the district, none overlapping, the same each time; on the real town every site's front
  is on a road and every plot is on a road that is there, in its own district. Found and left as
  they are, being behaviour: a site is cleared of the authored roads only, so Skelby Post
  Office's reaches Dorman Street and The Miners Arms stands across School Lane; and in the
  small town, adding a park and a pub made the authored roads and the district's streets drop
  out of the network altogether. Worth a look by whoever next works on the layout.)
- [x] **8.4b** `ragdoll` settling tests, against skeleton v2 (the back in four pieces,
  collarbones, feet). (`ragdoll/tests.rs`, on the eight-point body: made standing as the figure
  stood and facing its way; knocked over at a walk, a run and a car's speed it lies still for the
  2.5 s after which the sim freezes a dead body, well inside the 9 s cap, lying down, near where
  it fell, its links whole and its limbs not folded through it; the same knock falls the same to
  the last bit; a blow wakes a settled body and it settles again; a parked car holds it off and
  one driving into it shoves it along; thrown at a wall it lies at the wall's foot, not through
  it. In `render`'s tests, `skeleton_v2_lies_in_one_piece_on_a_settled_ragdoll`: the shipped
  player, bent and rolled by a run, is posed from the falling body every step: the back pieces,
  collarbones, feet and toes lie at rest, every joint holds, and settled, every bone lies within
  0.6 m of the ground and the ankles within 0.3 m of the body's feet. Checked by breaking the
  wall collision, the car push and the trunk's relaxing: each fails its test.)
  - Done when the share of untested code is under 20%. (18% before 8.4b, measured on main.)

## Epic 9: Feature registry in the app shell (report task 9) — *checkpoint*

- [x] **9.1** A small JSON writer, plus `trait Feature { commands, command, snapshot, hud }`.
  Move **radio** onto it as the pilot. (`core/src/feature.rs`: `Feature { name, commands,
  command, start, frame }` and `feature::all`, the one list of features, outside `app.rs`;
  `App` runs a feature's commands, starts the features in `App::new` and gives each its frame.
  `core/src/radio.rs` is the radio: the station's files at the start, his motor and the pub
  door every frame, moved out of `App::new` and `App::audio`. `core/src/json.rs` writes JSON
  strings and lists (the radio's files, the HUD's strings). Safety net first: the native `js`
  stubs now keep, under a test, every call the game makes to the page, and
  `app::tests::what_the_page_is_told_is_as_it_was` hashes all of them (the snapshot without
  `fps`, the HUD, the panels, the radio, sounds, saves, the story's page) over 640 frames that
  wake every feature; pinned before the move, unchanged after it.)
  - *Re-measured after the pilot, and the plan adjusted.* The trait kept only what the radio
    and the shell use; the snapshot and the panels (`hud`) join it with the first feature that
    has them (9.2), and `Cx` gains the story and the harness's camera when a feature needs them.
    The registration count for the radio went from 5 to 6: `lib.rs` now names `mod radio`, and
    `contracts.py` counts any mention, comments and tests included. Counting code only (no
    comments, no tests) the mean is 6.9 now, and moving all seven features would leave it near
    6, not 4: `sim.rs` and `render.rs` keep their fields and posing until epic 10 (on hold),
    `lib.rs` names every module, and `main.js`'s panels, `hw.mjs`'s `PASS_THROUGH` and the
    README's prose name the features. So the done-criterion becomes: no migrated feature is
    named in the code of `app.rs` or `js.rs`, `app.rs` under 500 lines, and both registration
    means reported (`contracts.py` now prints the code-only one too).
- [x] **9.2–9.8** Move one feature per commit: boxing/fight, gang, prejudice, jobs, stealth,
  moves, story.
  - [x] **9.2** The fists (`fight::Fists`): `box`, the `box_*` fields (its own `SNAPSHOT_KEYS`),
    its part of the fight panel. The trait gained `snapshot_keys`, `snapshot` and `hud`, which
    writes into `feature::Page`, the panels by name, so that several features can fill one (the
    fight panel is the fists', Mallone's, the constable's and the warehouse's); `json::Obj`
    writes them. The shell's `weapon` command and the HUD's weapon now ask `Sim::hand_gun` and
    `Sim::in_hand` (in `fight.rs`), so `app.rs` no longer names the fists. The golden of what
    the page is told now ignores the order of an object's fields (re-pinned before the move),
    since the features write in their own order; `contracts.py` finds a feature's commands and
    `SNAPSHOT_KEYS` in its file.
  - [x] **9.3** Mallone (`gang::Mallone`): `gang`, the `gang_*` fields, his part of the fight
    panel. Left in the shell: the map's blip for his motors, which shares one pass over the cars
    with the police and the parked cars (a blips hook for features would change the blips'
    order on the page; not worth it now).
  - [x] **9.4** Prejudice (`prejudice::Prej`): `prej`, its fields, the search and the Gazette's
    headline in the fight panel, and what the story tells it each frame (released, fought, the
    fair won, the estate's standing, a scene on) and the hours a search costs. For that the trait
    gained `after_story`, which runs where that code ran, after the story and before the scene
    is posed; `Cx` now carries the story and the hour (`&mut`).
  - [x] **9.5** Jobs (`jobs::Work`): `job`, `rep`, `own`, `progress` (their arms moved verbatim
    into `Sim::jobs_command`), the job fields, the job panel with the story's words in it. The
    shell's `stand` helper became `Sim::stand`, which `job board` and the shell's `place`,
    `street` and `goto` share. Left in the shell, as the shell's own: saving (the jobs' dirty
    flag starts a save of jobs, story and the rest) and `goto board`, which finds the nearest
    of every kind of thing beside the road.
  - [x] **9.6** The warehouse (`stealth::Warehouse`): `stealth` (with `stealth cam`, which sets
    the harness's camera through a new `Cx::camera`), its fields and the guards' marks in the
    fight panel. The fight panel is now written wholly by features.
  - [x] **9.7** The moveset (`sim::moves::Moveset`): `rush` (now `Sim::rush`) and the moves'
    fields. Left in the shell, as it dispatches by a command's first word: `goto wall` and
    `goto open` (the shell's `goto`, which asks `Sim::wall_stand` and `Sim::open_stand`); and the
    roll keys, the sprint's wider view and the HUD's breath, which are the shell's input, camera
    and HUD.
  - [x] **9.8** The story (`story::Scenes`): `story`, the `story_*` fields, what the director
    asks for each frame (the hour, takes, music, sounds: in `after_story`, after prejudice's, as
    before) and its page (`hw.story`, now at the end of the frame, as nothing between changes
    it). The shell still runs the director, gives it the input, takes its camera, puts its
    words in the HUD and toasts, and saves it: the story is the director the shell plays, not
    a feature beside it. `act` (the harness's puppets, `gesture.rs`) stays in the shell.
- [x] **9.9** The page gets one generic `hw.panel(name, json)` in place of per-feature bridge
  functions. (`js::panel` replaces `job`, `fight`, `story`, `radio` and `radioList`; the shell
  sends every panel the features wrote (`Page::send`), the radio and the story send theirs
  themselves; main.js has one `hw.panel` and a table, `PANELS`, of what draws each. The radio's
  two numbers now travel as JSON, written as f64 so that the page gets the very number it got
  before. Checked by dumping everything the game tells the page over the golden run before and
  after, writing the old calls the new way: all 641 frames the same; then the golden re-pinned.)
  - Done when the registration mean is 4 or less and `app.rs` is under 500 lines. (See 9.1 for
    the registration criterion, corrected.)
- [x] **9.10** *Added:* `app.rs` was still 1262 lines after 9.9, most of it the shell's own
  harness commands, its cameras and its tests, which no registry moves. Split it, in mechanical
  moves of their own:
  - [x] **9.10a** The tests to `core/src/app/tests.rs` (only their `include_str!` paths change).
  - [x] **9.10b** The shell's harness commands to `core/src/app/commands.rs`: `App::command`,
    `App::commands`, `COMMANDS`, the stand helpers and `lineup`, as they were. Pointers follow:
    `contracts.py`, `score.py`, the tests, the harness README and `docs/game.md`,
    `docs/STORY_PIPELINE.md`, and `CLAUDE.md`'s line on the shell (which now names
    `app/commands.rs` and `feature.rs`).
  - [x] **9.10c** The harness's cameras to `core/src/app/photo.rs`: `Photo`, and the block of
    `App::frame` that places them, now `App::harness_camera`, called where the block was.
  - Epic 9 against its done-criterion (as corrected in 9.1): `app.rs` is 452 lines (was 1298);
    `js.rs` names no feature in its code; `app.rs` still names, in code, Mallone once (the map's
    blip for his motors), the moves (the roll keys, the sprint's view, the HUD's breath), the
    story (the director the shell runs) and the jobs (the dirty flag that starts a save). The
    registration mean is 7.8 as `contracts.py` has always counted it (8.1 before epic 9) and 6.2
    counting code only (6.9 before).

## Epic 10: Split the god files and encapsulate entities (report task 10)

- [x] **10.1** Split `sim.rs` into `sim/{cars,people,police,hazards,camera}.rs`: pure moves.
  *Split in six*, one commit per new file so that each move can be reviewed on its own, after
  one that fixes the measure first:
  - [x] **10.1a** *Measure first.* `cohesion.py` counted a write to a `Sim` field as outside
    when it was in any file but `sim.rs`, so a pure split of `sim.rs` would have raised the
    "outside writes" by every write the moved code makes, with nothing changed. It now treats
    `sim.rs` and the five files split from it as `Sim`'s own (`SIM_OWN`); `sim/moves.rs` and
    `sim/graph.rs`, which were always files of their own, stay outside as before. It prints the
    old count beside the new one. Both 772 before the split.
  - How each move is made and checked: the items and the `impl Sim` methods go as they were,
    with their comments, into the new file under `use super::*;`, and `sim.rs` re-exports it
    (`mod cars; pub use cars::*;`), so every path (`crate::sim::Car`) still works. These are
    `sim`'s face, not shims to remove: the rest of the crate keeps naming `sim::`. A private item
    gains `pub(super)`, which is the reach it had (private in `sim` is seen by `sim` and its
    children); nothing else changes. A script checks each move: the old `sim.rs`'s lines are the
    new `sim.rs`'s and the new file's, ignoring blank lines and the `pub(super) `, apart from the
    new file's doc, its `use`, the `impl Sim {` around the methods and the `mod` lines.
  - [x] **10.1b** `sim/cars.rs`: the kinds (and the trap's gaits), the AI, the car and its
    seats and doors; spawning traffic and traps, damage, bailing out, steering, driving, physics,
    wrecks and crashes (`car_ai`, `car_physics`, `collide_cars`). Getting in and out stays with
    the player, as in `sim.rs`'s own sections (first tried in cars, it made a file of 1163 code
    lines).
  - [x] **10.1c** `sim/people.rs`: the townspeople and the player (`Human`, `Player`, `HKind`),
    getting in and out of a vehicle (`Board`, `try_enter`, `exit_car`, `update_board`), the
    player's update, walking, the peds, scaring the crowd, people against cars and each other.
    Their damage goes with the other hazards (10.1e), the police's with the police (10.1d).
  - [x] **10.1d** `sim/police.rs`: `Heat` (a crime raises it, it cools), dispatching police
    cars, the officers on foot and their shooting, the helicopter.
  - [x] **10.1e** `sim/hazards.rs`: what hurts. The weapons (`WEAPONS`) and the player's fire,
    ray casting, explosions, harm to the player and the townspeople (knocked down, killed,
    nicked, patched up: `sim.rs`'s "damage" section, less the cars'), rockets, pickups, and the
    loose props and broken hydrants. (The script's first cut of `WEAPONS` stopped at the first
    `{` inside the array; the compiler refused it and the script now ends a `const` at its `;`.
    The check now also asks that each file's lines keep their old order, and the three moves
    before were checked again with it.)
  - [x] **10.1f** `sim/camera.rs`: `Cam` and `update_camera`.
  - 10.1 done: `sim.rs` is 1129 lines (3917 before), 519 of them its tests; left in it are
    `Input`, `Fx`, `Sim` and its making, the ids and lookups, standing the player somewhere,
    taking in fresh cells, the population manager and the frame (`step`). The five files are
    76 to 941 lines. Outside writes are 772 as before (932 if every file but `sim.rs` were
    outside, see 10.1a); the files over 1000 code lines went from 11 holding 51% of the code to
    10 holding 42%.
- [x] **10.2** Split `render.rs` into cars, people, traps, far and lights, then break up `sync`
  (470 lines).
  *Split up* as 10.1 was, one commit per file, each checked the same way. The lights are not a
  piece of `render.rs` yet: they are made inside `sync` (the cells' lamps, the police's roof
  lights, the headlamps' beams), so `render/lights.rs` comes after `sync` is broken up.
  `render`'s modules are re-exported `pub(crate)` (none of their items is `pub`).
  - [x] **10.2a** `render/people.rs`: the figures, moved intact with skeleton v2 (the back's
    four pieces, the collarbones, the feet: `Trunk`, `trunk_rig`, `relax_trunk`, `BACK*`,
    `HUNCH*`), the skin rig and its helpers, `Gait` and `pose_human`, seated, boarding, the face,
    the ragdoll, and the `Render` methods that pick a character's surfaces.
  - [x] **10.2b** `render/cars.rs`: the car's surfaces (glass, doors, lamps, beams, the low
    detail far off), `build_car`, the look of a driver in traffic, and the loads on a deck
    (`sync_load` and its packing, moved intact). Its items are `pub(super)` at most, so
    `render.rs` takes them with a private `use cars::*;`.
  - [x] **10.2c** `render/traps.rs`: a trap and its horse, harness and reins, the driver on the
    box, the loose horses and the coursing (`sync_trap`, `sync_reins`, `sync_animals`).
  - [x] **10.2d** `render/far.rs`: `Far`, the map beyond the loaded cells. (The sea plane is
    made in `Render::new` and stays there with it.)
  - [x] **10.2e** `sync` broken up (533 lines, 35 now): each block is a step of its own
    (`sync_cells`, `sync_lights`, `sync_cars`, `sync_humans`, `sync_rider`, `sync_player`,
    `sync_props`, `sync_pickups`, `sync_rockets`, `sync_heli`, `sync_effects`), its lines as
    they were, called where the block was. What changed inside them, and nothing else (a
    line-by-line comparison of the file before and after shows only these): the shared `seen`
    set is a fresh one in each step that cleared it (only membership is asked of it); a step
    that used the cars block's `cam` takes its own (`sim.cam.pos`, unchanged between them); the
    props step names `p = &sim.player` itself; the board, rider and load views are taken in
    `sync` just before the cars step (they were its first lines after declarations with no
    effect) and handed on; the cars step hands back where the player sits (`Seats`). The
    largest step is `sync_cars`, 151 lines. Found and left, as it changes nothing: the cars
    block drops the gone cars twice (a second loop joined on the first's closing line, a merge
    leftover), the second finding none.
  - [x] **10.2f** The cars step's two lights become functions of their own, so the lights can
    go together: `roof_light` (the police car's lit roof light) and `beam_lights` (head and
    tail lamps), their lines as they were, called where they were.
  - [x] **10.2g** `render/lights.rs`: `LIGHT_VIEW`, `sync_lights` (the cells' lamps and the
    warehouse's), `roof_light` and `beam_lights`.
  - [x] **10.2h** The steps go to their files: `sync_cars` and `Seats` to `render/cars.rs`,
    `sync_humans`, `sync_rider` and `sync_player` to `render/people.rs` (each appended as a
    second `impl Render` block, as moved).
  - 10.2 done: `render.rs` is 1084 lines (3192 before, 8.4b's test included), 460 of them its
    tests: `Render`, `Render::new` (with the sea plane), the shared surface helpers, the effects
    and `sync`, which now reads as its steps. The new files are 44 to 1181 lines
    (`render/people.rs`, 914 code lines). Files over 1000 code lines: 9, holding 36% of the code
    (11 and 51% before epic 10).
  - *Full set at the end of 10.2* (`0d298fe`, built and run from a `git archive` of it stamped
    now, in the Studio slot `epic10-full`): WebGPU 26 of 26 at 59 to 61 fps mean (49 to 60
    lowest); `joints` failed its last check the first time (`expect ragdoll == false`: during
    the shotgun and launcher shots he was thrown from (-60, -30) to (-52, -18), under a dip to
    49 fps) and passed when run again, stood still through all four. WebGL `smoke people
    stealth districts` 4 of 4 at 57 to 60 fps mean.
- [x] **10.3** Split `jobs.rs` into catalog and run; split `story/director.rs` into cut, stage
  and camera. One commit per file split, checked as in 10.1.
  - [x] **10.3a** `jobs/catalog.rs`: the kinds, targets, stages, `Job`, the boards and where
    they stand, finding plots and places, `build_job`. `jobs/run.rs`: a job being done:
    starting and ending it, its tick, the rider, `target_done`, `job_sync`, `update_jobs`,
    `job_story`. Left in `jobs.rs`: the player's progress and owned vehicles, the board's menu
    and yard, the harness helpers, the page's output, `Work` and the tests (1380 lines; 2985
    before).
  - [x] **10.3b** `story/director/stage.rs` (the frame: `update`, `step`, `enter`, the talk,
    `tick`, with `Phase` and `Talk`), `story/director/cut.rs` (cut scenes played and sought,
    and the actors' performance: lines, gestures, eyes, moving to marks) and
    `story/director/camera.rs` (`lens_fov`, `GAME_FOV`, a shot's subject, the cut and talk
    cameras). Left in `director.rs`: the story's state, the `Director`, input, starting and
    ending, effects, text, the harness and the page (1072 lines; 2212 before). The one
    reordering: `fade_at`, which stood after the `impl Director` block, comes before it in
    `cut.rs`.
  - 10.3 done: 7 files over 1000 code lines, holding 26% of the code.
- [x] **10.4** Feature state comes out of `Human` and `Car` (`fight`, `stay`, `perf`, `gang`,
  `own`) into side tables owned by each feature, keyed by entity id. One feature per commit.
  How: each table is a private `BTreeMap` keyed by the entity's id in the feature's own state,
  read and written through a few methods. Nothing walks a table: the game still walks `humans`
  and `cars` in their order and asks the table for each, so that the order of play, and with
  it every golden, stays as it was. Ids are never reused (`Sim::id`), so an entry left behind
  by an entity that has gone can never be taken for another.
  - [x] **10.4a** `own` (which of the player's vehicles a car is) to `Jobs::own`
    (`own_of`, `set_own`).
  - [x] **10.4b** `gang` (one of Mallone's motors, or called off) to `Gang::motors` (`motor`,
    `set_motor`). One loop that set it while picking cars by it now checks inside the loop, the
    same cars in the same order. Touches `app.rs` (the map's blip for his motors): quick set
    below.
  - [x] **10.4c** `stay` (one of the people at a place: a stall, a bench, the touchline, a
    fight's ring of watchers, Mallone's lookouts) to the crowd's own state: `Sim::crowd` and
    `Sim::crowd_t` (the blocks filled and the timer) become `crowd::Crowd { cells, t, stays }`
    (`stay`, `set_stay`, `take_stay`).
  - [x] **10.4d** `perf` (how a story scene has a townsperson act) to `gesture::Acting`, a
    `Sim` field as the director lives outside `Sim` and the renderer reads it; `stay_pose` is
    handed the performance. The player's own `Player::perf` stays (it is not one of `Human`'s).
  - [x] **10.4e** `fight` (squared up, been hit, fighting the player) to `fight::Boxing::fighters`
    (`fighter`, `fighter_mut`, `take_fighter`, `set_fighter`), 69 places in eight files, made by
    a script line by line and checked by the compiler and the goldens. Where the code took a
    man's fighting state out for his update and put it back, it now takes it from the table and
    puts it back, so that while he is being updated nobody else sees him as a fighter, as
    before. `fight::human_pose` (for the renderer) is handed the fighter.
  - [x] **10.4f** *Added, from the report's list of hooks on `Human`:* `signal` (a lookout on
    the phone) to `Gang::signals` (`signal`, `set_signal`; `human_pose` is handed it) and
    `guard` (one of the warehouse's guards) to `Stealth`'s `guard_ids` (`is_guard`,
    `set_guard`). Two small features of the same kind in one commit.
  - Left on `Human`, as they are not one feature's: `actor`, `gesture` and `pose` (a scene's
    people and how they stand or sit: written by the story, the crowd, the fists and the
    harness's puppets alike). `Human` has 39 fields (44 before 10.4), `Car` 39 (41).
  - *Quick set for 10.4b* (`59dbe18`, slot `epic10-full`): WebGPU `smoke radio stealth` pass
    (60 fps mean); WebGL `smoke` failed `until cops > 0 30` the first time (no police reached
    him within 30 s: the chance noted under 1.4, while the Studio was also building this
    epic's tests) and passed when run again (58 fps mean).
  - *Full set at the end of 10.4* (`dfbd5e8`, slot `epic10-full`): WebGPU 26 of 26 at 59 to 61
    fps mean (47 to 59 lowest), WebGL 4 of 4 at 57 to 60 fps mean, all the first time.
- [ ] **10.5** `Boxing`, `Jobs`, `Gang` and `Stealth` own their behaviour, instead of
  `impl Sim` blocks spread across files.
  - Done when outside `Sim` writes are under 300 and pub fields are under 45%.
  - *Measured first:* nearly every `impl Sim` method in the four files that changes its
    feature's state also reads or changes the player, the people, the cars or the effects, so
    no method can move as it is. What moves is the part of each that is the feature's own: the
    runs of lines that change only the feature's state (its clocks, counters, flags, what it
    shows) become methods of the feature's type, called where the lines were; `impl Sim` keeps
    what joins the feature to the rest of the game. One feature per commit.
  - [x] **10.5a** Mallone's gang (`impl Gang`): `alert`, `chase`, `call_off`,
    `say_backed_off`, `boss_beaten`, `seen_off`, `clocks`, `held`, `wear_off`, `send_due`,
    `lost`, `rang`, `boxing_in`, `dragged_out`. Outside writes 761 to 723.
  - [x] **10.5b** The warehouse (`impl Stealth`): `lock_in`, `put_back`, `item_arrives`,
    `work_door`, `swing_door`, `dragged_back`, `engine`, `feet`, `blows`, `heard`. Outside
    writes 723 to 691.
  - [x] **10.5c** The fists (`impl Boxing`): `lock_on`, `stand_down`, `presses`,
    `auto_pressed`, `ko`, `clocks`, `losing_lock`, `street_on`, `street_over`, `street_quiet`,
    `melt`, `begin_bout`. Outside writes 691 to 646.
  - [x] **10.5d** The jobs (`impl Jobs`): `fresh_start`, `take_on`, `banner`, `lost`, `paid`,
    `clocks`, `boards_near`, `hint_due`, `sync_due`, `close_board`. Outside writes 646 to 615.
    (10.5a to 10.5d were written together and tested together (169 pass, goldens included);
    each commit's own tree was then tested from a `git archive` of it.)
  - [x] **10.5e** *Pub fields*, as 5.5a did for items: every `pub` field of a core struct
    became `pub(crate)`, then the clients (`game` and `executor-wasm` for wasm, `webgpu`,
    `tools/maps`) were compiled and `pub` put back on each field their compilers named, until
    all built: 84 fields stay `pub` (the scene and its nodes, lights, sprites and skins, `Caps`,
    `Changes`, `Camera`, meshes and their vertices, textures, and `App`'s input). 16 fields
    that nothing reads at all, which `pub` had kept the compiler from pointing out, were left
    `pub` so as not to add 16 warnings; they are for deleting in a chunk of their own:
    `roads::Edge::gen`, `ground::Deck::under_dir`, two `name`s in `roads::layout`,
    `Car::fx_t`, `check::Report::needed`, `data::Issue::source`, `data::Issue::line`,
    `data::Story::id`, `FarCell::verge`, `world::Cell::kind`, and the five already `pub`
    before (`Stay::idx`, `Bout::fair`, `Watcher::style`, `Job::origin`, `plan::Landmark::rot`).
    Pub fields: 67% to 5%. *What this measures:* the core's surface to its clients. The core
    is one crate, so inside it a `pub(crate)` field is as open as a `pub` one was; the
    encapsulation inside the core is what the outside-writes count measures, not this.
    *Found on the way:* `cohesion.py` found `Sim`'s fields with a pattern that knew only
    `pub `, so it had never seen `Sim`'s `pub(crate)` fields (from epic 5) and would have seen
    none after this chunk (it read 0 outside writes). It now takes any `pub(...)`; measured on
    the tree before this chunk the count is the same, 615 (those fields had no outside writes),
    but 31 files touch `Sim`'s fields, not the 22 it said.
  - *Where 10.5 stands, left unticked:* pub fields 5% (target under 45%, met, with the caveat
    above); outside writes 615 (772 at the start of the epic; target under 300, not met). By
    field: the player 113, the effects asked for (`fx`) 95, the cars 58 and the people 51, the
    camera 38, and the features' own state still written from outside their types: boxing 67,
    jobs 63, stealth 40, prejudice 31, gang 23. By file: `fight.rs` 116, `stealth.rs` 94,
    `prejudice.rs` 60, `jobs.rs` 58, `jobs/run.rs` 56, `app/commands.rs` 45, `gang.rs` 41, the
    director 57. Of the features' own 193, most are the harness commands' arms (`box`,
    `stealth`, `job`, `gang`: a field set from an argument), the director and the other
    features writing into them (a scene sets a bout's purse, the fists tell the gang a lad is
    down), and lines tangled with the world inside one condition. Some more could move as
    10.5a-d did, perhaps 100; the other 300 or so are the features acting on the shared world
    (moving the player, pushing effects, spawning and removing people and cars), which go only
    if a feature asks for a change instead of making it: 10.6's question.
- [ ] **10.6** *Decide after re-measuring:* systems and events (`Sim` as an entity store plus an
  event queue).
  - [x] **10.6a** *Measure first, as 10.1a:* `tests.py` counted each file split out in this
    epic as a module of its own with no tests, though its code is tested by its parent's tests
    exactly as before, and the untested share read 37% (18% before the splits). The fifteen
    split files now count with their parent (`SPLIT` in `tests.py`): 18%.
  - **Re-measured** (`sh tools/maint/run_all.sh`, at `5447316`; before epic 10 = main
    `9a2e2fb`):

    | | before epic 10 | now |
    |---|---|---|
    | overall score | 5.3 | 6.2 |
    | outside writes to `Sim` fields | 772 | 615 |
    | pub share of struct fields | 67% | 5% |
    | largest component cycle | 21 of 35 | 21 of 35 |
    | mutual component pairs | 30 | 30 |
    | files over 1000 code lines (share of code) | 11 (51%) | 7 (26%) |
    | largest file, code lines | 3069 (`sim.rs`) | 2014 (`town/graph.rs`) |
    | `Sim` methods (files with `impl Sim`) | 220 (12) | 220 (18) |
    | hub files per feature | 7.8 of 9 | 7.8 of 9 |
    | untested code | 18% | 18% |

  - **Recommendation: not now.** Do two cheaper things first, and decide on events only when
    something needs them. The evidence:
    - *The order of play is already a list of systems.* `Sim::step` calls the features one
      after another in a fixed order (`box_auto`, `update_player`, `update_boxing`,
      `update_gang`, `update_prejudice`, `update_driven`, `update_stealth`, the props, the
      helicopter, rockets, pickups, `manage`, `update_animals`, `update_jobs`, the prompts, the
      camera). Making that a `System` list, as epic 9 did for the shell's features, is a small
      change with no change in behaviour, and it would make the order a thing a feature
      declares rather than a line in `step`.
    - *What is left of the 615 is mostly features acting on the shared world*, not on each
      other: the player 113 (of which about 90 are placing him: `x`, `z`, `y`, `heading`, at a
      story's stage, a harness command, the warehouse; `Sim::stand` already does this), the
      effects 95 (`Sim::fx` is already an event queue, drained by the renderer and the app: a
      push is an event in all but name), the cars 58 and people 51 (spawning, removing,
      knocking down: `spawn_human`, `knock_human` and the like exist for some), the camera 38
      (the harness and the story placing it). A queue of requests would move these writes
      into handlers but not remove the coupling: each feature would still need to know what
      to ask for.
    - *Deferring a change changes the game.* Today a change is made where it is decided, and
      the code after it in the same step sees it. Applying requests at the end of a step, which
      is what an event queue means, changes what happens within a frame: the goldens (the page,
      the tiles), the 89 scenarios and their timing would move, and they would have to be
      re-blessed and re-tuned, which this refactor's rules do not allow. Applying them at once
      instead is only method calls under another name.
    - *The merge pain it was meant to ease is elsewhere.* The hub files per feature are still
      7.8 of 9 and the largest cycle still 21 of 35: a feature is wired into `sim.rs`'s `Sim`
      (its field), `render.rs` (its posing), `lib.rs`, the page and the harness. Events
      would not change that wiring.
  - **What it would take, if wanted later:** (1) a `System` trait and the list in `step`
    (small: one commit, golden-checked); (2) named changes to the shared world, applied at
    once, in place of raw writes: `place_player` (from `stand`), `pay`, `spawn`/`remove` for
    people and cars, `knock`, `say` for effects, `aim_camera`; about 300 of the 615 writes
    would become calls, one place per kind of change for its rules (an estimate from the
    counts above; it would also take the count under 300); (3) only then, if a need arises
    (a replay log, a network game, features in parallel), a queue behind those same names,
    with a frame's order decided once and the goldens re-blessed in a commit of their own.
    Steps 1 and 2 are refactor-only and could be epic 11; step 3 is a design change for the
    author to decide.
  - Left unticked: the recommendation is written; the decision is the author's.

## Epic 11: Split `chore_core` into crates (report dimension 10) — *after the `Sim` route's narrowing*

(10.6's "epic 11", the system list and named world changes, was done as M11, M33 and M34 in
`docs/MAINTENANCE_REVIEW.md`, so the number is free.)

**Why.** Dimension 10 (build, assets, parallel work) reads **1.9** at `4051ea51`: `chore_core` is
50,940 code lines in one compilation unit, past the score's floor of 50,000, so its sub-score is
0; the other half is the 19 `include_bytes!` into `game/assets` (3.7). It was 42,932 on
2026-12-03: 8,000 lines in six days of feature merges, at which rate any crate line drawn now is
crossed again within days unless new features land in crates of their own. Every core edit
re-checks the whole crate, and the release client (`codegen-units = 1`) re-codegens all of it.

**What the graph says** (`modgraph.py`'s own parser at main `bb3b321b`, tests left out as the
report leaves them; each top-level module put in a proposed crate and the edges between crates
counted; code lines as `complexity.py` counts them):

- `sim` is in no cycle (M34). It uses, of `chore_core`, only `ragdoll`, `gesture` (which uses
  `face` and `varder`), `compare`, `matchday`, and one type of `boxing` (`Style`, in two cues of
  `sim/cue.rs`). 37 of the other modules use it.
- Every `impl Sim` is in `sim/` (225 methods in 33 files) and every `impl Render` in `render/`, so
  no feature has inherent methods on another crate's type to move first.
- The one cycle in `chore_core` is the posing one, `beasts derby eggs render site` (`knot.py`'s
  failure at `4051ea51`): `derby`, `eggs` and `site` reach `render` only by
  `downcast_mut::<render::Render>()` in `Feature::pose`; `render` names their `Show`s, holds their
  posing state as fields (`eggs_show`, `derby`, `derby_show`, `site_dog`) and lists their `POSES`;
  `render::far` has an "EGGS HOOK" (`eggs::soften`, `FAR_CHUNKS`); `trotshow` names
  `render::drive::effort`. `beasts`↔`render` is mutual too, and stays: they go together.
- 18 test files or test modules reach up across the lines below (`Sim::new`'s test use of
  `app::systems::ALL`, feature tests that make a `story::Director`, `render/animq.rs`'s of `App`
  ...): a test cannot name a crate above its own, so each moves up first.

**The crates**, lowest first (each may use those above it in the table, and `chore_map`):

| crate | modules | code lines | its edges today (core modules) | cut first | a change in it recompiles |
|---|---|---|---|---|---|
| `chore_sim` | `sim ragdoll gesture face varder matchday compare feature js json daytime weather act` | 13,177 | out: `boxing` (`Style`) only; in: 38 modules | `boxing::Style` down (11.5a); 6 test files up (11.5b); `pub` for 80 path items, about 131 of `Sim`'s functions and its 31 `pub(crate)` fields (11.6a) | everything, 50,940 (as now) |
| `chore_play` | `boxing jobs fight animals gang prejudice record driven stealth strays ride fx signals clocks busker cob` | 13,440 | out: `compare face feature gesture js json ragdoll sim`; in: `app eggs firsts render ride_on scramblers site story trotting`, and `sim` (`boxing::Style`, cut in 11.5a) | 7 tests up (`story::Director`, `story::data`, `app::App`, `plant`); `pub` for 102 path items | 37,423 |
| `chore_story` | `story` | 7,672 | out: `act animals boxing compare driven face feature fight gesture jobs js json record sim varder`; in: `app radio` | the features' tests that make a `Director` up (`derby`, `eggs` arcade and yardman); `pub` for `Scenes`, `NEW_WORD` and what `app` calls of the director | 13,401 |
| `chore_pose` | `render beasts` | 8,618 (about 7,800 after 11.4) | out: 25 modules, `derby eggs site` among them (cut in 11.4); in: `app derby eggs site trotshow` | 11.3, 11.4; 2 tests up (`render/animq.rs`: `App`; `beasts`: `trotting::gait`); `pub` for 5 items and the posing kit `derby` and `eggs` call | 16,311 |
| `chore_farmyard` | `farmyard` | 340 | out: `feature js sim`; in: `app` | nothing | 6,069 |
| `chore_derby` | `derby` and its posing | 933 (about 1,240 with it) | out: `feature gesture js render sim`; in: `app`, `render` (cut in 11.4a) | 11.4a; its test of a `Director` up | about 7,000 |
| `chore_eggs` | `eggs` and its posing | 1,031 (about 1,530 with it) | out: `boxing feature fight gesture js ragdoll render sim`; in: `app`, `render` (cut in 11.4b) | 11.4b; two tests of a `Director` up | about 7,300 |
| `chore_core` (left) | `app`, and `trotting scramblers site ride_on cattle_grid trotshow puppets plant onhome firsts carrying garden dev moveset radio` | 5,729 | the top: the client's crate, re-exporting the others at their paths | | 5,729 |

The stack has no cycle once 11.3 to 11.5 are done (checked over the graph with those edges
cut). The derby and the eggs sit *over* the posing crate, with their posing files moved beside
them: then a feature is one crate, its logic and its look, and `render` names none of them. The
other way round (the features under `render`, handing it their `Show`) would keep the cycle cut
but recompile the posing crate for every change to a feature.

**Effect on dimension 10.** The score takes the largest core crate. With `chore_sim` out,
`chore_core` is 37,763 and the largest is `chore_map` at 39,722: the crate sub-score goes 0 →
2.6 and dimension 10 **1.9 → 3.1** (overall about +0.04, the dimension weighing 3%). Every
later crate leaves dimension 10 at 3.1 while `chore_map` is the largest; what they do for the
score is keep `chore_core` under it as features land (at the week's rate `chore_core` alone
would pass 39,722 again within a day or two of merges). Beyond 3.1 needs `chore_map` split
(`town` is 22,730 of its lines, `tex` 6,586, `roads` 5,982) and the baked assets out of
`include_bytes!`: not this epic.

**Effect on build time** (to be measured, 11.2; the yardstick is M19, where moving the map out
from under the simulation, one crate of 62,000 code lines becoming 32,000 over the map's 30,000,
took a test build after a line in `sim.rs` from 28 s to 13 s and a release client build after it
from 110 s to 68 s, and one after a line in `town.rs`, now below, from 28 s to 31 s). Expect a rebuild to scale with the lines in the right-hand column,
plus a few seconds for each crate built one after the other. Of the 164 commits to `core/src`
since 2026-11-28 (M26 to M34 among them, so heavy on the simulation), 105 touch `chore_sim`'s
modules and would rebuild everything as now; 27 reach no lower than `chore_play`, 9
`chore_story`, 9 `chore_pose`, 1 the eggs and 13 only what stays in `chore_core`. Averaged over
them, about 20% fewer lines recompiled per commit; for feature work (a story scene, a pose, an
egg) 65 to 85% fewer. With `chore_sim` alone, the 59 commits (36%) that do not touch it
recompile 37,763 lines in place of 50,940.

**Ranked by value against effort:**

1. *The in-tree cuts* (11.3 to 11.5). Small, behaviour-free, and needed by every crate; they also
   end the posing cycle `knot.py` stopped on. Can run now, beside the `Sim` route: they touch
   `render/` and the features, not `Sim`'s interface (11.5a excepted: one type into `sim/cue.rs`).
2. *`chore_sim`* (11.6). The most value (dimension 10 to 3.1, the compiler holding the line
   round the simulation that `direct.py` holds by script, and the floor every other crate stands
   on) and the most effort: publishing `Sim`'s interface. Gated on the route below.
3. *`chore_farmyard`* (11.7). Almost no effort (no cut; 1 item named from above) and small
   value on its own, but it proves the recipe for a feature in a crate of its own.
4. *`chore_story`* (11.9). A quarter of core commits touch the story; after the split they
   rebuild 13,401 lines, and the story compiles beside the posing crate.
5. *`chore_pose`* (11.10). A quarter touch `render/`; they rebuild 16,311 lines.
6. *`chore_derby`, `chore_eggs`* (11.11). Little effort once 11.4 and 11.10 are done; each
   becomes a feature nobody else's branch can touch.
7. *`chore_play`* (11.8). Medium-high effort (102 items, 7 tests) and the least gain of its own
   (37,423 lines rebuilt), but `chore_story`, `chore_pose` and the eggs stand on it, so it comes
   before them in the order.

The order is forced by the dependencies: 11.1 to 11.5, then the gate, then 11.6, 11.7, 11.8,
then 11.9 and 11.10 (either first; both stand on 11.8), then 11.11.

**The gate: the `Sim` route stays first.** The route's narrowing follow-ups
(`docs/MAINTENANCE_REVIEW.md`, M34, "What a later person should do next", 1 to 4: ids at the
edge; `driven`'s seat-keeping into `sim/`; the seventeen functions nobody outside calls made
`pub(in crate::sim)`; `stand` beside `stand_him`), and the 31 `pub(crate)` fields of `Sim` behind
questions (the dice, `parts`, `asked`, `time` the bulk), come before 11.6: a crate line turns
every `pub(crate)` it crosses into `pub`, so drawing it first would publish the wide interface
the route is narrowing. Where the two meet:
- 11.6a's list *is* the route's interface: what the compiler names there is what the route has
  left. Each narrowing slice shrinks 11.6a.
- `rig()` stays reachable from `chore_core` (the harness commands are game code), so a crate
  line does not close it; `direct.py`'s checks and the review word stay.
- `cohesion.py`'s `SIM_OWN` and `direct.py` find `sim/` by path (`core/src/sim/`): 11.1 first,
  or the move would read as a fall in outside writes with nothing changed.
- Dimension 2's "`Sim` methods 225 in 33 files" (sub-score 1.2) is the route's to move; the split
  does not change it.
- 11.5a moves a type into `sim/cue.rs`: after any route slice open on that file.

**Working agreement for this epic**, as for epic 10: a move is a commit of its own, checked line
by line (the files' lines unchanged but for paths, the `use` lines and the `pub` the line
needs); a visibility change is a commit of its own, made from the compiler's list; the told,
tile and texture goldens are unchanged throughout (no task here changes behaviour); each crate's
lib re-exports what it stands on at the old paths (`pub use chore_sim::sim;` and so on), as
`chore_core` re-exports the map's modules, so that the moved code's `crate::sim::...` still
resolves and the client's `chore_core::...` paths do not change; pointers in `CLAUDE.md`, the
READMEs and `docs/` follow in the same commit (`docs.py` finds what is missed). The new crates
are members of the root workspace beside `core` and `map`.

- [ ] **11.1 Measure first: the tools know the workspace's crates.** `common.py`'s `CORE_SRC` and
  `CRATES` come from the workspace (`cargo metadata --no-deps`, or the root `Cargo.toml`'s
  members), and every script that names `core/src/...` (`cohesion.py`'s `SIM_OWN` and `Sim`'s
  files, `direct.py`, `contracts.py`, `score.py`, `history.py`, `tools/metrics/growth.py`) finds
  the file by module instead; `layers.py`'s `MAP_CRATE` becomes a crate for each module, and it
  prints the edges across every crate line, as it does the map's (0). It stops (M29) if a
  member's `src/` is read by no script. Done when `run_all.sh` gives the same numbers on the tree
  it starts from, and a trial crate made by script on a scratch branch (not committed) is counted,
  its lines in its own crate and none lost.
- [ ] **11.2 Baseline times** (M31, on an idle Studio). `studio_times.sh` also adds a line to
  `render.rs`, `story/director.rs` and `derby.rs`, beside `sim.rs` and `town.rs`. Done when the
  table is here with its first column; a column is added after 11.6, 11.8 and 11.11.
- [ ] **11.3 `Render` is handed its posing list, and keeps a feature's posing state by type.** As
  `Sim` is handed its systems (M34 (a)): `render::POSING` is assembled beside `app::systems` and
  handed to `Render::new`, its order and its test unchanged; `Render` gets a typed store for the
  features' posing state (as `sim::Parts` keeps theirs with the world), so that a feature's
  things are no field of `Render`. Done when `render.rs` names no feature's `POSES`; told
  unchanged.
- [ ] **11.4 The features' posing beside the features.** One commit each, the posing files moved
  as they are (`git mv`), their state from `Render`'s fields into the store of 11.3:
  - [ ] **11.4a The derby.** `render/derby.rs` (306 lines) to `derby/`; `derby`, `derby_show` out
    of `Render`. Done when `render` names nothing of `derby` (7 items today: `BitKind`, `Flag`,
    `HALF`, `MID`, `ROPE`, `Show`, `at`) and `derby` → `render` is the only edge between them.
    *First see whether the fix for `4051ea51`'s `knot.py` failure, being made now, did this.*
  - [ ] **11.4b The eggs.** `render/eggs.rs` and `render/eggs/arcade.rs` (499) to `eggs/`;
    `eggs`, `eggs_show` out of `Render`; the far map's EGGS HOOK becomes a hook the far map
    offers (a softening asked for by whoever wants it), not a call to `eggs`. Done when `render`
    names nothing of `eggs` (`Act`, `Drawn`, `Show`, `key`, `soften`, `FAR_CHUNKS`).
  - [ ] **11.4c The building site's dog.** `render/sitegfx.rs` to `site/`, `site_dog` into the
    store. Done when the component cycle is `beasts render` alone (its line in `cycles.txt` only
    loses names).
  - [ ] **11.4d `trotshow`'s effort.** `render::drive::effort` (a function of a `Car`: how hard a
    trap's horse works) goes beside the trap's gaits in `sim/`, re-exported from `render::drive`.
    Done when `trotshow` names nothing of `render`.
- [ ] **11.5 The simulation's layer names nothing above it.**
  - [ ] **11.5a `boxing::Style` beside the cues** that name it (`sim/cue.rs`'s `Bout` and
    `Hostile`), re-exported from `boxing`. Done when `sim` uses, of `chore_core`, only
    `ragdoll gesture compare matchday`.
  - [ ] **11.5b Its tests that reach up move up**, one commit a file, lines as they were:
    `Sim::new`'s test-only use of `app::systems::ALL` (`sim.rs`; the tests are handed the list,
    or the test goes to `app`'s), `sim/pops.rs`'s two tests of the horses (`animals`),
    `sim/parking/tests.rs` (`render::car_frame`, `model_set`), `sim/horsebox/tests.rs` (`beasts`,
    `ride_on`), `sim/traffic_tests.rs` (`signals`), `varder.rs`'s test (`story::data`). Done when
    no test in `chore_sim`'s modules names a module outside them; `knot.py` checks it from 11.1's
    crate list (a test edge up a crate line is a build failure later, so it stops now).
- [ ] **11.6 `chore_sim`** (after the gate above).
  - [ ] **11.6a What the line needs, made `pub`**, from the compiler's list as in 5.5a and 10.5e:
    on a scratch branch the modules are moved and the compiler names every item, method and field
    the rest of the core uses; on the real tree exactly those become `pub`, nothing else.
    Today's size of it: 80 path items not `pub` (`feature::Cx`, `Feature`, `Page`, `StoryView`,
    `compare`'s and `gesture`'s), about 131 of `Sim`'s functions and its 31 `pub(crate)` fields
    (M34's count at its end), less what the route has narrowed by then. Done when the tests pass
    and the told golden is unchanged; the count goes in the score row.
  - [ ] **11.6b The move.** The thirteen modules to a crate `chore_sim` in `sim/` beside `map/`
    (`sim/src/sim.rs`, `sim/src/gesture.rs` ...; `wasm-bindgen` goes with `js`, `embed-models`
    is passed through); `chore_core` re-exports them at the same paths. Done when
    `cargo test --workspace --release` passes on the Studio, `knot.py`, `direct.py` and `layers.py`
    pass, and `run_all.sh` reads `chore_sim` about 13,200 and `chore_core` about 37,800 (plus what
    landed meanwhile), dimension 10 3.1.
- [ ] **11.7 `chore_farmyard`, the pilot feature crate.** `farmyard` (340 lines; used only by
  `app::features`) to a crate of its own (`features/farmyard/`, unless 11.6b's review chooses
  otherwise). `CLAUDE.md`'s "Working in parallel" gets the recipe: a new feature is a crate over
  `chore_sim` (and `chore_play` or `chore_pose` when it needs them), one dependency line in
  `chore_core`'s `Cargo.toml` and its line in each list it joins. Done when it builds and its
  tests pass in its own crate, and `Farmyard` is the one item `chore_core` names.
- [ ] **11.8 `chore_play`.** First its tests that reach up (one commit a file): `clocks`' and
  `strays/tests.rs`'s `story::Director`, `cob/tests.rs`'s `app::App`, `driven`'s test of
  `story::places`, `jobs/labour.rs`'s test of `plant::tip_lever`, `prejudice`'s and
  `record/tests.rs`'s `story::data`. Then 11.8a the compiler's `pub` list (102 path items today:
  `animals::of`, `mine`, `with`, `clocks::Dial`, `Support` ...) and 11.8b the move, as 11.6. Done
  when the tests pass, the goldens are unchanged and `chore_core` is about 24,300.
- [ ] **11.9 `chore_story`.** First the tests that make a `Director` outside the story
  (`derby/tests.rs`, `eggs/arcade/tests.rs`, `eggs/yardman.rs`'s, which also names
  `story::data`) move to the story's or `app`'s tests. Then the `pub` list and the move. Done when
  a line in `story/director.rs` rebuilds `chore_story` and `chore_core` only.
- [ ] **11.10 `chore_pose`.** First `render/animq.rs`'s test (`App`, `SEED`) and `beasts`' test
  (`trotting::gait`) move up. Then the `pub` list (5 items named from above today, `FAR_SINK`,
  `LAYOUT`, `on`, `set` among them, and the posing kit the derby's and eggs' files call) and the
  move. Done when a line in `render.rs` rebuilds `chore_pose`, the derby, the eggs and
  `chore_core` only.
- [ ] **11.11 `chore_derby` and `chore_eggs`**, one commit each, each with its posing, over
  `chore_pose` (and `chore_play` for the eggs' `fight::of` and `mine`). Done when a line in
  `derby.rs` rebuilds `chore_derby` and `chore_core` only. *End of epic: the full set, the
  times of 11.2 again, and a score row.*

Left in `chore_core` after 11.11: `app` (1,363) and fifteen small features (4,366). The graph
names the next by the same recipe if wanted: `trotting` with `ride_on` and `trotshow` (about
2,200, over `chore_play` and `chore_pose`), and `scramblers` with `site` (about 1,100).

## Later

- Move the height queries (`world::ground_y`, `roads::ground`) into a leaf `ground` module (the
  `world → town` inversion and the land in `terrain.rs` were done in M12).
- Turn gameplay tuning numbers into named consts or `Tune` structs (sim, fight, fx, jobs, crowd),
  aiming for fewer than 10 literals per named const.
- Split the rest of the core into crates once its cycle is broken (the map went first:
  `chore_map`, M19; the rest is planned as epic 11, now that M34 took the simulation out of the
  cycle), and move the baked assets out of `game/assets`. Split `chore_map` too (`town` is
  22,730 of its 39,722 code lines): after epic 11 it is the largest crate, which dimension 10
  follows.

---

## Notes on the run of epics 1 to 5 (2026-11-23)

- **Order.** 1.4 needed 20-run loops of two scenarios on two clients (some hours on the Studio),
  so 2.1 to 3.3 went on meanwhile and 1.4's commit landed after 3.3. Nothing in epics 2 and 3
  touches what 1.4 measured.
- **The Studio went off the network at about 11:05** (ssh refused on 2323 and 22, ping still
  answered) and was still off at 12:40, when this run stopped. From then on the core tests ran
  on this machine (`cargo test -p chore_core --release`, the command `remote.sh test` runs, 141
  pass) and the Fyrox client was checked here (`cargo check -p heatwave`). **Not yet done, for
  when the Studio is back:**
  - the WebGPU build of 4.1 to 5.5b (the last WebGPU build that passed is 3.3's; epic 5 only
    lowers items no client names, and 4.x touches the page and `js.rs`);
  - the quick sets of 4.1 (keyed HUD) and 4.2 (key table), which change `main.js`;
  - 1.4's confirming 20-run loops (`smoke` and `job-tarmac`, both clients) at 1.4's tree: the
    loop was running in slot `maint-after2` when the Studio went off;
  - the full sets at the end of epics 1 to 5 (none ran: epics 1 to 3 were waiting on 1.4's
    loops). One run of the full set at the epic 5 checkpoint covers them, and a run of every
    scenario on WebGPU for 2.3 (`expect`/`until` now fail on a missing field).
  Scripts: `harness/remote.sh` as usual; the loops used `flake.sh <slot> <tag> 20` and the tally
  `tally.sh <tag>` in `~/eggbox/cag-work/` on the Studio.

## Notes on the run of epics 6 to 9 (2026-11-23)

- **Full set at the end of epic 6** (`05111ea`, built and run from a `git archive` of that commit
  in the Studio slot `maint2-full`, so that later edits could not leak in): WebGPU 26 of 26 pass
  at 59 to 61 fps mean (56 to 60 lowest), WebGL 4 of 4 at 59 to 60 fps mean (53 to 60 lowest).
  This is also the first full set since epic 1, so it covers what the notes above left for the
  Studio (the WebGPU build of 4.1 to 5.5b, the quick sets of 4.1 and 4.2, the full sets of epics
  1 to 5). The 20-run loops of 1.4 were not re-run.
- **Full set at the end of epic 7** (`9b8a92d`): WebGPU 26 of 26 at 59 to 61 fps mean; WebGL
  `smoke people districts` pass (56 to 60 fps mean), `stealth` failed its first block. See the
  stealth note below.
- **Epic 8** changed no code that runs (every addition is under `#[cfg(test)]`, and tools), so
  epic 7's set stands for it.
- **How epics 8 and 9 were checked.** The Studio was busy timing full sets, so 8.1 to 9.10c
  were committed on this machine's tests, then each commit's own tree (a `git archive` of it)
  was run through the Studio's core tests: all pass (147 tests at 8.1 rising to 159), the tex
  and tile goldens and the golden of what the page is told included, so those hashes agree
  across the two machines. The quick sets of 9.1 to 9.9 are covered by epic 9's full set at
  the last code commit. *Pitfall found on the way:* `git archive` stamps every file with the
  commit's time, so on a slot that had built newer sources cargo reused its old binary; the
  first round of per-commit tests (all "147") and a first try at an epic 6 build were stale and
  were run again with the files stamped now (`tar -m`).
- **Full set at the end of epic 9, and every scenario on WebGPU** (`2266e8a`): WebGPU 71 of
  73 passed at 42 to 61 fps mean; the other two (`new-streets`, `night`) stopped on
  `ENOSPC: no space left on device` writing a screenshot on the Studio (129 GB free again
  afterwards) and passed when run again (60 fps mean each), so all 73 pass. The slowest were `job-moor` (42 fps mean, 31
  lowest) and `job-chippy` (48, 41), neither in the usual set, so there is nothing of this
  run's to compare them with. WebGL: `smoke people districts` pass (59 to 60 fps mean),
  `stealth` failed its first block again.
- **WebGL `stealth`, first block.** It fails as one piece (no `g0_*` fields within the 3 s
  `until`, the light 0.08): 1 of 1 at epic 7's full set, 2 of 4 re-runs at epic 7, epic 9's
  set; a real epic 6 build passed 5 of 5 (and its full set). Epic 7 changed nothing the
  Fyrox client gets (the same caps values, the camera read through a method), so the change
  is in timing, not in what happens. The cause: the block put the guard down (`stealth guard`)
  while the player was still at the start, a kilometre off, then moved him (`stealth at`); the
  sim's clean-up of far people (230 m) removes the guard if one of its ticks falls between the
  two lines, and then the warehouse has no guards. Whether it does depends on frame timing at
  the start (WebGL's catch-up frames). The scenario now puts the player there first
  (`stealth at` loads the cells round him), as every later block already has him on site; a
  test change only. On epic 9's build it then passed 5 of 5 on WebGL (59 to 60 fps mean) and
  2 of 2 on WebGPU.
- **Not done:** the stash entry `maint2-epic8-wip-afe450` (`4969382`), used to set epic 8 aside
  while measuring 7.1, was applied but not dropped: the command was refused by the
  environment's permission classifier. It is in the shared stash list and can be dropped.

## Notes on merging epics 6 to 9 into main (2026-11-23)

Main had gained skeleton v2, the story places (Skelby Viaduct on the network, the phone box,
the moor lane and camp, safe-house doors), story beats 7-12 and roof loads with tarmac under
roads. The merge (`git merge --no-ff`) conflicted only on `harness/TASKS.md`.

- **TASKS.md.** Main's copy was split along the same section lines as 6.2 (the same split of
  the fork's copy gives the refactor's files byte for byte), so all of main's edits (the story
  S-tasks S3-S25, grass under roads, roof loads, the viaduct off the map's list) are in
  `harness/tasks/{story,webgpu,gameplay,map}.md`; `TASKS.md` is gone. The scenes' and cast's
  comments now point at `harness/tasks/story.md`. The root `README.md` was left as main has it
  and still names `TASKS.md` (not to be staged by agents).
- **Code.** Auto-merged: `render.rs` keeps the caps and main's skeleton and `sync_load`;
  `story/data.rs` has the eight new scenes; the `stealth` scenario keeps the player-first fix.
  Main changed no `app.rs`, `js.rs`, `main.js` or `hw.mjs`, so nothing had to be re-applied in
  the new app structure. `tools/maint/cohesion.py` no longer lists `town/rail.rs`, which main
  removed.
- **Goldens** (separate commit). The texture hashes held. The tile hashes and the golden of
  what the page is told were checked step by step, merging the refactor into each of main's
  merges: skeleton v2 changed only the page's `nodes`; the places changed 13 tiles (the viaduct
  and station directly, the rest because the network's new roads renumber the edges zebras and
  flats are hashed by; with the old network and only the new phone box and doors, only the
  viaduct tile moved) and the page; beats 7-12 changed only the page (01-out's music, voice and
  story panel); tarmac under roads changed 13 tiles' cells and none of their stand-ins.
- **Runs** (Studio slot `integrate`). Core tests 161 pass. WebGPU, all 88 scenarios: 86 passed
  the first time at 42 to 61 fps mean (`job-moor` 42 and `job-chippy` 47 the slowest, as at
  epic 9); `story-05-crossing-over` (a punch short of `box_landed >= 3`) passed when run
  again; `border` failed twice the same way and then passed (and passes on WebGL, and twice on a
  build of main alone). Its way back `mount`s the nearest vehicle and twice that was a trap
  going by, not the spawned hatch; the core replaying the scenario's steps headless is the same
  as main's in every field of all 3,055 frames, so it is when the harness's steps land, under
  a Studio loaded by other agents. WebGL: `smoke people stealth districts story-01-out
  story-12-home escape job-scrap` all pass, 56 to 60 fps mean.
- **Score.** The largest cycle has read 21/35 since epic 9 added `feature`, `radio` and `json`
  (the branch's own report says so); the log's 19/32 was not updated then.

## Notes on the run of 8.4b and epic 10 (2026-11-23 to 24)

- **Start.** The branch began at main `9a2e2fb` (skeleton v2, the water work, epics 6-9 merged).
  Main was not merged in again: nothing in this run needed it.
- **How it was checked.** Every commit: the core tests on the Studio (slot `epic10`), 162 at the
  start and 169 from 8.4b on, the texture and tile goldens and the golden of what the page is
  told among them; none changed. Every pure move was also checked line by line (the old file's
  lines are the new files' lines, in the same order, but for the new files' doc, `use` and
  wrappers and the `pub(super)` a moved private item gains). 10.5a-c were committed from a tree
  tested with 10.5d, and then each tested from a `git archive` of its own commit. Full sets
  and the final runs were built and run from `git archive`s stamped now (`tar -m`), in the slot
  `epic10-full`, against cargo reusing an older build.
- **Final runs** (`8a64d59`, the code as it stands; 10.6 is notes only): **every WebGPU
  scenario**, 89: 87 passed the first time, 41 to 61 fps mean (`job-moor` 41, `job-chippy` 43
  the slowest, as at epic 9; the rest 58 to 61). The other two:
  - `border` failed `until x > -2950 30` and the two after it, the same way twice (to the
    centimetre). A build of main `9a2e2fb` fails it the same way: not this epic's.
  - `roof-loads` failed 6 of 82 checks twice (the hatch's hay round: `tap f` did not get him
    back in, and the rounds after were out of step), then passed twice. Main fails it too:
    three runs of a build of main failed 2, 0 and 6 of the same checks. Not this epic's; the
    runs differ from each other from the first shot (positions a few centimetres apart), so
    the scenario hangs on when the harness's steps land. Worth a task: the round's `tap f`
    toggles in and out of the car, so one miss puts every later round out of step.
  - **WebGL** `smoke people stealth districts`: 4 of 4, 58 to 60 fps mean.
- **Flakes met on the way**, each passed when run again: `joints` (10.2's full set), WebGL
  `smoke` (10.4b's quick set).
- **Measures fixed** (each said where it was done): `cohesion.py` counts the files split from
  `sim.rs` as `Sim`'s own (10.1a) and now sees `pub(crate)` fields (10.5e); `tests.py` counts
  the split files with their parent (10.6a).
- **Left for later, found on the way:** the 16 fields nothing reads (10.5e); the cars step's
  second, empty pass over the gone cars (10.2e); `actor`, `gesture` and `pose` still on `Human`
  (10.4); the 193 writes to the four features' own state from outside their types (10.5).
- **Studio.** Slots used: `epic10` (tests), `epic10-full` (builds and runs), `epic10-main` (the
  build of main for `border` and `roof-loads`); their `harness/out` deleted after fetching.

## Notes on merging 8.4b and epic 10 into main (2026-11-24)

- **Merge** of the branch (31 commits on `9a2e2fb`) into main at `6776255`. Two conflicts:
  `meshgen.rs` `Parts` (main's new `glass` bucket, made `pub(crate)` like the rest) and
  `story/director.rs`, where main's `Director::ready_vehicle` (the repeating JOB LOST fix) was
  added in code the branch had moved: it is now in `director/stage.rs` after `fn vehicle`, and
  `enter`'s `Verb::Ride` arm calls it; its kerb-clearing asks `sim.jobs.own_of(c.id)` where
  main read `c.own` (10.4a). Merged as they were: `render::parts_surfaces` (still in
  `render.rs`, now handing on the glass bucket), the snapshot's `car_y`, `car_tilt`, `car_wet`
  (`snapshot_json` stayed in `app.rs`), the director test, the town, world and page changes.
  `sim.rs` and `jobs.rs` had no main changes.
- **Goldens:** texture, tile and page goldens are main's, unchanged by the merge; none
  re-blessed. Core tests: 170 pass.
- **Runs** (slot `int10`): every WebGPU scenario, 107, all pass (41 to 62 fps mean; `job-moor`
  41, `job-chippy` 44, the rest 58 to 62); `border` passes, as main fixed it. Nine story
  scenarios first failed on a 404 only, all checks passing: the music their scenes now play is
  `assets/music`, which is not in the repository and was not in the slot; with it, 9 of 9.
  WebGL `smoke people stealth districts quay-edge job-lost-repeat visual-fixes phone-box`:
  8 of 8, 57 to 60 fps mean.
- **`roof-loads`** was a scenario-timing flake: `tap f` toggles in and out, and one miss (back
  in after stowing the last bale, or out at a round's end) put every later round out of step.
  The scenario now gets him back in with `mount` after a wait, waits before getting out at the
  gate, and leaves each round by the next round's `tp`. 4 of 4 runs since.

## Score log

"(this)" is the commit the row was added in (`git log -S'<chunk>' AGILE.md` finds it).

| Date | Commit | Chunk | Overall | Largest cycle | Sim outside writes | Pub fields | Contract mismatches |
|---|---|---|---|---|---|---|---|
| 2026-11-22 | 9ed1b4d | report | 4.4 | 26/27 | 649 | 69% | 2 |
| 2026-11-23 | 0c58e5e | baseline after docks | 4.2 | 28/29 | 781 | 70% | 6 |
| 2026-11-23 | (this) | 1.1 fixed step | 4.2 | 28/29 | 781 | 70% | 6 |
| 2026-11-23 | (this) | 1.2 seed | 4.1 | 28/29 | 782 | 70% | 6 |
| 2026-11-23 | (this) | 1.3 game clock | 4.1 | 28/29 | 782 | 70% | 6 |
| 2026-11-23 | (this) | 2.1 unknown commands | 4.2 | 28/29 | 782 | 70% | 4 |
| 2026-11-23 | (this) | 2.2 command list | 4.2 | 28/29 | 782 | 70% | 4 |
| 2026-11-23 | (this) | 2.3 snapshot keys | 4.2 | 28/29 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 2.4 bridge check | 4.4 | 28/29 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 3.1 math.rs | 4.4 | 28/29 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 3.2 grid.rs, sun.rs | 4.5 | 28/30 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 3.3 callers moved, shims gone | 4.7 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 1.4 flake burn-down (landed after 3.3, see Notes) | 4.8 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 4.1 keyed HUD | 4.7 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 4.2 one key table | 4.7 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.1 game re-exports | 4.7 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.2 story, jobs surface | 4.7 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.3 sim, moves, fight, boxing surface | 4.8 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.4 the rest of the surface | 4.8 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.5a pubcheck, client-unnamed items pub(crate) | 4.9 | 19/32 | 782 | 70% | 0 |
| 2026-11-23 | (this) | 5.5b fields that only showed internal types | 4.9 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 6.1 harness/docs per subsystem | 4.9 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 6.2 harness/tasks per area | 4.9 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 7.1 App::new(Caps) | 4.9 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 7.2 App::camera | 4.9 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 7.3 reference mirror and gfx contract tests | 5.0 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 8.1 tex golden hashes | 5.1 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 8.2 tile golden hashes (graph, places) | 5.1 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 8.3 director state machine | 5.1 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 8.4a roads::layout tests | 5.2 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 9.1 Feature trait, radio as the pilot (registration 8.1; code only 6.9) | 5.2 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 9.2 fists onto the registry (code only 6.8) | 5.2 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 9.3 gang onto the registry (code only 6.8) | 5.2 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 9.4 prejudice onto the registry (code only 6.6) | 5.1 | 19/32 | 782 | 68% | 0 |
| 2026-11-23 | (this) | 9.5 jobs onto the registry (code only 6.6) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.6 stealth onto the registry (code only 6.6) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.7 moves onto the registry (code only 6.6) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.8 story onto the registry (code only 6.6) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.9 hw.panel (code only 6.2) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.10a app tests to app/tests.rs | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.10b shell commands to app/commands.rs | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | 9.10c harness cameras to app/photo.rs (app.rs 452 lines; registration 7.8, code only 6.2) | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | epic 9 checkpoint: stealth scenario places the player first; run notes | 5.1 | 19/32 | 772 | 68% | 0 |
| 2026-11-23 | (this) | merged into main (skeleton v2, story places, beats 7-12, roof loads) | 5.3 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 8.4b ragdoll settling tests, skeleton v2 (untested code 18%; holds on 8.4b and epic 10 lifted) | 5.4 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1a cohesion.py counts the files split from sim.rs as Sim's own (old count 772 too) | 5.4 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1b sim/cars.rs (sim.rs 3917 -> 2984 lines) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1c sim/people.rs (sim.rs 2162 lines) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1d sim/police.rs (sim.rs 1865 lines) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1e sim/hazards.rs (sim.rs 1200 lines; 10 files over 1000 code lines, 42% of code) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.1f sim/camera.rs; 10.1 done (sim.rs 1129 lines, 519 of them tests) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2a render/people.rs (render.rs 3192 -> 2225 lines) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2b render/cars.rs (render.rs 1774 lines) | 5.5 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2c render/traps.rs (render.rs 1512 lines; 9 files over 1000 code lines, 36%) | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2d render/far.rs (render.rs 1409 lines) | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2e Render::sync broken into eleven steps (35 lines; largest step sync_cars 151) | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2f roof_light, beam_lights out of the cars step | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2g render/lights.rs | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.2h the steps to render/cars.rs and render/people.rs; 10.2 done (render.rs 1084 lines; 9 files over 1000 code lines, 36%) | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.3a jobs/catalog.rs, jobs/run.rs (jobs.rs 1380 lines; 8 files over 1000 code lines, 31%); 10.2 full set | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.3b story/director/{stage,cut,camera}.rs; 10.3 done (7 files over 1000 code lines, 26%) | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.4a Car::own to Jobs::own | 5.6 | 21/35 | 772 | 67% | 0 |
| 2026-11-23 | (this) | 10.4b Car::gang to Gang::motors | 5.6 | 21/35 | 771 | 67% | 0 |
| 2026-11-23 | (this) | 10.4c Human::stay to crowd::Crowd (with the blocks and timer) | 5.6 | 21/35 | 771 | 67% | 0 |
| 2026-11-23 | (this) | 10.4d Human::perf to gesture::Acting | 5.6 | 21/35 | 771 | 67% | 0 |
| 2026-11-23 | (this) | 10.4e Human::fight to Boxing::fighters | 5.6 | 21/35 | 762 | 67% | 0 |
| 2026-11-23 | (this) | 10.4f Human::signal to Gang, Human::guard to Stealth; 10.4 done | 5.7 | 21/35 | 761 | 67% | 0 |
| 2026-11-23 | (this) | 10.5a the gang owns its behaviour (impl Gang); 10.4 full set | 5.7 | 21/35 | 723 | 67% | 0 |
| 2026-11-23 | (this) | 10.5b the warehouse owns its behaviour (impl Stealth) | 5.7 | 21/35 | 691 | 67% | 0 |
| 2026-11-23 | (this) | 10.5c the fists own their behaviour (impl Boxing) | 5.8 | 21/35 | 646 | 67% | 0 |
| 2026-11-23 | (this) | 10.5d the jobs own their behaviour (impl Jobs) | 5.8 | 21/35 | 615 | 67% | 0 |
| 2026-11-23 | (this) | 10.5e fields no client names to pub(crate); cohesion.py sees pub(crate) Sim fields | 6.1 | 21/35 | 615 | 5% | 0 |
| 2026-11-23 | (this) | 10.5 status: pub fields met, outside writes not (615) | 6.1 | 21/35 | 615 | 5% | 0 |
| 2026-11-23 | (this) | 10.6a tests.py counts the split files with their parent (untested 18%, was read as 37%) | 6.2 | 21/35 | 615 | 5% | 0 |
| 2026-11-24 | (this) | 10.6 re-measured; recommendation: systems and events not now (System list and named world changes first); final runs | 6.2 | 21/35 | 615 | 5% | 0 |
| 2026-11-24 | (this) | merged into main (glass, quay edge, JOB LOST fix, voice, patrol, Blendswap); roof-loads scenario steadied | 6.3 | 21/35 | 618 | 5% | 0 |
| 2026-11-26 | (this) | MAINTENANCE_REVIEW M14 (WebGL residue gone, tools/maint without Fyrox, contracts.py reads the page's `*.state()`) and M20 (asset freshness test) | 5.9 | 28/44 | 754 | 6% | 0 |
| 2026-11-26 | (this) | MAINTENANCE_REVIEW M5 (told golden by channel, first-difference report) and M7 (per-subsystem random streams, entity-keyed draws) | 5.9 | 28/44 | 755 | 6% | 0 |
| 2026-11-27 | (this) | MAINTENANCE_REVIEW M11 (step and pose order declared: `sim::Phase`, `render::Pass`, `feature::STEPS`/`PROMPTS`, `render::POSING`) | 6.2 | 28/44 | 755 | 6% | 0 |
| 2026-11-27 | (this) | MAINTENANCE_REVIEW M12 (upward edges cut by moves: `roads::sites`, `World::new(tile source)`, town data below it, `terrain.rs`, `feature::StoryView`; upward edges 30 -> 14) | 6.4 | 21/45 | 755 | 6% | 0 |
| 2026-11-27 | (this) | MAINTENANCE_REVIEW M19 (the map crate `chore_map` under `chore_core`: plan, terrain, roads, world, town, docks, tex, meshgen, models, gfx and their leaves; 0 edges up across it; pub fields 162 -> 364; largest crate 62k -> 32k code lines) | 6.7 | 21/47 | 755 | 14% | 0 |
| 2026-11-28 | (this) | MAINTENANCE_REVIEW 2026-11-28 re-measure after the parallel day (PF1-PF19, clock, varder, actions, blend, mounts, ride-along, scramblers, dev menu, pad, beta, pier, newbuild); tools fixed: `score.py` determinism anchor (M19 re-reads 6.73), `contracts.py` follows the page's modules, `history.py`/`layers.py` know the new files | 6.7 | 24/53 | 883 | 14% | 0 |
| 2026-11-28 | (this) | MAINTENANCE_REVIEW M21 (told goldens without a hash or a catch-all channel), M24 (`State::apply`; tests for `act`, the varder's gesture and posing), M27 (`performance/`, `building-site/` task folders), M29 (tools stop when stale; hub files per merge in place of per feature: +0.2 by the change of measure, 6.6 by the old one), M30 (`POSING`, `PROMPTS` a line an entry; `mod` lines sorted). Measured with the eggs and the farm vehicles merged into main | 6.8 | 28/56 | 905 | 14% | 0 |
| 2026-12-02 | 8b8d7d82 | M26(a) `knot.py`, a check that the knot does not grow: the first measure after the row above, on the M26 branch (the knot had grown to 30 with the dev menu, plant and site) | 6.8 | 30/59 | 936 | 14% | 2 |
| 2026-12-02 | 7f3592d2 | merged M26(a), M25 (`Sim::mount`), M28 (near-limit functions), M26(b) (the story by cues; from here `sim/cue.rs` counts as `Sim`'s own, see the notes) | 6.9 | 26/59 | 781 | 14% | 2 |
| 2026-12-02 | f65fcc6d | M33 features out of `Sim` | 6.9 | 26/59 | 730 | 13% | 2 |
| 2026-12-03 | ea1aaf22 | merged M34 (a), (b): `Sim` handed its systems; the knot 26 -> 13 | 7.2 | 13/59 | 717 | 13% | 2 |
| 2026-12-03 | 17dde4f1 | merged M34 (c1) to (e): `Sim::show`, `sim::Known`, the run record and prejudice out of `Sim` | 7.3 | 10/62 | 584 | 13% | 2 |
| 2026-12-03 | f0a2d4dd | merged M34 (f) to (g3): cues handed on; the strays, the warehouse and Mallone's lot out of `Sim` | 7.4 | 7/62 | 524 | 13% | 2 |
| 2026-12-03 | 8c60926a | merged M34 (h0) to (h3): the crowd at places, the fights, the horses, sheep and coursing out of `Sim` | 7.6 | 5/62 | 427 | 13% | 2 |
| 2026-12-03 | 064f804e | merged M34 (i): the jobs out of `Sim`; `sim` is in no cycle (the largest is now the map's, see the notes) | 7.7 | 5/62 | 384 | 13% | 2 |
| 2026-12-03 | fbaf98be | merged M34 (j), first part: people and vehicles read by question, `sim::Rig`, `sim::Mine`, the first verbs | 7.7 | 5/62 | 295 | 13% | 2 |
| 2026-12-03 | f8eb3e34 | merged M34 (j), second part: the features' own people and vehicles by `Mine`, the tow | 7.7 | 5/62 | 246 | 13% | 2 |
| 2026-12-03 | c1b150e0 | merged M34 to its end: humans, cars, him, the world and the camera private to `sim/`; the god-object route (M26 to M34) done | 7.7 | 5/62 | 166 | 13% | 2 |
| 2026-12-05 | 867a05a1 | merged horsemanship H6-H8, H10, H11 (feature merges of 12-04 and 12-05 before it held 7.7; `chore_core` 45,096 code lines, dimension 10 2.5) | 7.7 | 5/64 | 169 | 13% | 2 |
| 2026-12-05 | 5ab52abe | merged the first ten minutes (FT1-FT10): 4 mismatches, scenarios now assert `big_text`, `pad_setup`, `pad_setup_step`, `toast_last`, which no key list has | 7.5 | 5/66 | 182 | 12% | 4 |
| 2026-12-05 | 29fdb1d0 | merged trotting matches H12-H14 | 7.6 | 5/66 | 189 | 12% | 4 |
| 2026-12-06 | 0c7999c8 | merged match gestures: the last `REPORT.md` committed (`chore_core` 48,765 code lines, dimension 10 2.0) | 7.6 | 5/68 | 192 | 12% | 4 |
| 2026-12-09 | 05dbe0f8 | re-measured at main before the easter eggs (7.627 unrounded) | 7.6 | 5/68 | 192 | 12% | 4 |
| 2026-12-09 | 591726b8 | re-measured at the arcade egg's merge (7.624) | 7.6 | 5/68 | 192 | 12% | 4 |
| 2026-12-09 | 4051ea51 | re-measured at the derby's merge (7.612): `knot.py` stops on a new cycle `beasts derby eggs render site`, `layers.py` on `derby` with no layer (both being fixed); `chore_core` 50,940 code lines, past the floor: dimension 10 1.9; `Sim` 225 methods in 33 files. Main `bb3b321b` measures the same. Epic 11 planned | 7.6 | 5/69 | 192 | 12% | 4 |

Rows from 2026-12-02 on are read from the overall line of each `tools/maint/REPORT.md` committed
on main's first-parent line where a column moved (`git log -p -- tools/maint/REPORT.md`; the
M26 branch's first measure is the one row off it), and the last three re-measured on 2026-12-09
with `run_all.sh` at the commit named. The commit column names the measured commit, not
"(this)". Per dimension at `4051ea51`: deps 8.1, cohesion 4.9, API 8.9, change coupling 8.1,
client contract 9.3, complexity 5.9, tests 7.5, duplication 8.8, docs 9.2, build/parallel 1.9.

Where a column counts differently from the rows above it:

- *Largest cycle.* The same measure (the largest cycle of top-level modules, over their number),
  but up to 2026-12-03 it was the knot the simulation was in (28 of 56 on 2026-11-28); from M34
  (i) `sim` is in no cycle, and the 5 is the map's `gfx look meshgen models tex` (and from
  `4051ea51` also the posing cycle, the same size). M34 (b3) also took 4 modules out of the knot by
  counting (`bus` is `sim/bus.rs`; two test files of `sim/` counted as tests), not by a cut. The
  number of modules grew 56 -> 69 as features came in files of their own.
- *Sim outside writes.* The same script, but from M26(b) (`9b9c12f6`) `sim/cue.rs` counts as
  `Sim`'s own (part of 935 -> 781), and since M34 most of `Sim`'s fields are private to `sim/`, so
  outside `sim/` little can write them: of today's 192, 140 are in `sim/`'s other files (the
  script counts `sim/` as outside but for seven files). The script's other count, every file but
  `sim.rs` outside, reads 1,084 on 2026-11-28 (`93a57e1b`), 1,118 at the start of M26, 393 at
  the end of M34 and 420 now; 905 and 192 are not the same kind of number.
- *Pub fields* and *contract mismatches* count as before.
