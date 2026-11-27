# Maintenance review, 2026-11-26

Main at `175c09a`. Baseline: `2cd20de`, the last maintainability commit (AGILE.md's last score
row, 6.3), on 2026-11-24. Between the two, 78 merges and 206 other commits landed in about two
days: the stadium, the garden, carrying, site paving, the superstore, the allotments, falls,
gestures, strays, the townsfolk, the days, the quarry, the tellings, visemes and more.

Analysis only: nothing was refactored. The numbers come from `sh tools/maint/run_all.sh` (the
epic 0 scripts, re-run on both commits) and from three small scripts added in `tools/metrics/`
(`growth.py`, `merges.py`, `layers.py`, plus `studio_times.sh` for the build machine). Each
section names the script behind its numbers.

## In plain English (for the author)

1. The game is in decent shape, but the two-day feature burst undid about a third of what the
   maintainability epics gained. The overall score fell from 6.3 to 5.9 out of 10.
2. The core grew by 60% in two days, from 47,900 to 76,900 lines. The town code more than doubled.
3. The new features mostly used the "feature registry" the epics built, which is good. But they
   still had to edit the same handful of central files, and those files are where merges collide.
4. The worst collision point is one test: the "golden" check of everything the game tells the
   page. It was re-blessed 37 times in two days, and the file holding it clashed in 32 of 78 merges.
5. The golden checks still catch real mistakes. But right now one change anywhere flips one big
   number, so every merge re-checks everything by hand. Splitting them by subsystem would keep
   their value at a fraction of the cost.
6. Textures and models are numbered in long chains ("the next slot after the last one"). Any two
   branches that add a texture collide, and one has to be renumbered at merge time.
7. Adding a new kind of place, such as a stadium or allotments, means editing eight or more
   scattered lists. A single "place kit" table would make it one file per place.
8. The simulation's central object, `Sim`, has grown again: 52 fields and 285 methods spread
   over 23 files.
9. The test harness has seven copies of its own web server and three copies of the command
   list. The copies have already drifted apart, so some tools reject commands the game accepts.
10. A quarter of the core code (40 modules) has no unit tests of its own, up from a sixth. The
    WebGPU client has none at all.
11. Leftovers from the retired WebGL client remain: switches, fallback drawing code and comments
    that no longer apply.
12. Core tests are quick: 30 s to build and about a minute to run on the Studio. But changing
    one line of the core costs two minutes to rebuild the web client. The web build is 33.2 MB,
    built without the usual size optimiser.
13. Nothing here is urgent or broken. The risk is that each new feature costs a little more
    than the one before it.
14. The cheapest fixes, a day or two each, are: one shared command list, one shared harness
    library, goldens split by subsystem, registries with one entry per line, and clearing out
    the WebGL leftovers.
15. The bigger fixes are: textures and models looked up by name, a place kit, and an ordered
    list of simulation steps. Each should be done between feature bursts, not during one.

## Executive summary

**Overall: 5.9 / 10, down from 6.3 at the baseline** (`tools/maint/score.py`, same formulas;
4.4 at the first report). The epics' structural wins held: fixed-step tests, checked string
contracts, the keyed HUD, `pub` fields at 6%, and the feature registry, which the new features
used. What regressed is size, coupling to the same central files, cycles, and test coverage.

| Area | Grade | Trend since the freeze | Key numbers (baseline → now) |
|---|---|---|---|
| Size and complexity | C | ↓ | core `.rs` lines 47,889 → 76,857 (+60%); fns >100 lines 44 → 62; fns >50 decision points 25 → 31; files >1,000 code lines 7 → 10 |
| Module depth and encapsulation | C+ | ↓ | `Sim` fields 37 → 52, methods 220 → 285 in 18 → 23 files; outside writes to `Sim` 618 → 733 from 31 → 46 files; `pub` never used outside its file 59 → 91 |
| Layering and dependencies | C− | ↓ | largest cycle 21/35 → 26/40 components; mutual pairs 30 → 41; 30 upward edges (`layers.py`) |
| Coupling and merge friction | D+ | ↓ | hub files per feature 7.8 → 7.9 of 9; `app/tests.rs` changed on both sides of 32 of 78 merges; 176 `HOOK` comments (131) |
| Feature registry adoption | B | ↑ | 13 features registered (8); the new garden, busker, strays and carrying all use it |
| Goldens | C | ↓ | told golden re-blessed 37 times since baseline; tile-golden hashes edited in 49 commits; 81 commits say "re-blessed" |
| Unit tests | B− | ↔ | 175 → 315 tests; untested code 17% → 25% (40 modules, 13,380 lines); client 0 tests |
| Harness and tooling | C | ↓ | 155 scenarios (107); 1,322 checks (924); 3 drifting `PASS_THROUGH` copies; 7 copies of server and browser launch |
| Duplication and dead code | B | ↔ | clones 2.5% exact (3.2%); WebGL residue in `gfx::Caps`, `fx.rs`, the sky dome; tooling scores a retired client |
| Docs | B | ↔ | code references resolve 95.3% (93.2%); harness README in 15 of 78 merges, `tasks/visual.md` in 21 |
| Data vs code | C | ↔ | 20,072 float literals in function bodies against 949 named consts (21:1); place, texture, model and person catalogues in Rust literals |
| Build and assets | C | ↓ | one 52.8k-code-line crate (35.5k); wasm 33.2 MB, `wasm-opt` off (M17: 31.6 MB, `wasm-opt -O2`); clean test build 30 s |

## Top 10 risks, ranked by cost to future work

| # | Risk | Evidence | Cost if left |
|---|---|---|---|
| 1 | **Whole-game goldens on one shared RNG.** One hash covers 640 frames of everything told to the page; one `Sim::rng` stream feeds traffic, police, the crowd, strays, gangs and jobs (115 call sites). One extra draw anywhere shifts everything after it. | `core/src/app/tests.rs:317`: 37 re-blessings since baseline, and 216 comment lines of re-bless history in the test. The file had both-side changes in 32 of 78 merges (#1). Tile goldens: hashes edited in 49 commits. `fight::tests::several_men_take_turns` failed on 2 of 16 seeds after a traffic change. | Every branch pays a TOLD_DUMP diff ritual, and every merge pays it again. Re-blessing becomes reflexive, so the golden stops catching anything. |
| 2 | **Append-only numeric registries.** Texture slots chain `T_X = T_PREV + 1` (`core/src/tex.rs:1240-1319`); model files are a positional `shipped!(75; ...)` list with `M_*` offsets (`meshgen.rs:467-501`); people are index ranges (`PERSON_COUNT`, `PERSON_CAST`, `PERSON_FOLK`, `cast_person`); a person's "look" is a bit-packed `u32` (`sim/people.rs:129-176`). | tex.rs says outright: "both branches took T_CRAG + 1, and the later merged moved to the end, integration E". 20 "after every other slot / nothing renumbers" comments. The client matches on slot ids for roughness and ground flags (`webgpu/src/mats.rs:666-680`, `mirror.rs:45`, `surfaces.rs:71`). | Every asset-adding pair of branches collides on the same last line, and renumbering by hand is silent if wrong. |
| 3 | **`Sim` grows back into a god object.** | 52 fields (37), 285 methods (220) in 23 files (18); 733 outside writes from 46 files (618 from 31). `Sim::step` (`sim.rs:486`, 202 lines) and `Render::sync` (`render.rs:537`) are hand-ordered lists that every feature edits. | Each feature adds a field, a step line and a pose line in the shared files. Epic 10.6's "System list" (step 1) was never done. |
| 4 | **Place kinds are strings matched in 8+ places, and `town/graph.rs` is the hub.** | `town/graph.rs`: 3,409 lines (2,381), 89 fns, Ce 23, churn #1 (62 commits). Kind dispatch is spread over `graph::build_site` (`graph.rs:2085`), `place_far` (`:3040`), `layout::free_site`/`site_half` (`roads/layout.rs:275-283`), `plan.rs:166`, `signs.rs:139,147`, `picture.rs:204`, `crowd::place_spots` (`crowd.rs:169`) and `far::SKYLINE_KINDS`. | Every new site (stadium, allotments, superstore, camp, quarry) re-touches the same matches. No shared site kit exists, so each builder re-rolls car parks, fences and far boxes. |
| 5 | **The dependency cycle widened.** | Largest component cycle 21/35 → 26/40; mutual pairs 30 → 41. `town` now uses `crowd`, `garden`, `animals` and `bus`; `roads` and `world` use `town` (`STADIUM_HALF`, `gen_cell`). 30 upward edges (`tools/metrics/layers.py`). | Blocks the crate split (AGILE "Later"). Every change recompiles 52.8k lines as one unit. Layering rules stop meaning anything. |
| 6 | **Harness duplication with drift.** | `PASS_THROUGH` exists 3 times: `hw.mjs:81` (51 commands), `cutscenes.mjs:159` (44), `playthrough.mjs:147` (43). The last two lack `busker garden strays folkwalk sheep cap way`. 7 scripts hand-roll `http.createServer` and `chromium.launch`. `playthrough.mjs` is 1,824 lines and 131 KB with no tests. | New commands silently fail in playthroughs and cut-scene films. A fix to one runner misses six others. |
| 7 | **Test coverage is falling behind the growth.** | Untested modules 22 → 40 (13,380 code lines, 25%). New and untested: `town::stadium` (617), `town::places::allot` (695), `tex::fronts`/`allot`/`superstore`/`garage`, `story::check` (755), `story::data` (1,110), `director::sight` and `days`, `town::quarry`/`camp`/`station`/`pubs`/`sitepave`. Only whole-tile hashes cover the builders. The `webgpu/` client (4,046 lines) and `tools/maps` (841) have 0 tests. | A tile hash says "something changed", not what or whether it is wrong. That leaves the playthrough and the author's eye as the real test. |
| 8 | **Long, branchy functions keep arriving.** | 18 fns over 200 lines. New since baseline: `strays::pack_step` (384 lines, 152 decision points, nesting 10). Old and grown: `story::check::check` (430 lines, 194 decision points), `sim::moves::foot` (410), `app::commands::command` (330 lines, 41 arms), `jobs::catalog::build_job` (319, 143 literals), `render::people::pose_human` (282, 141 literals). | These are where bugs hide. Agents edit them by appending another arm. |
| 9 | **Leftovers of the retired WebGL client.** | `gfx::Caps` keeps 5 switches, with only `Caps::FULL` used outside tests (`gfx.rs:259-281`). Still present: `fx::pose_diamonds` (`fx.rs:745`), the core sky dome on `T_SKY` (`render.rs:269`), the `fx_stand_ins` field, `--client` in `hw.mjs:259`, and stale comments in `webgpu/Cargo.toml:1-3`, `webgpu/src/lib.rs:3`, `fx.rs:4`, CLAUDE.md (`executor-wasm/src`). `tools/maint/score.py` still scores a "two-client contract". | Readers maintain dead branches, and tests pin behaviour nobody ships. |
| 10 | **Build size and time.** | One crate of 52.8k code lines. The client builds with `opt-level = 3`, no LTO and `wasm-opt = false` (`webgpu/Cargo.toml`): a 33.2 MB wasm. Clean core test build 30 s; incremental after a one-line change 22 s; clean client build 180 s, incremental **118 s** (one line in `sim.rs`: `codegen-units = 1` re-optimises the whole client). | Two minutes per look in the game, for every agent for every agent. Load time on the shared Funnel link. |

## Size and growth

### Growth per module since the baseline (`tools/metrics/growth.py`)

| module | lines before | lines now | change | new files |
|---|---|---|---|---|
| core/src/town | 6,576 | 14,054 | **+114%** | 11 |
| core/src/(other top-level files) | 14,937 | 21,662 | +45% | 7 |
| core/src/story | 5,324 | 9,648 | +81% | 4 |
| core/src/sim | 5,538 | 9,271 | +67% | 5 |
| core/src/tex | 1,812 | 4,713 | **+160%** | 4 |
| core/src/render | 3,883 | 5,265 | +36% | 4 |
| core/src/roads | 5,081 | 6,259 | +23% | 1 |
| core/src/ragdoll | 384 | 944 | +146% | 1 |
| core/src/app | 1,289 | 1,768 | +37% | 0 |
| core/src/jobs | 3,065 | 3,273 | +7% | 0 |
| webgpu/src (with shaders) | 4,369 | 5,641 | +29% | 5 |
| harness/*.mjs | 1,692 | 4,586 | **+171%** | 5 |
| harness/gpu | 0 | 1,360 | new | 6 |
| harness/tasks | 1,265 | 3,421 | +170% | 4 |
| story (scene text) | 2,164 | 3,819 | +76% | 8 |
| assets (Blender scripts) | 12,990 | 16,406 | +26% | 9 |
| **core/src `.rs` total** | **47,889** | **76,857** | **+60%** | |

The core's non-test functions went from 1,502 to 2,278 (+52%). Median length is still 9 lines
and p90 is 49 (52), so most new code is small functions. The tail grew, though.

### Files over 1,500 lines (all lines, with tests where inline)

| file | lines now | at baseline |
|---|---|---|
| core/src/town/graph.rs | **3,409** | 2,381 |
| core/src/fight.rs | 2,596 | 2,191 |
| core/src/tex.rs | 2,223 | 1,812 |
| core/src/town.rs | 1,733 | 1,367 |
| core/src/meshgen.rs | 1,669 | 1,276 |
| core/src/stealth.rs | 1,616 | 1,616 |
| core/src/jobs.rs | 1,607 | 1,476 |
| core/src/story/director/tests.rs | 1,577 | 163 |
| core/src/sim.rs | 1,559 | 1,129 |
| harness/playthrough.mjs | 1,824 (131 KB) | — |
| executor-wasm/main.js | 1,478 (90 KB) | 1,129 |
| assets/person_kit.py, assets/hwm.py | 2,308, 2,303 | 2,198, 2,149 |

Code lines without tests or comments (`complexity.py`): `town/graph.rs` 2,778, `fight.rs` 1,874,
`tex.rs` 1,771, `town.rs` 1,405, `town/places.rs` 1,235, `stealth.rs` 1,228, `strays.rs` 1,207
(new), `story/director.rs` 1,159, `render/people.rs` 1,112, `story/data.rs` 1,110.

### Complexity hotspots (`complexity.py`; hand-rolled lexer, decision points = `if`/`match` arms/loops/`&&`/`||`)

| function | file:line | lines | decision pts | max nesting | literals | since baseline |
|---|---|---|---|---|---|---|
| `check` | story/check.rs:327 | 430 | 194 | 9 | 7 | grew |
| `foot` | sim/moves.rs:292 | 410 | 129 | 5 | 68 | same |
| `pack_step` | strays.rs:568 | 384 | 152 | **10** | 68 | **new** |
| `planarize` | roads/build.rs:239 | 361 | 111 | 7 | 16 | same |
| `command` | app/commands.rs:114 | 330 | 143 | 5 | 48 | grew (317) |
| `build_job` | jobs/catalog.rs:611 | 319 | 69 | 4 | 143 | grew |
| `pose_human` | render/people.rs:694 | 282 | 94 | 4 | 141 | grew |
| `car_ai` | sim/cars.rs:491 | 277 | 110 | 6 | 78 | grew (237) |
| `node_surface` | town/graph.rs:1099 | 264 | 73 | 7 | 97 | grew |
| `pose` | boxing.rs:602 | 262 | 60 | 4 | **275** | grew |
| `update_guards` | stealth.rs:949 | 251 | 87 | 7 | 32 | same |
| `scenario` | story/gen.rs:243 | 240 | 45 | 8 | 11 | grew |
| `station` | town/station.rs:141 | 233 | 26 | 4 | **342** | new file since 11-24 |
| `tick` | story/director/stage.rs:577 | 226 | 100 | 7 | 15 | grew |
| `edge_surface` | town/graph.rs:847 | 219 | 93 | 6 | 94 | grew |
| `step` | sim.rs:486 | 202 | 60 | 5 | 18 | grew |

There are 30 functions over 150 lines, 18 over 200, 7 with more than 100 decision points and 18
nested 7 or more deep. The biggest `match` statements are `tex::generate` (43 arms),
`app::commands::command` (41), `tex::tile_m` (34), `story::data::parse_scene` (25),
`town::dress::front_light` (25) and `story::director::apply` (23).

## Module by module

### Deep, shallow, leaky (Ousterhout)

Interface = `pub` items + `pub` methods (+ `pub(crate)` where other modules use them); hidden = private items and methods, and the lines behind them (`surface.py`, `modgraph.py`).

| module | lines | interface | hides | verdict |
|---|---|---|---|---|
| `gfx` | 695 | 14 items, 21 methods; 7 contract tests | the scene diff, node ids | **Deep, narrow, stable.** The model for the rest: the client uses 11 of its types and nothing else. |
| `story::director` (+7 files) | 4,300 | 3 items, 21 methods | 30 private methods, staging, cuts, cameras, days | **Deep.** But it reaches through `Sim`'s fields (`stage.rs` 42 writes, `sight.rs` 19, `cut.rs` 14), so its depth is one-way. |
| `roads` / `Net` | 6,259 | 13 items, 57 methods; Ca 44 | graph building, planarising, ground | **Deep but wide.** `ekey`/`nkey`/`place_key` stopped edge numbering leaking (MAP.md "never on its number"). Keep it that way. |
| `feature` | 92 | `Feature` trait, `Cx`, `Page` | the shell's dispatch | **Deep and right-sized.** 13 implementors; see "Registry adoption". |
| `Sim` (sim + 22 files of `impl Sim`) | 9,271 in `sim/` + the impls | 52 `pub(crate)` fields, 285 methods | little: its fields *are* its interface | **Shallow in effect: a struct of globals.** 2,512 outside reads, 733 outside writes. |
| `tex` | 4,713 | 29 `pub` + 71 `pub(crate)` consts, 41 methods | the pixel generators | **Leaky.** Callers and the client must know slot numbering (`T_*` chain); `T_PROPS = T_PEOPLE + meshgen::PERSON_COUNT` ties it to the model list. |
| `meshgen` | 1,669 | 19 items, 60 methods | hwm parsing, tangents | **Leaky.** `shipped!` order, `M_*` offsets, `PERSON_*`/`FOLK_*` ranges and `cast_person` arithmetic are read by `render/people.rs`, `sim/people.rs` and `crowd.rs`. |
| `js` | 328 | 18 items, 65 fns, 0 private | nothing (bindings) | Wide by nature. Fine: it is checked against main.js (`js::tests`). |
| `town` + `town/graph.rs` | 14,054 | `gen_cell`, `far_cell`, `map_json`, `skyline_cells`; `Gen` has 99 methods in 5 files | all builders | **Deep from outside, a ball inside.** `graph.rs` is Ce 23. `Gen` is one god builder that every place file extends. |
| `town/far.rs` | 88 | `far_cell`, `skyline_*` | almost nothing | **Shallow pass-through.** `far_cell` just calls `graph::far_tile`, and the real far code (`place_far`, `far_tile`, `far_roof`) lives in `graph.rs:3040`. |
| `town.rs::gen_cell` | 3 lines | | | **Pass-through** to `graph::gen_tile`. |
| `radio.rs`, `busker.rs`, `render/lights.rs`, `render/doors.rs`, `render/strays.rs`, `render/stealthgfx.rs`, `story/places.rs`, `sun.rs`, `grid.rs` | 19-129 each | 1-4 fns | little | **Shallow but harmless.** Registration adapters and leaf helpers. `grid::road_x`/`road_z` are lattice-town leftovers still used by `town::gen_beach`. |
| `crowd` | 959 | `place_spots`, `spots`, `Crowd` | spot tables per kind | **Leaky:** keyed by place-kind strings and look bits; `town` depends on it (mutual pair). |
| `render` (+12 files) | 5,265 | `Render::new`, `sync` | all posing | Deep to the app. But Ce 26: it imports 26 of 40 components, and `sync(&mut Sim)` drains `world.new_geo`, `world.dropped` and `sim.fx` (`render.rs:583,614,752`), a hidden queue protocol. |

### God modules

| module | lines (component) | Ca / Ce | responsibilities | verdict |
|---|---|---|---|---|
| `sim.rs` + `sim/` + 22 `impl Sim` files | 8,854 code | 19 / 24 | world state, step order, cars, people, police, camera, carrying, parking, moves | **God object, growing again.** The epic 10 splits moved code to files but not out of `Sim`. |
| `render.rs` + `render/` | 5,278 | 2 / 26 | posing for every entity, far, lights, effects, telly, strays, doors | **Fan-out god.** The file itself is fine (1,434 lines after epic 10). The coupling is in `Render::sync` and `render/people.rs` (1,450 lines, 20 `HOOK` comments). |
| `app.rs` + `app/` | 1,768 | 0 / 18 | frame, snapshot, HUD, commands, photo | **Healthy shell** (508 lines). `app/commands.rs::command` (41 arms) and `app/tests.rs` (the golden) are the friction. |
| `town.rs` + `town/graph.rs` | 12,910 | 7 / 13 | tiles, roads' surfaces, junctions, sites, far, bridges, viaducts, fields | **God file: `graph.rs`.** 89 fns in 18 components by call clusters: it is several modules sharing one file. |
| `story/director` | 4,300 + 1,577 tests | 10 / 9 | scene state machine, staging, cuts, cameras, days, sight | **Acceptable.** Split well in 10.3. Its writes into `Sim` are the issue (risk 3). |

### Layering (intended, with the edges that break it)

Layers, lowest first (`tools/metrics/layers.py`; a module may use its own layer and those below):

```mermaid
flowchart TB
  L7["7 app shell<br/>app, app/commands, app/photo"]
  L6["6 posing<br/>render/*, beasts"]
  L5["5 shell registry<br/>feature"]
  L4["4 story<br/>story/*, director"]
  L3["3 simulation<br/>sim/*, fight, boxing, gang, stealth, strays, garden, busker,<br/>radio, jobs, crowd, animals, bus, driven, gesture, ragdoll, fx, record"]
  L2["2 town builders<br/>town/*, docks"]
  L1["1 data and geometry<br/>plan, roads/*, world, tex/*, meshgen, models, gfx, face, weather"]
  L0["0 leaf<br/>math, grid, sun, json, js"]
  L7 --> L6 --> L5 --> L4 --> L3 --> L2 --> L1 --> L0
  L1 -. "world→town (gen_cell, surface_y_graph)<br/>roads→town (STADIUM_HALF)" .-> L2
  L2 -. "town→crowd, garden, animals, bus" .-> L3
  L3 -. "sim, fight, gang, jobs, stealth, strays,<br/>garden, busker, radio, record, prejudice→story (Director)" .-> L4
  L3 -. "11 features→feature (impl Feature in own file)" .-> L5
  CL["webgpu client<br/>uses app, gfx, tex (29 T_*), meshgen (8), sun, fx, js, math"] --> L7
  PG["page: main.js (1,478 lines)<br/>js.rs bridge, 29 hw.* fns, KEYS table"] <--> L0
```

There are 30 upward edges in 270. They fall into three kinds:

- **Plugin edges** (layer 3 → `feature`): intended, since each feature registers itself from its
  own file. Harmless once `Feature` is treated as a layer-3 interface. Move the trait down beside
  `Sim` (or give `Cx` a narrower story handle) and they stop counting.
- **Story edges** (layer 3 → `story`): features read and write `Director` through `Cx`, and `Sim`
  holds `StoryHold`. This is a cycle with story → sim (16 items). It is the real one to cut: give
  the story a narrow `StoryView` that features read, and have the story write to features through
  named methods.
- **Map edges** (layers 1 and 2 → 2 and 3): `world` → `town`, `roads` → `town` (`STADIUM_HALF`), and
  `town` → `crowd`/`garden`/`animals`/`bus`. These are new or widened since the baseline: the
  stadium, the beer garden and the strays all reached sideways. AGILE "Later" already names
  "invert world → town".

**"A change to how something moves goes in core, lighting in webgpu"**: mostly respected. The
client has no gameplay. It knows `tex::T_*` ids to choose roughness and to classify ground
(`mats.rs:666-680`, `mirror.rs:45`, `surfaces.rs:71`, `grass.rs:69`): surface *data* kept in the
client, keyed by core numbering. A new ground texture needs edits on both sides.
`core/src/tex.rs` decides per-surface traits in some places and the client in others. Put a
`SurfaceTraits` table in core (roughness, ground, grass, receives shadow) and keep only the
shading in the client.

### Feature registry adoption (epic 9)

| feature (new since baseline) | registered in `feature::all` | still wired into |
|---|---|---|
| garden (beer garden, screens) | yes (`garden.rs:274`) | `Sim` field, `town.rs` (5), `town/graph.rs` (11), `crowd.rs` (10), `render.rs` |
| busker | yes (`busker.rs:50`) | `crowd.rs` (7), `render/people.rs` (4), `meshgen` (FOLK index), main.js audio |
| strays | yes (`strays.rs:1390`) | `Sim` field + 25 `impl Sim` methods, `render.rs` (`self.strays.sync`), `tex.rs` (3 coat slots) |
| carrying (prams, gear) | yes (`sim/carry.rs:602`) | `Sim::step` (`separate_gear`, `gear_vs_things`), `render/people.rs` (10), `crowd.rs`, `town/graph.rs` |
| townsfolk | no (not a feature: looks) | `meshgen` ranges, `sim/people.rs` look bits, `render/people.rs`, `crowd.rs`, `tex.rs` |
| stadium, allotments, superstore, site paving, quarry | n/a (map) | `town/graph.rs` matches, `tex.rs` chain, `layout.rs`, `crowd.rs`, `far.rs` |

So the registry works for what it covers: commands, snapshot, HUD and panels. The new commands
(`busker`, `garden`, `strays`, `folkwalk`) went through it, and `App::command` did not grow by
those. The shell's generic commands did grow feature-specific sub-cases, though: `place strays`
(`app/commands.rs:274`) and `watch busker`/the strays (`:310`, `:343`). What the registry does
not cover is where the merges still collide:

- the `Sim` field;
- the step order (`Sim::step`);
- the pose step (`Render::sync`);
- the asset slots (`T_*`, `shipped!`);
- the place-kind matches;
- the hand-written `PASS_THROUGH`.

`feature::all()` is itself a single 468-character line, so any two features added in parallel
conflict on it.

## Coupling and merge friction (`tools/metrics/merges.py`, 78 merges since baseline)

| file | branches that changed it | both sides changed (conflict risk) | what forces the edit |
|---|---|---|---|
| core/src/app/tests.rs | 49 | **32** | the told golden constant and its comment chronicle |
| harness/tasks/visual.md | 28 | 21 | one task file per area, many agents per area |
| core/src/town/graph.rs | 41 | 20 | place-kind matches, tile surfaces, far stand-ins |
| core/src/town.rs | 36 | 18 | `Gen` builders, `BLENDSWAP_*` switches |
| core/src/town/places/tests.rs | 35 | 18 | tile golden table |
| core/src/render.rs | 34 | 17 | `Render::sync` order, `Render::new` |
| core/src/story/director{,/tests}.rs | 29 / 29 | 16 / 16 | scene verbs, director tests |
| core/src/sim.rs | 33 | 15 | `Sim` fields, `Sim::step` |
| harness/README.md | 33 | 15 | command and field tables |
| core/src/town/graph/tests.rs | 31 | 15 | tile golden table |
| docs/STORY_PIPELINE.md | 28 | 15 | one doc for every scene feature |
| core/src/tex.rs | 30 | 14 | `T_*` chain, `generate` match |
| core/src/meshgen.rs | 34 | 13 | `shipped!` list, `M_*`, `PERSON_*` |
| core/src/app.rs | 31 | 13 | `SNAPSHOT_KEYS`, frame order |
| executor-wasm/main.js | 25 | 11 | page audio per feature (radio, busker, garden, score) |
| core/src/render/people.rs | 23 | 10 | `pose_human`, looks, 20 `HOOK` comments |
| harness/hw.mjs | 22 | 8 | `PASS_THROUGH` (one line) |

("Branches" counts integration merges too, so a branch can be counted twice. The "both sides"
column is the one to read.)

**Central registries that force every feature onto the same lines, and the pattern to replace each:**

| registry | today | proposed pattern |
|---|---|---|
| `feature::all()` | one long `vec![...]` line | one entry per line, kept sorted by name (`rustfmt` already allows this). Later, a `build.rs` that lists `core/src/features/*.rs`. |
| `PASS_THROUGH` ×3 | hand copies | the page reports `App::commands()` (`hw.commands()`) and every runner asks it. No JS list at all. |
| `T_*` texture slots | `T_X = T_PREV + 1` chain, comments about renumbering | a name-keyed table: `const TEXTURES: &[TexDef] = &[TexDef { name: "allot", gen: .., traits: .. }, ...]`, sorted by name, with ids assigned by position at compile time. Callers use `tex::id!("allot")` or a generated `T_ALLOT`. Merges then insert at different lines, and nothing depends on order. |
| `shipped!` model list | positional, `M_*` offsets | the same: models by name (`model!("person_goth")`), list sorted, offsets gone. `PERSON_*`/`FOLK_*` ranges become a `Look` enum and a person catalogue (model, atlas, height, women flag, hunch). |
| place kinds | string `match` in 8+ files | `PlaceKind` table, one file per kind under `town/places/` (builder, far stand-in, site half, square-to-map, sign name, map colour, crowd spots, skyline flag). |
| `Sim::step`, `Render::sync` | hand-ordered calls | `System` list with declared order (AGILE 10.6 step 1). Each feature adds one line in its own file (registration) and a named slot in an `enum Phase`. |
| told golden | one hash, one constant, comment chronicle | one hash per channel group, each in its own small file (see "Goldens"). The chronicle goes in commit messages. |
| harness/tasks/*.md, README tables | one file per area | split by task or subsystem (done for `harness/docs/` in epic 6; `tasks/visual.md` 517 lines, `playthrough.md` 856 lines need the same). |

## The golden tests

| golden | what it pins | value | cost since baseline |
|---|---|---|---|
| told stream (`app/tests.rs:317`) | everything sent to the page over 640 fixed-step frames of a script touching every feature: snapshot without fps, HUD, panels, audio, toasts, saves, the story's page | High in a refactor: proved epics 9 and 10 changed nothing. It still catches unintended spill, e.g. kerb-car draws moving traffic, or plot renumbering moving job cones (`plot_key`). | **37 re-blessings, 216 comment lines of history.** In 32 of 78 merges both sides changed it. Each needs `TOLD_DUMP` on both sides and a by-hand diff. |
| tile hashes (`town/graph/tests.rs:232`, `town/places/tests.rs:120`) | 20 + landmark tiles, near and far, one hash each | Caught placement instability (`placement_is_stable_under_a_far_road`) and site paving over roads. | Hashes edited in 49 commits; 13 + 20 "Re-blessed" paragraphs. |
| texture hashes (`tex.rs`, `tex/allot.rs`) | generated pixel buffers by slot | Cheap. Catches generator drift. | Edited in 16 commits, mostly from slot renumbering, not pixel changes. |

**Too broad?** Yes, for the told stream and the tiles. They are characterisation tests from a
refactor (epic 8), and they are still used as such during feature work, where change is the
point. Three reasons they flip so often:

1. **One RNG.** A feature that draws one more number changes every later draw: traffic, people,
   police. Most re-bless notes say "the traffic drawn after that differs".
2. **One hash.** A change in the garden's snapshot field and a change in police routing look the
   same, and the dump comparison to tell them apart is manual.
3. **One file.** Every branch edits the same constant, so the merge itself conflicts even when
   both changes are fine.

**Narrowing proposals** (tasks M4-M7):

- **Per-channel told goldens.** Hash per group:
  - each feature's `snapshot_keys`;
  - the shell's own snapshot fields, grouped (player, cars, humans, camera);
  - the HUD;
  - each panel;
  - audio;
  - the story page.

  Each group gets its own constant in its own file (`core/src/app/golden/<group>.rs`, one line
  each). On a mismatch, the test prints the first differing frame and field (keep a compact
  golden dump in-repo, or regenerate the base by `git stash`-free worktree in the test helper),
  so no manual `TOLD_DUMP` is needed.
- **Per-subsystem RNG streams** (`Rng` keyed by subsystem and entity, like `Net::ekey` for
  placement). A garden change can then no longer move the traffic.
- **Tile goldens by layer:** ground, carriageway, pavements, plots, each site by kind,
  furniture, far. Each tile keeps a few hashes, and a re-bless names the layer that moved.
- **Invariant tests in place of hashes** where the property is known: nothing on a road, all
  sites inside their tile, no paving under tarmac. Several exist already; keep adding them for
  each new builder, so the hash is a backstop, not the test.
- **Move the provenance comments to commit messages.** The test keeps one line: what it pins and
  how to re-bless.

## Tests and tooling

**Core unit tests.**

- 315 `#[test]` (175 at baseline), 15 ignored (pictures and reports).
- 54% build the whole game (`Sim`, `App`, `Render` or `World`): end-to-end in process.
- Run time on the Studio: 58 s (59 s wall) (300 passed, 15 ignored, 0 failed).

**Untested** (no tests of their own; some are covered by a parent's or by tile hashes):

- `story::data` (1,110 code lines), `story::check` (755), `story::gen` (475),
  `story::director::sight` (501) and `days` (305);
- `tex::fronts` (920), `tex::allot`, `tex::superstore`, `tex::garage`;
- `town::places::allot` (695), `town::stadium` (617), `town::docks` (486), `town::quarry`,
  `town::station`, `town::camp`, `town::gatehouse`, `town::pubs`, `town::sitepave`;
- `roads::patterns` (576), `roads::build` (557);
- `beasts` (612), `app::commands` (418), `sim::graph` (366);
- the WebGPU client (4,046 lines, 0 tests) and `tools/maps` (841, 0 tests).

**Harness:**

- 155 scenarios (107). 34 assert nothing (screenshots only: the patrols, the looks).
- 1,322 `expect`/`until` checks (924).
- Contract checks: 51 commands match across `App::command`, `hw.mjs` `PASS_THROUGH` and the
  README.
- `tools/maint/contracts.py` reports 7 snapshot mismatches (`busker_*`, `garden_*`, `score_*`,
  `hud_overlap`). These are the checker's fault: the page now adds `busker.state()`,
  `garden.state()` and `media.state()` (`main.js:578`), and the checker only knows `radio_*`.
  The tools need the same upkeep as the code.

| harness script | lines | bytes | own server / browser | own `PASS_THROUGH` | tests |
|---|---|---|---|---|---|
| hw.mjs | 298 | 18 KB | yes | 51 | via scenarios |
| playthrough.mjs | 1,824 | 131 KB | yes | 43 (stale) | none |
| mouth.mjs | 733 | 55 KB | yes | — | none |
| cutscenes.mjs | 643 | 40 KB | yes | 44 (stale) | none |
| patrol.mjs | 487 | 36 KB | yes | — | none |
| gpu/gpuprobe.mjs | 362 | | yes | — | none |
| load.mjs, title.mjs | 61, 108 | | yes | — | none |
| story.mjs | 155 | 8 KB | no (drives others) | — | — |

Clones between them (`dup.py`): cutscenes~playthrough 31 windows, cutscenes~mouth 27,
mouth~playthrough 20, hw~playthrough 16.

**Flaky scenarios.** Fixed-step stepping (epic 1) removed the frame-rate class of flake. What is
left is seed and order sensitivity:

- story-05's fight;
- `fight::tests::several_men_take_turns`, which failed on 2 of 16 seeds after a traffic change
  and was fixed by measuring over 3 s;
- `roof-loads`, a `tap f` toggle;
- frame-rate floors (docks, photo-mats) when the Studio is loaded. The load average was 8 during
  this review.

Nothing records flake rates. Per-subsystem RNG (M7) and a nightly 10× run of the story
scenarios, with a tally like AGILE 1.4's `tally.sh`, would make flakes visible instead of
anecdotal. Frame-rate assertions should not gate merges when runs share the Studio.

## Duplication and dead code

- **Site builders without a kit.** Each of `town/stadium.rs` (car park via `stadium::car_park`),
  `town/superstore.rs`, `town/pubs.rs` (beer garden, car park), `town/places.rs` and
  `town/camp.rs` lays its own car park, perimeter railing, fascia and far boxes from raw
  literals. The magic literals per 100 lines are 111 in stadium, 116 in superstore, 132 in pubs,
  153 in camp and 170 in places.rs; `station()` alone has 342 literals. A site kit would cover:
  - `car_park(frame, rect, bays)`;
  - `perimeter(frame, rect, Fence)`;
  - `fascia(frame, name, side)`;
  - `far_boxes(&[..])`;
  - `paved(rect)`.

  It would shorten each builder and keep car parks and fences alike across the town.
- **Rust clones are low:** 2.5% exact, 4.1% renamed. They are mostly in Blender scripts
  (`person_kit.py`~`player.py` 99 windows) and the harness (above). `gang.rs`~`sim/police.rs`~
  `prejudice.rs` share pursuit code (7-9 windows).
- **`pub` items named nowhere outside their file:** 91 (59), e.g. `story::gen` (10),
  `roads::ground` (7), `fight` (6), `meshgen` (6), `strays` (5). Run `pubcheck.py` and lower
  them.
- **WebGL residue** (risk 9): `gfx::Caps` non-`FULL` paths, `fx::pose_diamonds` and
  `Effects::stand_ins`, the `T_SKY` dome, `fx_stand_ins`, `--client`. Stale comments sit in
  `webgpu/Cargo.toml`, `webgpu/src/lib.rs:3`, `fx.rs:1-4`, `fx.rs:895` and CLAUDE.md
  (`executor-wasm/src`). `tools/maint/score.py` dimension 5 and `history.py` still count Fyrox.
  AGILE.md, `harness/tasks/*.md` and `harness/gpu/prose.mjs` mention WebGL 24, 17+13+13 and 28
  times; that is history, and fine where marked as such.
- **Stale docs:** about 95% of the code references in docs resolve (284/306 paths). The misses
  are relative `story/*.rs` paths in `docs/STORY_PIPELINE.md` (they mean `core/src/story/`) and
  `executor-wasm/src` in CLAUDE.md. MAP.md is accurate and is the best doc in the repo.

## Data vs code

| content | where it lives now | size | candidate for data? |
|---|---|---|---|
| road network, heights, land use, names, hill profile | `core/map/*.txt` | 1,440 lines | already data (exemplary: `network.txt` errors carry file:line) |
| scenes, cast, words, rules, music | `story/*.txt`, `story/scenes/` | 3,819 lines | already data (best-isolated contract) |
| place kinds: site size, square-to-map, sign name, colour, skyline, crowd spots | Rust `match` in 8+ files | — | **yes:** a `PlaceKind` table (code for builders, data for the rest) |
| texture catalogue: slot, generator, roughness, ground/grass flags, photo set | `tex.rs` consts + `webgpu/mats.rs` match | 71 `T_*` | **yes:** one table in core, name-keyed |
| model and person catalogue: file, atlas, height, women, hunch, walkers | `meshgen.rs` consts, `render/people.rs` | 75 models | **yes:** `assets/models.txt` or a Rust table by name |
| crowd spots per place (market stalls, turnstiles, drinkers) | `crowd::place_spots` (158 lines, 178 literals) | | **yes:** per-kind spot lists in data, picked by hash |
| job catalogue | `jobs/catalog.rs::build_job` (319 lines, 143 literals) | 974 lines | partly: names, pay, places as data; the logic stays |
| townsfolk mix per district pattern | `sim/people.rs:170-176` | | yes, a small table |
| building geometry (station, stadium, camp) | Rust literals | 300-700 lines each | no; code is the right medium. Use named dimensions and the site kit instead. |
| fight and pose tuning | `boxing::pose` (275 literals), `fight.rs` | | named `Tune` structs (AGILE "Later"), not files |

Overall there are 20,072 float literals in function bodies against 949 named consts (21:1, 24:1
at baseline). The ratio improved only because files grew faster than literals.

## Build and assets

| measure | value | note |
|---|---|---|
| core crate | 52,807 code lines, 1 compilation unit | 35,458 at baseline |
| clean `cargo test -p chore_core --release --no-run` (Studio) | 30 s | load average 10.8 at the time |
| test run | 58 s (59 s wall) | |
| incremental test build after a one-line change to `sim.rs` | 22 s | |
| clean client build (`hw.mjs build --no-test`) | 180 s | Bevy dominates the clean build |
| incremental client build after a one-line change to `sim.rs` | **118 s** | `codegen-units = 1` and one core crate: any core edit re-codegens everything (M17: 112 s; 13 s in the `iterate` profile) |
| wasm | 33.2 MB | `opt-level = 3`, `codegen-units = 1`, `strip`, no LTO, `wasm-opt = false` (bulk memory); M17: 31.6 MB with `wasm-opt -O2` |
| shipped assets | game/assets 156 MB, game/assets-webgpu 183 MB | |
| `include_bytes!`/`include_str!` | 63 (12 into `game/assets`, 27 into `story/`) | story text compiled in; models only natively (`embed-models`) |

**Asset pipeline:**

```
assets/*.py (Blender, 23 scripts, 15k lines)
  → game/assets/*.hwm + *.png
  → tools/maps → game/assets-webgpu/ (KTX2 BC/ASTC, normal/rough, compressed meshes)
```

The fragile steps:

1. `tools/maps` must be re-run by hand after a bake (CLAUDE.md says so; nothing checks it).
2. A new model must be appended to `shipped!` in the right place, with its `T_*` slot and the
   `M_*` and `PERSON_*` constants.
3. Bakes run on the Studio through `remote.sh blender`, with a Blender bridge port per slot.
4. `tools/maps` has no tests.

A check that every `MODEL_FILES` entry has a KTX2 set newer than its PNG would catch step 1.
Name-keyed catalogues (M8) remove step 2.

## Prioritised tasks

Style as in `harness/tasks/`. **QW** = quick win (S, low risk, no golden change). Order is by
value per effort; dependencies are noted.

- [x] **M1 One command list for every runner.** *QW*
  - Problem: `PASS_THROUGH` is in three files and two have drifted (missing `busker garden
    strays folkwalk sheep cap way`).
  - Evidence: `harness/hw.mjs:81`, `cutscenes.mjs:159`, `playthrough.mjs:147`.
  - Change: the page exposes `hw.commands()` from `App::commands()`; runners treat any op in
    it as pass-through. Delete the three lists; `contracts.py` checks `App::commands` against
    the README only.
  - Size S. Risk low. Unlocks: new commands work in films and playthroughs at once; one fewer
    merge line.
  - Verify: `smoke`, `story.mjs` one scene, `cutscenes.mjs` one cut; goldens unchanged.
- [x] **M2 One harness runtime library.**
  - Problem: 7 scripts each hand-roll the static server, Chromium launch, step parsing and
    snapshot polling.
  - Evidence: `http.createServer`/`chromium.launch` in hw, playthrough, cutscenes, mouth,
    patrol, load and gpuprobe. `dup.py` clone pairs are listed above.
  - Change: `harness/lib/{serve,browser,steps,snap}.mjs`; each runner imports them.
    `playthrough.mjs` (1,824 lines) splits into play, analyse and report.
  - Size M. Risk low-medium (the runners are the test bed). Depends on M1.
  - Unlocks: fixes land once; scripts shrink by about 30%.
  - Verify: the same scenarios produce the same `report.json` checks; a `playthrough` of 01-out
    gives the same findings.
  - Done: `harness/lib/` has `serve.mjs`, `browser.mjs`, `steps.mjs`, `snap.mjs` and `args.mjs`
    (options, with `--client webgpu` kept as a no-op; any other client stops the run). hw,
    playthrough, cutscenes, mouth, patrol, load and gpuprobe all use it: there is now one
    `http.createServer` and one `chromium.launch`. `playthrough.mjs` is the command line (151
    lines). Its parts are in `harness/playthrough/`: `script.mjs`, `play.mjs`, `page.mjs`,
    `route.mjs`, `film.mjs`, `analyse.mjs` and `report.mjs`. `--client` is no longer read by
    playthrough, cutscenes, mouth, patrol or load. mouth.mjs's own 42-command list is gone; it
    uses `hwTest.commands()` too. Line counts: the seven scripts had 4,750 lines (playthrough
    2,158, hw 302, cutscenes 643, mouth 733, patrol 487, load 61, gpuprobe 366). Now they have
    2,415 lines (playthrough 151, hw 194, cutscenes 556, mouth 664, patrol 465, load 43, gpuprobe
    342), plus 1,994 in `playthrough/` and 244 in `lib/`, 4,653 in all. Most of playthrough is
    its own logic, so the total shrank 2%, not 30%; the duplicated code is gone. Checked on the
    Studio: `people`, `boxing`, `clocks`, `story-02-the-green` and `days` give the same checks,
    pass or fail, as main. The only values that differ are `fps` and `onlookers`, and those vary
    between runs on main too. A continuous playthrough from 01 to 02 gives the same four findings
    as main. Re-analysing main's log with the new modules gives identical `findings.json`, apart
    from the code pointers, which now name the new files. Every scene's steps and every days
    block's steps parse the same as before (164 comparisons). `cutscenes.mjs 02-the-green`,
    `patrol.mjs --limit 3`, `load.mjs --runs 1` (the same bytes as main's), `mouth.mjs
    02-the-green`, a gpuprobe spot and `node harness/story.mjs run 02-the-green` all ran.
- [x] **M3 Registries one entry per line, sorted.** *QW*
  - Problem: `feature::all()` is one 468-character line; `PASS_THROUGH` one line; `shipped!`
    groups by era.
  - Change: one entry per line, sorted where order does not matter (`feature::all` order is
    asked "in order" by the shell: check `App::new`'s assert, and make the order explicit where
    it matters).
  - Size S. Risk very low.
  - Unlocks: parallel features touch different lines.
  - Verify: core tests; told golden unchanged (the order of features in `all()` must not change
    unless the golden says so).
- [x] **M4 Take the golden chronicles out of the code.** *QW*
  - Problem: 216 comment lines of re-bless history in `app/tests.rs:318-533`, and 13 + 20
    "Re-blessed" paragraphs in the tile tests. Each merge conflicts on prose.
  - Change: keep a three-line doc comment (what it pins, how to re-bless); the history lives in
    commit messages (already written there). Add a CLAUDE.md line: "explain a re-bless in the
    commit, not the test".
  - Size S. Risk none.
  - Unlocks: halves `app/tests.rs` merge conflicts.
  - Verify: tests unchanged.
  - Done: the told stream, both tile tables and the texture table keep a short doc comment (what
    it pins, how to re-bless); 604 comment lines out, no golden value changed. The 37 notes no
    commit message carried are kept, frozen, in `docs/GOLDEN_HISTORY.md`; CLAUDE.md says to
    explain a re-bless in the commit.
- [x] **M5 Told golden by channel, with an automatic first-difference report.**
  - Problem: one hash over everything; re-blessed 37 times in two days; diffing is manual.
  - Change: hash per group (each feature's `snapshot_keys`, shell snapshot groups, HUD, each
    panel, audio, story page), one constant per group in its own file. On mismatch, print the
    first frame and field that differ against a compact dump stored beside it.
  - Size M. Risk low (a re-bless once, when introduced).
  - Unlocks: a garden change re-blesses only the garden's line; reviews see what moved.
  - Verify: the old single hash still computable and unchanged at introduction.
  - Done: 33 channels (each feature's fields, nine shell groups, the HUD, each panel, audio,
    the story's page, the rest of the page), one file each in `core/src/app/golden/<channel>.told`:
    the hash, then a dump of each field's changes (69 KB in all). A mismatch names each
    channel's first differing frame and field, was and now; `TOLD_BLESS=1` rewrites the files.
    The single hash held at introduction and was retired in the next commit.
- [x] **M6 Tile goldens by layer, plus invariants for new builders.**
  - Problem: one hash per tile; 49 commits edited hashes.
  - Change: hash ground, carriageway, pavements, plots, sites (per kind), furniture and far
    separately. Report changed layers. Add invariant tests for stadium, allotments, superstore,
    camp and station (inside their site, nothing on a road, solid where drawn).
  - Size M. Risk low.
  - Unlocks: a site change no longer re-blesses the whole tile.
  - Verify: the old per-tile hash unchanged at introduction.
  - Done: `gen_tile` and the road builders mark the layer they draw in (`town/layers.rs`: also
    structures, front, areas, country); the tests record the marks and hash each layer's share
    of every buffer (`graph::tests::layer_hashes`). One golden entry per (tile, layer), on two
    lines so neighbouring edits merge; a mismatch names the changed layers by tile. The first
    commit asserted the instrumented build still hashed to every old near and far value; the
    old tables are retired. Textures enter by name (`Hash::tex`, `by_name`), since M8.
    Invariants in `town/graph/invariants.rs`, each checked to fail on a broken
    builder. They found one real gap: Beck Lane Ground's stair cores stand 1.2 m out of the
    back-wall collider (the football test allows 1.3 m for now).
- [x] **M7 Per-subsystem random streams.**
  - Problem: one `Sim::rng` (115 call sites); one extra draw shifts every later system.
  - Change: `Rngs { traffic, peds, police, crowd, strays, gang, jobs, fx }`, each seeded from
    `seed` and its name; entity-keyed draws (`hash(id, frame, salt)`) where order is incidental.
  - Size M. Risk medium: one deliberate re-bless and scenario re-tune (behaviour changes).
    Do it right after M5 so the re-bless is per-channel.
  - Unlocks: goldens stable across unrelated features; fewer seed-sensitive tests.
  - Verify: `the_same_seed_gives_the_same_game`, `fixed_step_runs_the_same...`; full scenario
    set; the told golden re-blessed once in its own commit.
  - Done: `sim::Rngs` (`sim/rngs.rs`): traffic, parked, peds, police, crowd, gang, fight,
    animals, bus, fx, each `Rng::named(seed, name)`; the strays' stream seeded from the game's
    seed too. Entity-keyed draws (`Rngs::key(id, time, salt)`) for a person's looks and gait
    when made, walkers' next targets and turns, officers' turns and shot intervals, a car's
    back-off side. Jobs draw nothing from the sim's dice, so they have no stream. The told
    golden re-blessed once (23 of 33 channels; the commit says why each); one unit test re-tuned
    (the pram crowd's seeds).
- [x] **M8 Textures and models by name; surface traits in core.**
  - Problem: the `T_*` chain and the `shipped!` order force renumbering at merges. The client
    keeps per-slot material data.
  - Evidence: `tex.rs:1240-1319`, the "integration E" note, `meshgen.rs:467-501`,
    `webgpu/src/mats.rs:666-680`, `mirror.rs:45`, `surfaces.rs:71`.
  - Change: one sorted `TexDef` table (name, generator or shipped file, `SurfaceTraits`); ids by
    position; `T_*` generated (macro) from it. Models the same. The client reads
    `tex::traits(id)`.
  - Size L. Risk medium: tex goldens re-keyed by name; the client's material setup changes,
    so judge `materials` and `photo-mats` by eye.
  - Unlocks: adding a texture or a model is one line in a sorted list plus its generator.
  - Verify: tex goldens equal by name; `materials`, `photo-mats` and `smoke` look the same.
  - Done 2026-11-26: `tex.rs`'s `textures!` (one line a texture: name, `T_*` constant, `Gen` /
    `File` / `photo!`, `SurfaceTraits`) and `meshgen.rs`'s `shipped!` (one line a model, its
    atlas the texture of its name) are sorted by name and checked so at compile time; ids are
    places in the merged list, held by name (`tex::id`, `find`, `name`; `model_id`). Persons and
    props by file (`PERSON_FILES`, `PROP_FILES`); `T_RESERVED_21`, the sky and every range
    (`T_CARS`, `T_PEOPLE`, `T_PROPS`, `T_BLENDSWAP`, `T_CAST_MORE`, `T_FOLK`, `T_HORSE_MORE`,
    `M_*` offsets) gone. The client's per-slot tables (roughness, ground, country, flat for
    shadows, grass) read `tex::traits`; `gfx r<name>`. Tile layer hashes (near and far) take texture
    names, and hash a layer's textures in order of name; tex goldens keyed by name, unchanged, 8 untested surfaces added; told unchanged.
- [x] **M9 A `Look` type and a person catalogue.**
  - Problem: looks are bit-packed `u32`s (`NAMED_LOOK`, `FOLK_LOOK`, `look - look % 10 + 7`).
    Person models are index ranges spread over `meshgen`, `sim/people`, `render/people` and
    `crowd`.
  - Change: `enum Look { Town(u8), Bobby(u8), Armed, Cast(CastId), Folk(FolkId) }` and one
    catalogue row per person model (file, atlas, height, women flag, hunch, walks).
  - Size M. Risk medium (snapshot `look` fields; keep their numbers stable).
  - Depends on M8 for model names.
  - Verify: told golden unchanged; `people`, `townsfolk` and `story-01-out` scenarios.
  - Done 2026-11-27: `core/src/look.rs`. `Look { Town(u32), Bobby(u32), Armed(u32),
    Cast(CastId), Folk(FolkId, u8) }`: a passer-by keeps their whole number (it is their seed:
    stoop, district, a fan's or drinker's height), not a `u8`; the police are told apart by
    their kind, not their number (`HKind::wear`). `to_u32`/`from_u32` give today's numbers.
    `PEOPLE`, one row a person model (file, woman, size, hunch, pace, gun); the atlas is the
    texture of the file's name, the model the model of it (`meshgen` reads `look::FILES`).
    `Human::look`, the rider, the driven car's driver, the fighters' styles and the turfs hold a
    `Look`; `Player::look` an `Option<CastId>`; the story's `Ped`/`Cop` looks are one
    `Wears(Look)`. Gone: `NAMED_LOOK`, `FOLK_LOOK`, `folk`/`folk_of`, `ped_model`,
    `look_hunch`, `walk_pace`, the `PERSON_*`, `CAST_*` and `FOLK_*` ranges and
    `PERSON_FILES`; `Look::town`, `wearing`, `taller`, `town_model` replace the `% 10`
    arithmetic. One quirk kept for the told golden: the first six of the cast have the
    pistol in their figure (they sat in the bobbies' index range). Told, tile and texture
    goldens unchanged.
- [x] **M10 Place kit: one file and one table row per place kind.**
  - Problem: kind strings are matched in 8+ files; no shared site helpers; `town/graph.rs` is
    the hub (3,409 lines).
  - Change: `PlaceKind { name, half, square, unpaved, sign, colour, skyline, build, far, spots }`
    in `town/places/mod.rs`, with each kind in `town/places/<kind>.rs`. A `SiteKit` offers car
    park, perimeter, fascia, far boxes and paving. Migrate kind by kind.
  - Size L. Risk low per kind (tile goldens by layer, M6, first).
  - Unlocks: a new place is a new file plus one table line; `build_site` and `place_far` shrink
    to a lookup.
  - Verify: tile goldens and `town::graph::tests` unchanged per migrated kind; `new-aerial`,
    `supermarket`, `garages` and `sitepave` by eye.
  - Done 2026-11-27: `PlaceKind` (`places/kind.rs`: name, half, square, unpaved, resite, track,
    snap, sign, skyline, reach, build, far, paved, clear) and the table `places::KINDS`, one line
    a kind; 36 kinds have a file `places/<kind>.rs` (the big builders stay in `stadium.rs`,
    `superstore.rs`, `works.rs`, `farm.rs`, `camp.rs` ... and the kind's file calls them); the
    name-only kinds (`bridge`, `place`, `docks`, `amusements`, `door`) are a table line only.
    `SiteKit` (`places/kit.rs`): paving round the builder, a works' yard, perimeter, wall, fascia,
    parking bays, far boxes. `build_site`, `build_spot` and `place_far` are lookups; so are
    `layout::site_half`/`free_site`, the farms' and moor tops' tracks, `resite`, `snap_spots`,
    the fingerposts' destinations, the skyline, `gen_tile`'s reach, `paved_list` and the hedges'
    `kept_clear`. One commit a kind; every tile, texture and told golden unchanged throughout.
    `places.rs` 1,486 lines to 324, `graph/sites.rs` 206 to 73, `far.rs` 525 to 391. Not moved:
    `colour` (the roads picture colours areas, not places) and `spots` (`crowd::place_spots`, in
    `crowd.rs`, outside the town); the kind's own modules still find their places by name (a
    farm's boards, the docks' warehouse, the school's warning signs, the harbour's landing, the
    pier's z). The prison's gate lodge in `build_spot` was dead (a prison has a site) and is gone.
    Then the stadium's stair cores got colliders of their own and the football invariant is back
    to 0.3 m (only the stadium tile's `site football` layer re-blessed).
- [x] **M11 Step and pose order as a declared list.** (AGILE 10.6 step 1)
  - Problem: `Sim::step` (202 lines) and `Render::sync` are hand-ordered and edited by every
    feature.
  - Change: `enum Phase { Input, Player, Ai, People, Features, Physics, Manage, Animals, Jobs,
    Prompts, Camera }`; systems register `(Phase, fn)` in their own file; step runs phases in
    order and keeps registration order within a phase. Same for posing.
  - Size M. Risk low if the order is reproduced exactly.
  - Unlocks: new features stop editing `sim.rs` and `render.rs`.
  - Verify: told golden byte-identical.
  - Done 2026-11-27. The phases are the ones the code had: `sim::Phase` { Start, Player, Cars,
    People, Features, Contact, Settle, Hazards, Manage, Animals, Jobs, Heat, Prompts, Camera,
    End } (`Contact`/`Settle` and `Camera`/`End` are split where the old order interleaved
    `sim` and `carry`, and the camera and `watch_pops` round `box_camera`); `render::Pass`
    { Ground, Around, Far, Street, Player }, with `Posing` carrying `moved`, the views and the
    seats from one pass to the next. Each file has its `STEPS`/`POSES` (and `PROMPTS`: the
    use-key prompts of boxing, prejudice and stealth, first wins); `feature::STEPS`/`PROMPTS`
    list the files' step lists, `render::POSING` the posing lists (in `render.rs`, beside the
    `Render` field a feature's posing needs anyway: listing them in `feature.rs` pulled
    `render` and `beasts` into the largest cycle, 28 → 30 of 44). `Sim::step` and `Render::sync` are loops now; the bodies they held are
    `step_start`/`step_player`/`step_cars`/`step_people`/`step_heat`/`step_prompts` in `sim.rs`.
    Left inline: the per-human dispatch in `step_people` (boxing fighters, stealth guards,
    story actors) and the work board and `box_auto` filters in `step_player`. A new
    renderer still needs its field on `Render`. Told channels, tile and texture goldens
    unchanged; 348 core tests pass.
- [x] **M12 Cut the upward edges.**
  - Problem: the largest cycle is 26/40; `world`/`roads` → `town`; `town` → `crowd`, `garden`,
    `animals`, `bus`; `sim` ↔ `story`.
  - Change: move `STADIUM_HALF` and site sizes into `roads::layout` (or the `PlaceKind` table);
    `world` gets its tile source injected (AGILE "Later"); crowd and garden spot tables move
    under `crowd` and are read by town through data. The story exposes a narrow `StoryView` to
    features.
  - Size M. Risk low (moves).
  - Unlocks: the crate split (M19); faster incremental builds.
  - Verify: `modgraph.py` cycle size falls; goldens unchanged.
  - Done 2026-11-27, moves only, in four steps (largest component cycle, `modgraph.py`):
    28/44 at the start; (a) the layout's part of each kind of place (site half, square,
    unpaved, resite, track, snap, `STADIUM_HALF`) to `roads::sites::SITES`, a test keeping it
    and `places::KINDS` to the same kinds: 28/44, `roads` → `town` gone; then `world` given
    its tile source (`World::new(town::gen_cell)` in `Sim::new`) and taking the district
    lookups, `surface_y`, `on_paved_site` and `front_range`, which only read the layout:
    22/45, `world` → `town` gone, `plan`/`roads`/`world` a 3-cycle of their own; (b) the
    town's reads of layer 3 moved below it: the beer garden's plan to `town/pubs.rs`,
    `market_stall` to `town/places/market.rs`, `COURSE_MEN` to `world`, the 12's route and
    stops to `roads/bus.rs`, what the signals and crossings show to `roads/signals.rs`, the
    soft clocks' layout and drape to `town/softclocks.rs` (the feature files re-export them):
    21/45, `town` out of the cycle; (c) the land before the roads (`vnoise`, the heights,
    `terrain_base`, `ruggedness`, `SHORE`) to a new `terrain.rs`, `block_center` to `grid`,
    `District` to `plan`: the 3-cycle gone; (d) `feature::StoryView` (active, flag, done,
    standing, swap_hud, snapshot): `Feature::snapshot` takes it and `Cx` keeps the director
    behind `Cx::story()`/`split()`, only `story::Scenes` reaching it (`Cx::director()`);
    `line_secs` to `face`. Layer-3 components that use `story` 14 → 2. At the end: largest
    cycle 21/46 (score.py 21/45), mutual pairs 44 → 34, upward edges (`layers.py`) 30 → 14
    (`tools/maint` now counts `roads/tests_height.rs` as tests). Told, tile and texture
    goldens unchanged; 349 core tests pass; WebGPU `people`, `districts`, `stadium`, `days`,
    `story-01-out` pass on the release build.
  - Left, each a redesign rather than a move: (1) `sim` → `feature` (`STEPS`/`PROMPTS`) and
    the eleven features → `feature` (`impl Feature`), with `feature` → `story` (`Cx` holds the
    director, `all()` lists `story::Scenes`): `story` leaves the cycle only when the `Feature`
    trait and `Cx` move below it, which needs the story's own feature to reach the director
    another way; (2) `sim` ↔ each feature (its state a `Sim` field, its behaviour `impl Sim`):
    the god object, M10.6's systems question; (3) `prejudice` → `story::places`/`story::data`
    and `radio` → `story::data::embedded`: the compiled story depends on `sim`
    (`NAMED_LOOK`), `gesture` and `face`, so moving it under the features means splitting the
    story's data from the director; (4) `story` → `sim` (the director writes `Sim`, risk 3).
    Outside M12: `gfx`/`meshgen`/`models`/`tex` (4) and `render`/`beasts` (2).
- [x] **M13 Split `town/graph.rs`.**
  - Problem: 3,409 lines, 89 fns, Ce 23, churn #1; `town/far.rs` is a pass-through while the
    far code lives in `graph.rs`.
  - Change: mechanical moves into `graph/{edges,nodes,sites,bridges,viaducts,fields}.rs`, and
    `place_far`/`far_tile`/`far_roof` into `town/far.rs`.
  - Size M. Risk low (mechanical; own commit per move).
  - Unlocks: parallel town work without one file.
  - Verify: tile goldens unchanged.
  - Done 2026-11-26, on top of M6: `graph.rs` 3,889 lines before (with M6's `layers::mark`
    calls), 350 after, holding the tile (`gen_tile`) and what `world.rs` and the page ask.
    `far.rs` 87 → 525: `place_far`, `far_tile`, `far_roof`, `far_hedges`, `far_ground_graph`.
    New under `graph/`: `terrain` 521 (cover, paving, ground squares, water), `fields` 505
    (fields, hedges, flocks, country), `edges` 558, `paths` 104, `nodes` 327, `rails` 111,
    `bridges` 166, `viaducts` 141, `plots` 228, `sites` 206, `areas` 104, `shore` 187 (the
    Front and the quays). One commit per move; bodies unchanged, only visibility raised
    (`pub(super)`, or `pub(in crate::town)` for what `far.rs` uses); the `layers::mark` calls
    went with their code. Each kind's arm of `build_site` is already a call into its own
    builder, so M10 can lift them as they are. Tile layer, farm, landmark, texture and told
    goldens unchanged; 341 core tests pass, as before.
- [x] **M14 Retire the WebGL residue and refresh the metrics.** *QW*
  - Problem: dead fallback paths and stale tooling.
  - Change: drop the `Caps` fields other than those the WebGPU client varies, `pose_diamonds`,
    stand-ins, the sky dome and `T_SKY` (if unused), `fx_stand_ins` and `--client`. Fix the
    comments listed in risk 9. In `tools/maint`: drop the Fyrox dimension; `contracts.py` reads
    every `*.state()` in `main.js`. Commit `tools/metrics/` and add a score row to AGILE.md.
  - Size S. Risk low: the told golden changes only if `fx_stand_ins` is dropped from the
    snapshot (re-bless in its own commit).
  - Verify: core tests; `smoke`, `fire`, `small-faults`.
  - Done 2026-11-26: `Caps` removed outright (the client varied none of its fields); `T_SKY`
    kept as the unused slot `T_RESERVED_21` so no later slot renumbers; told golden re-blessed
    in its own commit (only `fx_stand_ins` left the stream). `tools/metrics/` was already
    committed. Score 5.9.
- [x] **M15 Tests for the untested new modules.**
  - Problem: 25% of code in modules with no tests.
  - Change, cheapest first:
    - `story::data` parse round-trips and error lines;
    - `story::check` on a bad scene per rule;
    - stadium, allotment, sitepave and station invariants;
    - `roads::patterns` per pattern;
    - `beasts` pose sanity (no NaN, joint limits);
    - one native test in `webgpu/` for the material table (after M8).
  - Size M. Risk none.
  - Verify: `tests.py` untested share back under 18%.
  - Done 2026-11-27: 63 core tests, each in the file it tests and shown to fail on a deliberate break of the
    code it tests (then reverted). `story::data` (every header word, effect, verb and timeline
    event; each bad line an error on its line), `story::check` (a bad scene for each rule, through
    `check`), `beasts` (finite poses within joint limits at every gait and pose), `roads::patterns`
    (one per pattern), the `tex` painters (atlas cells where their uv says, tiles without seams:
    a `tex::probe` of measures for them), `roads::build`, `story::gen`, `math`, `models`,
    `roads::picture`, `sim::graph`, `story::director::days` and `dip`, `terrain`,
    `story::places`, `roads::bus`, `spots`, `sites`, `radio`, `town::places::kind`. `tests.py`
    now counts `app::tests::told` as test code. Untested share 33% (20,258 of 61,414 lines, as
    `tests.py` measured it at the start) to 17.997% (11,133 of 61,862). The M6 invariants
    (`town/graph/invariants.rs`) test stadium, allotments, camp and station from `town::graph`,
    so `tests.py` still lists those four untested. No `webgpu/` test: the crate is
    `#![cfg(target_arch = "wasm32")]`, so a native `cargo test` builds nothing (tried on the
    Studio: 0 tests); a material-table test needs the crate to build natively first, or a wasm
    test runner.
- [x] **M16 Break the long functions.**
  - Problem: 18 functions over 200 lines.
  - Evidence: `story/check.rs:327` (430 lines, 194 decision points), `strays.rs:568` (384,
    nesting 10), `sim/moves.rs:292` (410), `app/commands.rs:114` (330 lines, 41 arms),
    `jobs/catalog.rs:611` (319), `render/people.rs:694` (282).
  - Change: `check` as one function per rule; `pack_step` per pack state; shell commands moved
    onto `Feature::command` where a feature owns them (`box`, `gang`, `job` already are; `tp`,
    `place`, `cartp`, `spawn` stay).
  - Size M. Risk low.
  - Verify: told golden unchanged; `contracts.py` command count unchanged.
  - Done 2026-11-27 (Studio slot `m16`), one commit per function, behaviour-preserving moves
    only (random draws in the same order; told, tile and texture goldens unchanged; commands
    still 54). Split: `check` (one function per rule), `pack_step` (one per pack state),
    `foot`, `command`, `build_job` (one per job kind), `pose_human`, `car_ai`, `fx::update`,
    `update_guards`, `boxing::pose`, `Director::tick` (one per phase), `parse_scene`,
    `story::gen::scenario`, `planarize`. Only `weapon` belonged to a feature (`Fists`, which
    has the guns); every other shell command is either nobody's or a word several share
    (`goto`, `watch`), so it stays. `complexity.py`: functions over 200 lines 18 → 4, longest
    430 → 279, p99 161 → 133, over 100 decision points 9 → 2, over 50 32 → 21, nested 7+
    deep 17 → 11. `Sim::step` was left to M11, which split it; with M10 and M11 merged the
    count is 3: `town/graph/nodes.rs::node_surface`, `town/graph/edges.rs::edge_surface` and
    `town/station.rs::station` (left alone while M10 was working in `town/`).
- [x] **M17 Shrink and speed up the client build.** *QW (measure first)*
  - Done 2026-11-26 (Studio slot `m17`, load average 3-20 from other agents, so the build before,
    `wasm-opt` and core `"s"` were measured twice, an hour apart). Kept: `wasm-opt -O2` (it needs the features rustc
    enables by default named, not only `--enable-bulk-memory`, which fails to validate) and a
    `[profile.iterate]` (`hw.mjs build --iterate`, `CAG_ITERATE=1 remote.sh build`). Not kept:
    LTO (no gain) and `opt-level = "s"` for the core (start-up 1.3-1.7 s slower).

    | build | wasm (gzip) | start-up, `load.mjs` median of 3 | `estate` / `stadium` fps (uncapped) | `gpuprobe` 11 spots: frame / wasm ms | client build, clean / after a one-line core change |
    |---|---|---|---|---|---|
    | before (release, no `wasm-opt`) | 34.0 MB (8.58) | 10.17 s, 9.63 s | 55, 58 / 57, 56 | 17.0-17.4 / 2.98-3.09 | 216 s at load 19-44 / 118 s (this review) |
    | `wasm-opt -O2` (**kept**) | 31.6 MB (8.48) | 9.72 s, 9.08 s | 58, 52 / 54, 57 | 17.2-17.5 / 3.02-3.08 | 175 s at load 4 / 111-112 s (three runs; `wasm-opt` itself is 11-24 s of each) |
    | `lto = "thin"` | 34.0 MB (8.58) | 10.05 s | 57 / 55 | 17.35 / 2.88 | 188 s / - |
    | `lto = "fat"` | 34.0 MB (8.58) | 10.14 s | 55 / 56 | 17.47 / 3.10 | 185 s / - |
    | core `opt-level = "s"` | 32.8 MB (8.24) | 11.46 s, 11.33 s | 53, 55 / 54, 57 | 17.35-17.68 / 3.19-3.20 | 88 s (core only) |
    | core `"s"` + `wasm-opt` | 30.4 MB (8.19) | 11.36 s | 57 / 55 | 17.31 / 3.19 | - |
    | `iterate` profile | 42.5 MB (9.74) | 10.21 s | 57 / 57 | 17.37 / 3.15 | 77 s / **13 s** (5-11 s for a comment) |

    Headless Chromium on the Studio holds frames near 17 ms at every spot whatever the build, so
    fps cannot tell these apart; the wasm ms per frame is the CPU-side measure. A one-line core
    change still costs 112 s in release (`codegen-units = 1`): that is what `iterate` is for.
    `tools/metrics/studio_times.sh` now times the iterate profile too.
  - Fixed 2026-11-26: in a fresh slot `build --iterate` failed in `wasm-opt` ("bulk memory
    operations"). wasm-pack reads `package.metadata.wasm-pack.profile.custom` for any
    `--profile <name>`, never `profile.iterate`, and its default there is a bare `-O` with no
    feature flags. `profile.custom` now sets `wasm-opt = false`: iterate builds skip it (42.6 MB,
    about 14 s after a one-line change, slot `itfix`); release still runs it (31.6 MB).
  - Problem: 33.2 MB wasm, `wasm-opt` off; 118 s to rebuild the client after a one-line core
    change.
  - Change: try `wasm-opt -O2 --enable-bulk-memory` (as the Cargo.toml note asks), `lto =
    "thin"`/`"fat"` and `opt-level = "s"` for the core only (`[profile.release.package.chore_core]`).
    Measure size, `load.mjs` start-up and `gpuprobe` frame time; keep what wins. Add a
    `[profile.iterate]` (release with `codegen-units = 16`, `incremental = true`) for agents'
    look-and-judge builds, and keep `codegen-units = 1` for the shipped build.
  - Size S. Risk low.
  - Verify: `load.mjs --runs 3`, `smoke`, `estate` fps.
- [x] **M18 Docs and task files out of the merge path.** *QW*
  - Problem: `harness/tasks/visual.md` was changed on both sides in 21 merges; `playthrough.md`
    in 16; `STORY_PIPELINE.md` and the README in 15.
  - Change: split the task files by sub-area (or one file per open task, an index generated);
    split `STORY_PIPELINE.md`'s per-feature sections (days, performance) into
    `docs/story/*.md`.
  - Size S. Risk none.
  - Verify: `docs.py` references resolve.
  - Done: `harness/tasks/visual/` (a file per batch and sweep 1 sub-area) and
    `harness/tasks/playthrough/` (a file per section), each with a README index; ids and ticks as
    they were. `docs/STORY_PIPELINE.md` keeps the pipeline and the syntax and links
    `docs/story/{cuts,performance,narrators,sight,days,runtime}.md`; `docs.py` reads those too.
    References updated; `docs.py` resolves every reference but untracked output paths.
- [x] **M19 Split the core into crates** (after M12).
  - `chore_map` (plan, roads, world, town, tex, meshgen, gfx), `chore_sim` (sim and features),
    `chore_story`, `chore_core` (render, app).
  - Size L. Risk medium.
  - Unlocks: compiler-enforced layering; parallel compilation; the per-crate test runs agents
    need.
  - Verify: everything unchanged; build times measured with `tools/metrics/studio_times.sh`.
  - Done 2026-11-27, the map only: `sim`, `feature` and `story` are still one cycle (M12's
    "Left"), so `chore_sim`/`chore_story` wait for that redesign. `chore_map` (`map/`, a member
    of the root workspace) is what `modgraph.py` finds below the simulation: plan, terrain,
    roads, world, town, docks, the 5-cycle tex/look/meshgen/models/gfx, and the leaves they need
    (math, grid, sun, coats, signfont); 29.6k code lines, against 32.3k left in `chore_core`.
    The map's data moved with it (`core/map/` to `map/data/`, `core/MAP.md` to `map/MAP.md`;
    paths in docs, comments and scripts rewritten). `chore_core` re-exports the map's modules at
    their old paths (`crate::town::...`, the client's `chore_core::tex::...`); `plan` and
    `signfont`, four uses each and none in the client, are used as `chore_map::...` instead.
    `story::places` (it reads only the network) moved down as `roads::named` (`story::places`
    is an alias). What core reads across the line had to become `pub`: pub(crate) in the map
    781 to 475, pub struct fields 162 to 364 (6% to 14%). Tests moved with their modules except
    those that reached up: the reference client's run of the real game (`gfx` tests) to
    `app::tests::mirror` (the `Mirror` itself is `gfx::mirror`), the skinned-skeleton check to
    `gesture`, `map_overview` to `app::tests`, the kerb cars' part of
    `nothing_stands_in_a_carriageway` and of the far-road stability test to
    `sim::parking::tests` (`roadside_tiles` takes kerb-car roads by class, which a one-off
    check showed gives the same tiles). Test-only helpers chore_core needs (`gfx::mirror`,
    `synthetic_hwm3`, `shipped_skinned`, `skyline_of`, `World::solids_*`, `roads::FAR_ROAD` and
    the far-road hook) are behind the map's feature `testkit`, on in chore_core's
    dev-dependencies. Tests: `cargo test --workspace --release` (CLAUDE.md, READMEs);
    `hw.mjs build` and the new `hw.mjs test` (`remote.sh test`) build both and run the two test
    binaries at once. Told channels, tile layers and textures unchanged; 414 tests pass (135
    map, 279 core; was 412 plus the two new kerb-car tests), 18 ignored; WebGPU `people`,
    `districts`, `stadium`, `days`, `story-01-out` pass on the release build. `tools/maint`
    reads both `src/` trees as one module tree; `layers.py` prints the edges across the crate
    line (0). Times (Mac Studio, `studio_times.sh`, load 7-8 both times):

    | | one crate | two crates |
    |---|---|---|
    | clean test build (release) | 34 s | 38 s |
    | test run, `cargo test --workspace` | 74 s | 116 s (binaries one after the other) |
    | test run, `hw.mjs test` (binaries at once) | | 78 s |
    | test build after a line in `sim.rs` | 28 s | 13 s |
    | test build after a line in `town.rs` | 28 s | 31 s |
    | clean client build (release) | 173 s | 170 s |
    | client release build after a line in `sim.rs` | 110 s | 68 s |
    | client iterate build, first | 74 s | 73 s |
    | client iterate build after a line in `sim.rs` | 5 s | 3 s |
    | client iterate build after a line in `town.rs` | 4 s | 5 s |
    | wasm (release / iterate) | 31.63 / 42.59 MB | 31.50 / 42.51 MB |

    A change in the map is a little slower to rebuild (both crates compile, one after the
    other); one in the simulation, much quicker. The one-line changes are comments, so the
    iterate builds (incremental) mostly measure the link.
- [x] **M20 Asset freshness check.** *QW*
  - Problem: `tools/maps` must be re-run after a bake, by hand.
  - Change: a core test (or `hw.mjs build` step) that fails when a `game/assets/*.png` or
    `.hwm` is newer than its `game/assets-webgpu/` derivative, naming the command to run.
  - Size S. Risk none.
  - Verify: touch a PNG, see the failure.
  - Done 2026-11-26: by content, not time. `tools/maps` keeps `game/assets-webgpu/sources.txt`
    (a hash per source of each derived file) and remakes by it; the core test
    `meshgen::tests::the_webgpu_assets_are_made_from_the_delivered_ones` fails naming the command.

**Suggested order:**

1. Quick wins: M1, M3, M4, M14, M18, M20, M17, about two days in all.
2. The goldens: M5, M6, then M7. They are the biggest drag on parallel work.
3. Structure: M11, M13, M8, M9, M10, M12.
4. M15 and M16 alongside, then M19.

Run `sh tools/maint/run_all.sh` after each task and add a row to AGILE.md's score log, as the
epics did.

## How the numbers were made

- `sh tools/maint/run_all.sh`, on `175c09a` and (from the committed `REPORT.md`) `2cd20de`.
  These are regex/lexer metrics, not a compiler; LCOM is noisy; the hub list is the epic 0 one.
- `python3 -B tools/metrics/growth.py 2cd20de HEAD`: line counts from git blobs.
- `python3 -B tools/metrics/merges.py 2cd20de HEAD`: files changed by each merged branch since
  the merge base, and on both sides.
- `python3 -B tools/metrics/layers.py`: upward component edges against the proposed layers.
- `CAG_SLOT=maint harness/remote.sh sh 'bash tools/metrics/studio_times.sh'`: build and test
  times, wasm size. Run on a shared, loaded machine: treat the times as ±30%.
- Re-bless counts: `git log 2cd20de..HEAD -G'const GOLDEN: u64' -- core/src/app/tests.rs` (37),
  `-G'0x[0-9a-f]{16}' -- core/src/town/graph/tests.rs core/src/town/places/tests.rs` (49),
  `-i --grep='re-bless...'` (81).
