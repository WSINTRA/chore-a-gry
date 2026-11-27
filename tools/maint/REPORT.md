# Chore-A-Gry maintainability report

Repo main at `9ed1b4d`, 2026-11-22. Re-run: `sh run_all.sh` in this folder (read-only on the repo, ~10 s).

**Short answer:** isolation works at the edges (the core→renderer `gfx.rs` contract is good) but the core is one big ball: 26 of 27 top-level modules sit in a single dependency cycle; the `Sim` god object is extended by `impl Sim` in 11 files and its fields are written 649 times from 19 other files; every gameplay feature is wired into ~8 of 9 shared hub files (sim.rs, app.rs, render.rs, js.rs, lib.rs, story/director.rs, main.js, hw.mjs, harness/README.md), which are also where parallel worktree merges collide.

## Overall: 4.4 / 10

| # | Dimension | Weight | Score |
|---|---|---|---|
| 1 | Module dependency structure | 15% | 3.2 |
| 2 | Cohesion | 12% | 3.0 |
| 3 | API surface & encapsulation | 15% | 2.9 |
| 4 | Change coupling (git history) | 15% | 4.6 |
| 5 | Two-client contract | 10% | 5.7 |
| 6 | Complexity | 8% | 4.9 |
| 7 | Tests as a safety net | 12% | 4.5 |
| 8 | Duplication | 5% | 8.1 |
| 9 | Docs & hygiene | 5% | 7.5 |
| 10 | Build / asset / parallel-work | 3% | 5.5 |

Weights: isolation/ripple dimensions (1,3,4,5) 55%; cohesion + tests 24%; rest 21%. Formulas in `score.py`; anchors are judgement, so track the trend. Caveats: history is 2 days (83 commits, 19 merges); static analysis is regex/lexer-based; LCOM is noisy.

## Key findings

1. **Dependencies (3.2):** world Ca 20; meshgen 17; roads 13; sim Ca 13 / Ce 15 (ripple amplifier, 5375 lines); render Ce 19; app Ce 15. One SCC of 26/27 components, 22 mutual pairs. Many back-edges are trivial utilities (`render→app::DEFAULT_HOUR`, `tex→world::hash`, `face/gesture→render::{rot_x,rot_y,smooth}`, `crowd/fight/prejudice→sim::lerp_angle`). Structural ones: the `impl Sim` hook pattern and `world→town` inversion. Moving ~30 utilities to a leaf shrinks the SCC 26→17. Clients use core narrowly (Fyrox 5 modules, WebGPU 7) but both read `app.sim.cam`; `game/src/lib.rs:6` re-exports 11 unused core modules.
2. **Cohesion (3.0):** 10 files >1000 lines hold 51% of Rust (sim 3039, jobs 2088, render 2002, story/director 1960, town/graph 1593, fight 1531, tex 1508, town/places 1349, town 1146, story/data 1036). `Sim`: 36 fields (28 pub), 194 methods across 11 files. `Boxing`/`Jobs` have no methods of their own. `Human` 43 pub fields, `Car` 41, carrying feature state.
3. **Surface (2.9):** 73% of items pub, 69% of fields pub; 203 pub items never used outside their file. External Sim use: fight 380 refs/166 writes, jobs 286/141, gang 198/79, app 177/84, director 150/65, prejudice 149/60. Stringly contracts unchecked: 41 commands (unknown ones silently ignored; `cash`, `weapon` undocumented); 157 snapshot keys in `write!` strings, 72 never asserted, renamed key makes `expect x != v` pass vacuously; HUD is 19 positional `|` fields; 29-function `window.hw` bridge; key bits in three copies. Story pipeline is the best-isolated contract.
4. **Change coupling (4.6):** median 4 files/commit. app.rs+sim.rs 15 co-commits; app.rs+main.js 92% of main.js commits; app.rs+js.rs 89%. app.rs in 28% of all commits. Features touch 8.0 hub files on average; 148 `HOOK` comments. Merge hotspots: harness/README.md 12/19 merges, app.rs 11, render.rs 11, hw.mjs 9, TASKS.md 8.
5. **Two clients (5.7):** gfx.rs small and stable (4 additive commits); mirror.rs and backend.rs are structural twins pinned by 2 tests. `App::new(sky_dome)` decides capabilities in core; Fyrox silently ignores LOD, Beam, lights, sprites.
6. **Complexity (4.9):** p99 function 184 lines; `render::sync` 470 lines / 183 branches; `story::check` 381; `moves::foot` 367; `planarize` 361; `App::command` 317; `build_job` 310; `car_ai` 237. 28 float literals per named const (sim 666/13, fx 374/7, fight 246/2).
7. **Tests (4.5):** 127 core tests, 55% build the whole game. tex, beasts, ragdoll, js, models untested. 69 scenarios, 530 checks. **Flakes are structural:** sim steps on wall-clock dt and harness timeouts are wall-clock, so behaviour depends on frame rate; no fixed-step/seeded test mode.
8. **Duplication (8.1):** Rust clean (3–4%); Blender person_kit.py≈player.py; `smooth` ×4, `hash` ×3, `mix` ×3.
9. **Docs (7.5):** references resolve; 0 TODO/FIXME; README is the top merge-conflict file.
10. **Build (5.5):** one 31k-line crate, no compiler-enforced boundaries; 11 `include_bytes!` reach from core into `game/assets`; only default feature combo tested.

## Tasks (by value/effort)

1. **Deterministic test stepping** (S–M, low risk): `?auto=test` advances fixed 1/60 s per frame; `wait`/`until` in sim seconds. Done when smoke and job-tarmac pass 20/20 on both clients.
2. **Check the string contracts** (S): unknown command → console.error (fails the run); test that PASS_THROUGH == command list == README; every snapshot key documented; `expect` fails on undefined.
3. **Leaf math/grid/sun modules** (S, very low risk): SCC 26→17, removes duplicate helpers.
4. **Keyed HUD + one key table** (S): HUD as JSON; `js::KEYS` drives main.js and harness bits.
5. **Shrink public surface** (S): pub 73%→≤55%; delete dead re-exports; `#![warn(unreachable_pub)]`.
6. **Take docs out of the merge path** (S): split README tables and TASKS.md per subsystem, or generate from task 2's consts.
7. **Narrow client API + mirror contract tests** (S–M): `App::new(Caps{..})`, `App::camera()`, a reference mirror test over 300 frames.
8. **Characterisation tests** (M): golden hashes for tex/tiles; director state machine; ragdoll; roads::layout. Untested 41%→<20%.
9. **Feature registry** (M, medium risk): `trait Feature { commands, command, snapshot, hud, page }`; app.rs <500 lines; hub files per feature 8→4.
10. **Split god files, encapsulate entities, systems+events** (M→L, high risk; after 1 and 8): split sim/render/jobs/director; move feature fields into side tables; features become ordered `System`s. External Sim writes 649→<300.

Later: invert world→town; named tuning consts; once acyclic, split core into crates and move baked assets out of `game/assets`.

Expected score: ~5.3 after 1–7, ~6.2 after 8–9, ~7 after 10.

## Scores (generated by score.py)

**Overall (weighted): 5.9 / 10**

| dimension | weight % | score | inputs -> sub-scores |
|---|---|---|---|
| 1 Module dependency structure | 15 | 3.9 | largest component cycle 28/44 -> 4.5; mutual component pairs 44 -> 0.0; component graph density 0.16 -> 6.4; core modules used per client [9] -> 5.5 |
| 2 Cohesion | 12 | 3.2 | code in files >1000 lines 29% -> 6.8; Sim methods 294 in 26 files -> 0.0; largest file 3104 code lines -> 2.8 |
| 3 API surface and encapsulation | 15 | 7.2 | pub share of all struct fields 6% -> 10.0; external writes to Sim fields 755 from 53 files -> 0.6; top-level items pub 31% -> 10.0; string contracts: 0 mismatches, schema-checked: yes -> 10.0 |
| 4 Change coupling (history) | 15 | 6.2 | hub files per feature 7.2/9 -> 2.5; core commits also touching harness code / page 20% -> 6.7; busiest file in 18% of commits -> 7.0; top code merge hotspot in 30% of merges -> 7.1; median files per commit 5 -> 7.8 |
| 5 Client contract | 10 | 8.3 | core commits touching WebGPU client 11% -> 8.1; core items imported by the client and tools 60 -> 6.9; contract tests in gfx.rs 7 -> 10.0 |
| 6 Complexity | 8 | 4.1 | p90 function length 48 -> 7.4; core functions >100 lines 66 -> 0.0; core functions >50 decision points 33 -> 3.6; literals per named const 21:1 -> 5.4 |
| 7 Tests as a safety net | 12 | 6.8 | code in modules without tests 27% -> 7.2; end-to-end share of unit tests 52% -> 6.3; tests per kLOC 5.9 -> 3.9; harness checks 1380, deterministic stepping: yes -> 10.0 |
| 8 Duplication | 5 | 8.6 | exact clone lines 2.4% -> 8.8; renamed clone lines 4.1% -> 8.4 |
| 9 Docs and hygiene | 5 | 9.1 | doc code refs resolving 97.7% -> 8.9; TODO/FIXME 0 -> 10.0; dead-code allows 1 -> 9.7; harness/README.md changed on both sides of 26% of merges -> 7.7 |
| 10 Build/asset/parallel-work factors | 3 | 3.0 | core crate 60369 code lines in one compilation unit -> 0.0; core include_bytes! into game/assets 12 -> 6.0 |

## Module graph (generated by modgraph.py)

Components (top-level modules): 45; component edges: 302; density 0.15
File modules: 133; file edges: 716

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| math | 138 | 29 | 0 | 0.0 | 16 |  |
| world | 1093 | 23 | 7 | 0.23 | 20 | roads, meshgen, math, town, coats, grid, plan |
| roads | 5973 | 22 | 7 | 0.24 | 71 | math, meshgen, town, world, grid, tex, plan |
| sim | 9575 | 21 | 26 | 0.55 | 37 | gesture, math, gang, fight, ragdoll, animals, bus, jobs, signals, roads, meshgen, world, crowd, record, grid, story, driven, strays, fx, coats, prejudice, town, feature, docks, garden, stealth |
| story | 8084 | 16 | 13 | 0.45 | 7 | jobs, roads, meshgen, sim, record, feature, gesture, face, math, world, js, boxing, bus |
| feature | 114 | 15 | 16 | 0.52 | 5 | jobs, strays, signals, busker, sim, garden, prejudice, radio, record, clocks, js, gang, story, json, fight, stealth |
| grid | 19 | 15 | 0 | 0.0 | 4 |  |
| meshgen | 1791 | 14 | 4 | 0.22 | 38 | gfx, tex, math, models |
| gfx | 666 | 9 | 3 | 0.25 | 13 | tex, meshgen, math |
| coats | 236 | 8 | 0 | 0.0 | 10 |  |
| gesture | 843 | 8 | 8 | 0.5 | 27 | meshgen, sim, math, world, face, story, gfx, models |
| js | 335 | 8 | 0 | 0.0 | 52 |  |
| crowd | 1030 | 7 | 12 | 0.63 | 8 | roads, sun, math, sim, world, garden, town, gesture, meshgen, grid, plan, bus |
| town | 18241 | 7 | 17 | 0.71 | 28 | roads, signals, math, meshgen, world, coats, crowd, garden, clocks, grid, gfx, tex, docks, plan, animals, signfont, bus |
| tex | 6353 | 6 | 3 | 0.33 | 36 | meshgen, math, coats |
| animals | 1080 | 5 | 8 | 0.62 | 6 | jobs, roads, math, sim, town, world, coats, grid |
| boxing | 1180 | 5 | 2 | 0.29 | 10 | math, ragdoll |
| bus | 250 | 5 | 3 | 0.38 | 6 | roads, sim, grid |
| garden | 433 | 5 | 9 | 0.64 | 16 | roads, math, sim, world, feature, gesture, crowd, js, story |
| jobs | 3276 | 5 | 7 | 0.58 | 12 | roads, math, sim, world, feature, grid, story |
| record | 476 | 5 | 4 | 0.44 | 5 | json, sim, feature, story |
| sun | 31 | 5 | 0 | 0.0 | 2 |  |
| docks | 529 | 4 | 4 | 0.5 | 33 | roads, sun, math, world |
| fight | 2626 | 4 | 11 | 0.73 | 5 | roads, math, sim, world, crowd, record, feature, grid, story, boxing, ragdoll |
| gang | 1160 | 4 | 10 | 0.71 | 6 | roads, math, sim, world, crowd, record, feature, grid, story, boxing |
| json | 109 | 4 | 0 | 0.0 | 3 |  |
| models | 300 | 4 | 2 | 0.33 | 26 | meshgen, math |
| plan | 526 | 4 | 2 | 0.33 | 10 | grid, world |
| ragdoll | 741 | 4 | 3 | 0.43 | 8 | models, math, world |
| signals | 493 | 4 | 6 | 0.6 | 18 | roads, math, sim, feature, js, story |
| clocks | 558 | 3 | 8 | 0.73 | 11 | roads, busker, math, sim, feature, world, js, story |
| face | 682 | 3 | 3 | 0.5 | 10 | gfx, meshgen, math |
| fx | 780 | 3 | 4 | 0.57 | 5 | gfx, math, sim, world |
| prejudice | 711 | 3 | 7 | 0.7 | 4 | roads, math, sim, world, feature, grid, story |
| strays | 1410 | 3 | 9 | 0.75 | 5 | roads, sun, math, sim, world, feature, grid, story, animals |
| busker | 134 | 2 | 8 | 0.8 | 2 | roads, gesture, sim, feature, crowd, js, grid, story |
| render | 5621 | 2 | 30 | 0.94 | 9 | gesture, math, beasts, gang, fight, ragdoll, animals, signfont, roads, jobs, signals, sun, meshgen, world, crowd, clocks, grid, strays, fx, coats, prejudice, town, gfx, docks, sim, garden, face, tex, boxing, models |
| signfont | 366 | 2 | 0 | 0.0 | 5 |  |
| stealth | 1617 | 2 | 10 | 0.83 | 4 | roads, math, sim, feature, world, gang, story, docks, boxing, animals |
| beasts | 838 | 1 | 7 | 0.88 | 26 | meshgen, math, world, coats, gfx, tex, render |
| driven | 296 | 1 | 4 | 0.8 | 1 | roads, gesture, sim, world |
| radio | 41 | 1 | 5 | 0.83 | 1 | roads, feature, js, story, json |
| weather | 110 | 1 | 2 | 0.67 | 1 | gfx, math |
| (root) | 53 | 0 | 0 | 0.0 | 0 |  |
| app | 1486 | 0 | 18 | 1.0 | 0 | roads, fx, weather, sun, sim, feature, gesture, town, world, coats, meshgen, js, story, json, gfx, fight, render, bus |

### Cycles

Component-level strongly connected components (size>1): 3
- size 4: gfx, meshgen, models, tex
- size 28: animals, boxing, bus, busker, clocks, crowd, docks, driven, feature, fight, fx, gang, garden, gesture, jobs, plan, prejudice, radio, ragdoll, record, roads, signals, sim, stealth, story, strays, town, world
- size 2: beasts, render

Mutual (two-way) component pairs: 44 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| animals | sim | 3 | Driver, Sim, horse_stride | 3 | Course, Horse, Sheep |
| animals | town | 7 | GRAZE_CLEAR, GRAZE_HARD, flocks_near, graze_ok, hard_ground, hedge_view, verge_horses | 1 | COURSE_MEN |
| beasts | render | 7 | H, Surfs, blend, mesh_node, parts_surfaces, pivot, set | 26 | DogMood, DogWhole, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf, SheepAnim |
| bus | sim | 6 | Ai, Car, CarKind, Driver, Sim, leave | 4 | BUS_WAIT, bus_next, bus_stop_at, stops |
| busker | feature | 2 | Cx, Feature | 1 | Busker |
| clocks | feature | 2 | Cx, Feature | 1 | Clocks |
| crowd | garden | 9 | BENCH_OFF, RANGE, SCREEN, TABLES, drinker_look, gesture_for, has_screen, on | 1 | Act |
| crowd | sim | 9 | HKind, Human, NAMED_LOOK, Sim, folk, folk_look, folk_of, gear_at | 4 | Act, Crowd, Spot, busk_case |
| crowd | town | 2 | STADIUM_HALF, station_spots | 1 | market_stall |
| driven | sim | 3 | Ai, Driver, Sim | 1 | Driven |
| feature | fight | 1 | Fists | 3 | Cx, Feature, Page |
| feature | gang | 1 | Mallone | 3 | Cx, Feature, Page |
| feature | garden | 1 | Garden | 2 | Cx, Feature |
| feature | jobs | 1 | Work | 3 | Cx, Feature, Page |
| feature | prejudice | 1 | Prej | 3 | Cx, Feature, Page |
| feature | radio | 1 | Radio | 2 | Cx, Feature |
| feature | record | 1 | Record | 2 | Cx, Feature |
| feature | signals | 1 | Lights | 2 | Cx, Feature |
| feature | sim | 3 | Carrying, Moveset, Sim | 2 | Cx, Feature |
| feature | stealth | 1 | Warehouse | 3 | Cx, Feature, Page |
| feature | story | 2 | Director, Scenes | 2 | Cx, Feature |
| feature | strays | 1 | StrayDogs | 2 | Cx, Feature |
| fight | sim | 7 | Driver, Fx, HKind, Human, Input, Sim, WEAPONS | 1 | Boxing |
| fx | sim | 3 | Car, CarKind, Fx | 3 | FUSE, WRECK_GONE, WRECK_SMOULDER |
| gang | sim | 8 | Ai, CAR_COLORS, CarKind, Driver, Fx, HKind, Sim, leave | 1 | Gang |
| garden | sim | 2 | Human, Sim | 1 | State |
| gesture | sim | 1 | Sim | 2 | Acting, Perform |
| gesture | story | 1 | line_secs | 5 | GESTURES, HANDS, Perform, once, seat |
| gfx | meshgen | 1 | MeshData | 3 | Light, Mesh, WaterKind |
| jobs | sim | 14 | CAR_COLORS, Car, CarKind, Driver, Fx, HKind, Input, PickKind | 4 | Jobs, KIT_FEED, KIT_HARNESS, KIT_WHEEL |
| jobs | story | 1 | Director | 3 | JobKind, Mode, regular |
| meshgen | models | 1 | rest_joints | 3 | Geo, Parts, pal_uv |
| meshgen | tex | 12 | *, HORSE_MORE, T_BLENDSWAP, T_BUS, T_CARS, T_CAST_MORE, T_FOLK, T_PEOPLE | 5 | BLENDSWAP_COUNT, CAST_MORE, FOLK_COUNT, PERSON_COUNT, PROP_COUNT |
| plan | world | 2 | District, block_center | 5 | H, I0, J0, plan, weight |
| prejudice | sim | 6 | Ai, CarKind, Driver, Fx, HKind, Sim | 1 | Prejudice |
| record | sim | 1 | Sim | 2 | Harm, RunRecord |
| record | story | 1 | Director | 2 | ANSWER_KEYS, MAX_PAGES |
| roads | town | 3 | STADIUM_HALF, far_ground_graph, ground_squares | 64 | BASIN_Y, BECK_PARAPET, BECK_PARAPET_H, BECK_SLAB, Body, Class, Cover, DECK_DEPTH |
| roads | world | 5 | SHORE, district_name, ruggedness, terrain_base, vnoise | 5 | cache, deck_y, height, net, uncache |
| signals | sim | 2 | Driver, Sim | 4 | Aspect, Closings, arm_aspect, crossing_on |
| sim | stealth | 3 | CROUCH_V, NoiseKind, Stealth | 8 | CarKind, Driver, Fx, HKind, Input, Move, Sim, WALK |
| sim | story | 1 | Director | 16 | CAR_COLORS, Car, CarKind, Driver, Fx, HKind, Input, NAMED_LOOK |
| sim | strays | 2 | Strays, on_carriageway | 6 | Ai, CAR_COLORS, CarKind, Driver, Fx, Sim |
| town | world | 5 | *, Obb, ground_y, pier_z, vnoise | 4 | district_graph, district_name_graph, gen_cell, surface_y_graph |

File-level SCCs (size>1): 4
- size 13: gfx, meshgen, models, tex, tex::allot, tex::decals, tex::dial, tex::fronts, tex::garage, tex::hedge, tex::limestone, tex::superstore, tex::works
- size 69: animals, bus, busker, clocks, crowd, docks, driven, feature, fight, fx, gang, garden, gesture, jobs, plan, prejudice, radio, ragdoll, record, roads, roads::build, roads::ground, roads::hill, roads::layout, roads::patterns, roads::spots, signals, sim, sim::carry, sim::graph, sim::moves, sim::parking, sim::people, sim::pops, sim::rescue, sim::rngs, stealth, story, story::data, story::director, story::director::days, story::places, strays, town, town::camp, town::clocks, town::dress, town::drystone, town::far, town::farm, town::furniture, town::gatehouse, town::graph, town::graph::lxing, town::hedge, town::places, town::places::allot, town::pubs, town::quarry, town::rock, town::shopfronts, town::signs, town::sitepave, town::stadium, town::station, town::superstore, town::water, town::works, world
- size 12: beasts, render, render::clocks, render::doors, render::far, render::fightgfx, render::folk, render::moves, render::signals, render::stealthgfx, render::strays, render::telly
- size 2: app, app::photo

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| math | 138 | 57 | 0 | 0.0 |
| roads | 1005 | 54 | 2 | 0.04 |
| sim | 1587 | 47 | 24 | 0.34 |
| meshgen | 1791 | 39 | 4 | 0.09 |
| world | 1093 | 38 | 8 | 0.17 |
| town | 1876 | 34 | 21 | 0.38 |
| tex | 2310 | 25 | 11 | 0.31 |
| grid | 19 | 23 | 0 | 0.0 |
| gfx | 666 | 22 | 3 | 0.12 |
| roads::layout | 1132 | 17 | 7 | 0.29 |
| feature | 114 | 16 | 18 | 0.53 |
| gesture | 843 | 16 | 8 | 0.33 |
| render | 1433 | 16 | 28 | 0.64 |
| story | 506 | 15 | 5 | 0.25 |
| jobs | 1608 | 12 | 9 | 0.43 |
| coats | 236 | 11 | 0 | 0.0 |
| roads::ground | 1520 | 11 | 4 | 0.27 |
| story::director | 1403 | 10 | 9 | 0.47 |
| js | 335 | 9 | 0 | 0.0 |
| record | 476 | 9 | 4 | 0.31 |
| signals | 493 | 9 | 6 | 0.4 |
| crowd | 1030 | 8 | 14 | 0.64 |
| face | 682 | 8 | 3 | 0.27 |
| bus | 250 | 7 | 5 | 0.42 |
| docks | 529 | 7 | 4 | 0.36 |
| town::graph | 3847 | 7 | 30 | 0.81 |
| boxing | 1180 | 6 | 2 | 0.25 |
| models | 300 | 6 | 2 | 0.25 |
| plan | 526 | 6 | 2 | 0.25 |
| roads::spots | 133 | 6 | 2 | 0.25 |
| animals | 1080 | 5 | 8 | 0.62 |
| fight | 2626 | 5 | 11 | 0.69 |
| garden | 433 | 5 | 10 | 0.67 |
| roads::hill | 370 | 5 | 3 | 0.38 |
| story::data | 1326 | 5 | 4 | 0.44 |
| sun | 31 | 5 | 0 | 0.0 |
| town::places | 1487 | 5 | 14 | 0.74 |
| clocks | 558 | 4 | 8 | 0.67 |
| fx | 780 | 4 | 4 | 0.5 |
| gang | 1160 | 4 | 12 | 0.75 |
| json | 109 | 4 | 0 | 0.0 |
| ragdoll::fall | 486 | 4 | 2 | 0.33 |
| stealth | 1617 | 4 | 11 | 0.73 |
| strays | 1410 | 4 | 10 | 0.71 |
| town::far | 88 | 4 | 6 | 0.6 |
| town::signs | 410 | 4 | 9 | 0.69 |
| prejudice | 711 | 3 | 8 | 0.73 |
| sim::moves | 1317 | 3 | 7 | 0.7 |
| tex::hedge | 522 | 3 | 1 | 0.25 |
| town::furniture | 542 | 3 | 4 | 0.57 |
| town::shopfronts | 211 | 3 | 4 | 0.57 |
| town::stadium | 771 | 3 | 6 | 0.67 |
| app | 542 | 2 | 17 | 0.89 |
| beasts | 838 | 2 | 7 | 0.78 |
| busker | 134 | 2 | 8 | 0.8 |
| ragdoll | 255 | 2 | 3 | 0.6 |
| render::folk | 295 | 2 | 7 | 0.78 |
| roads::build | 618 | 2 | 1 | 0.33 |
| signfont | 366 | 2 | 0 | 0.0 |
| sim::graph | 537 | 2 | 6 | 0.75 |
| sim::parking | 594 | 2 | 10 | 0.83 |
| story::places | 66 | 2 | 1 | 0.33 |
| tex::allot | 498 | 2 | 1 | 0.33 |
| tex::fronts | 1063 | 2 | 2 | 0.5 |
| tex::garage | 442 | 2 | 2 | 0.5 |
| town::dress | 141 | 2 | 7 | 0.78 |
| town::places::allot | 842 | 2 | 4 | 0.67 |
| town::quarry | 451 | 2 | 7 | 0.78 |
| town::sitepave | 299 | 2 | 4 | 0.67 |
| app::photo | 117 | 1 | 1 | 0.5 |
| driven | 296 | 1 | 4 | 0.8 |
| radio | 41 | 1 | 5 | 0.83 |
| render::clocks | 155 | 1 | 5 | 0.83 |
| render::doors | 73 | 1 | 3 | 0.75 |
| render::far | 134 | 1 | 3 | 0.75 |
| render::fightgfx | 198 | 1 | 7 | 0.88 |
| render::moves | 259 | 1 | 6 | 0.86 |
| render::signals | 157 | 1 | 4 | 0.8 |
| render::stealthgfx | 90 | 1 | 2 | 0.67 |
| render::strays | 86 | 1 | 5 | 0.83 |
| render::telly | 209 | 1 | 5 | 0.83 |
| roads::patterns | 647 | 1 | 5 | 0.83 |
| sim::carry | 990 | 1 | 6 | 0.86 |
| sim::people | 1161 | 1 | 6 | 0.86 |
| sim::pops | 365 | 1 | 2 | 0.67 |
| sim::rescue | 68 | 1 | 2 | 0.67 |
| sim::rngs | 85 | 1 | 2 | 0.67 |
| story::check | 827 | 1 | 6 | 0.86 |
| story::director::cut | 619 | 1 | 6 | 0.86 |
| story::director::days | 405 | 1 | 2 | 0.67 |
| story::mouth | 290 | 1 | 1 | 0.5 |
| tex::decals | 459 | 1 | 2 | 0.67 |
| tex::dial | 161 | 1 | 2 | 0.67 |
| tex::limestone | 210 | 1 | 2 | 0.67 |
| tex::superstore | 491 | 1 | 2 | 0.67 |
| tex::works | 197 | 1 | 1 | 0.5 |
| town::camp | 405 | 1 | 5 | 0.83 |
| town::clocks | 330 | 1 | 5 | 0.83 |
| town::drystone | 186 | 1 | 2 | 0.67 |
| town::farm | 1774 | 1 | 6 | 0.86 |
| town::gatehouse | 384 | 1 | 3 | 0.75 |
| town::graph::lxing | 295 | 1 | 3 | 0.75 |
| town::hedge | 856 | 1 | 6 | 0.86 |
| town::pubs | 388 | 1 | 5 | 0.83 |
| town::rock | 612 | 1 | 7 | 0.88 |
| town::station | 438 | 1 | 6 | 0.86 |
| town::superstore | 358 | 1 | 3 | 0.75 |
| town::water | 93 | 1 | 2 | 0.67 |
| town::works | 572 | 1 | 3 | 0.75 |
| weather | 110 | 1 | 2 | 0.67 |
| (lib) | 53 | 0 | 0 | 0.0 |
| app::commands | 565 | 0 | 9 | 1.0 |
| app::tests::told | 262 | 0 | 1 | 1.0 |
| jobs::catalog | 974 | 0 | 2 | 1.0 |
| jobs::run | 694 | 0 | 2 | 1.0 |
| render::cars | 721 | 0 | 7 | 1.0 |
| render::lights | 43 | 0 | 1 | 1.0 |
| render::people | 1450 | 0 | 12 | 1.0 |
| render::traps | 318 | 0 | 4 | 1.0 |
| roads::picture | 379 | 0 | 6 | 1.0 |
| roads::tests_height | 169 | 0 | 7 | 1.0 |
| sim::camera | 176 | 0 | 2 | 1.0 |
| sim::cars | 1120 | 0 | 7 | 1.0 |
| sim::hazards | 723 | 0 | 4 | 1.0 |
| sim::police | 328 | 0 | 2 | 1.0 |
| sim::traffic_tests | 324 | 0 | 4 | 1.0 |
| sim::way | 200 | 0 | 2 | 1.0 |
| story::director::camera | 514 | 0 | 5 | 1.0 |
| story::director::dip | 143 | 0 | 1 | 1.0 |
| story::director::sight | 607 | 0 | 5 | 1.0 |
| story::director::stage | 847 | 0 | 7 | 1.0 |
| story::gen | 531 | 0 | 3 | 1.0 |
| town::docks | 585 | 0 | 4 | 1.0 |

### Clients -> chore_core

- **webgpu**: `(root)` (1: nalgebra); `app` (1: App); `fx` (1: WIND_DIR); `gfx` (10: Changes, Light, LightKind, Mat, Node, Scene, Skin, Sprite, SpriteKind, WaterKind); `js` (2: loading, ready); `math` (1: V3); `meshgen` (8: MODEL_FILES, MeshData, car_json_files, palette_rgba, provide_car_json, provide_model, shipped_png, shipped_rough); `sun` (2: DEFAULT_HOUR, sun_at); `tex` (34: T_ATLAS1, T_ATLAS2, T_ATLAS3, T_BANK, T_BRACKEN, T_BRICK, T_BRICK_BUFF, T_BURNT, T_COBBLE, T_CONCRETE, T_CORRUG, T_COUNT...)

### Client files -> core modules

- webgpu/src/character.rs: tex(1)
- webgpu/src/fire.rs: fx(1), gfx(2)
- webgpu/src/grass.rs: gfx(1), meshgen(1), tex(2)
- webgpu/src/lib.rs: app(1), gfx(2), js(2), meshgen(5), tex(2)
- webgpu/src/lights.rs: gfx(2)
- webgpu/src/mats.rs: gfx(2), meshgen(3), tex(22)
- webgpu/src/mirror.rs: (root)(1), gfx(5), math(1), meshgen(1), tex(13)
- webgpu/src/sky.rs: sun(2)
- webgpu/src/surfaces.rs: gfx(1), tex(10)
- webgpu/src/water.rs: gfx(1)

## API surface (generated by surface.py)

Top-level items: 292 pub, 656 private/pub(crate) (31% pub). Methods/assoc: 876 pub, 2463 private (26% pub).
pub items (incl. methods) never named in any other file: 101.
Struct fields in core: 2476; pub: 145 in 36 structs with pub fields (6%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| js | 18 | 0 | 1 | 67 | 4 | 0 |
| tex | 33 | 69 | 7 | 50 | 96 | 2 |
| meshgen | 19 | 8 | 15 | 62 | 19 | 7 |
| roads | 13 | 6 | 1 | 57 | 14 | 3 |
| roads::ground | 8 | 0 | 9 | 43 | 30 | 4 |
| world | 12 | 10 | 2 | 32 | 24 | 4 |
| story::data | 24 | 9 | 3 | 19 | 29 | 3 |
| docks | 3 | 15 | 1 | 33 | 8 | 0 |
| gfx | 13 | 1 | 0 | 20 | 3 | 1 |
| coats | 14 | 0 | 0 | 17 | 5 | 12 |
| gesture | 6 | 9 | 0 | 23 | 13 | 2 |
| plan | 5 | 2 | 1 | 19 | 10 | 2 |
| story::director | 3 | 2 | 6 | 21 | 30 | 1 |
| face | 4 | 0 | 14 | 19 | 10 | 1 |
| boxing | 5 | 3 | 0 | 17 | 15 | 1 |
| models | 2 | 4 | 2 | 20 | 2 | 0 |
| math | 1 | 2 | 0 | 20 | 0 | 0 |
| roads::layout | 10 | 0 | 1 | 10 | 27 | 0 |
| sim::cars | 4 | 1 | 2 | 16 | 18 | 0 |
| fight | 3 | 3 | 2 | 16 | 68 | 6 |
| ragdoll::fall | 3 | 0 | 1 | 15 | 12 | 2 |
| sim::people | 6 | 1 | 0 | 12 | 24 | 1 |
| jobs | 4 | 8 | 2 | 12 | 50 | 5 |
| sim::moves | 2 | 12 | 2 | 14 | 23 | 1 |
| gang | 2 | 2 | 3 | 13 | 39 | 3 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| stealth | 5 | 8 | 0 | 10 | 56 | 4 |
| jobs::catalog | 6 | 3 | 1 | 8 | 32 | 0 |
| roads::build | 2 | 0 | 3 | 12 | 4 | 0 |
| animals | 4 | 2 | 2 | 9 | 20 | 0 |
| record | 4 | 1 | 0 | 9 | 17 | 4 |
| roads::hill | 3 | 0 | 0 | 10 | 7 | 1 |
| fx | 2 | 0 | 5 | 10 | 20 | 0 |
| strays | 7 | 1 | 6 | 5 | 43 | 5 |
| crowd | 5 | 3 | 2 | 5 | 17 | 1 |
| prejudice | 3 | 2 | 2 | 7 | 20 | 4 |
| story::gen | 0 | 0 | 0 | 10 | 4 | 10 |
| ragdoll | 2 | 7 | 2 | 7 | 3 | 0 |
| story::mouth | 0 | 0 | 2 | 9 | 10 | 1 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| sim | 3 | 0 | 0 | 5 | 7 | 0 |
| sim::carry | 2 | 2 | 1 | 6 | 40 | 2 |
| roads::picture | 1 | 0 | 1 | 6 | 7 | 0 |
| signfont | 1 | 0 | 6 | 6 | 13 | 0 |
| story::check | 2 | 0 | 1 | 5 | 17 | 4 |
| town::graph | 0 | 1 | 12 | 7 | 129 | 0 |
| app | 1 | 0 | 0 | 5 | 11 | 1 |
| signals | 3 | 9 | 6 | 3 | 39 | 0 |
| town | 2 | 1 | 5 | 4 | 119 | 2 |
| driven | 1 | 0 | 0 | 4 | 4 | 0 |
| jobs::run | 0 | 1 | 0 | 5 | 15 | 0 |
| sim::hazards | 3 | 3 | 1 | 2 | 14 | 0 |
| town::signs | 0 | 0 | 4 | 5 | 10 | 0 |
| weather | 1 | 0 | 2 | 4 | 1 | 0 |
| bus | 0 | 2 | 2 | 4 | 9 | 0 |
| grid | 0 | 0 | 0 | 4 | 0 | 0 |
| story::places | 1 | 0 | 0 | 3 | 1 | 0 |
| render | 1 | 0 | 0 | 2 | 24 | 0 |
| sim::police | 2 | 1 | 0 | 1 | 6 | 0 |
| story::director::cut | 0 | 2 | 0 | 3 | 15 | 0 |
| town::far | 1 | 0 | 1 | 2 | 4 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 7 | 0 |
| render::stealthgfx | 0 | 1 | 0 | 2 | 1 | 0 |
| sun | 0 | 0 | 0 | 2 | 2 | 0 |
| app::commands | 0 | 0 | 0 | 1 | 7 | 0 |
| beasts | 0 | 12 | 13 | 1 | 30 | 0 |
| sim::camera | 1 | 0 | 1 | 0 | 4 | 0 |
| sim::parking | 0 | 4 | 2 | 1 | 31 | 1 |
| sim::rescue | 1 | 0 | 0 | 0 | 2 | 0 |
| sim::way | 0 | 0 | 0 | 1 | 3 | 0 |
| story | 0 | 1 | 0 | 1 | 8 | 0 |
| story::director::camera | 0 | 1 | 0 | 1 | 22 | 0 |
| story::director::stage | 0 | 2 | 0 | 1 | 16 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| app::photo | 0 | 1 | 1 | 0 | 1 | 0 |
| app::tests::told | 0 | 2 | 0 | 0 | 15 | 0 |
| busker | 0 | 1 | 0 | 0 | 11 | 0 |
| clocks | 0 | 5 | 1 | 0 | 34 | 0 |
| feature | 0 | 3 | 0 | 0 | 13 | 0 |
| garden | 0 | 7 | 1 | 0 | 29 | 0 |
| json | 0 | 1 | 0 | 0 | 8 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| radio | 0 | 1 | 0 | 0 | 4 | 0 |
| render::cars | 0 | 5 | 1 | 0 | 17 | 0 |
| render::clocks | 0 | 1 | 1 | 0 | 10 | 0 |
| render::doors | 0 | 1 | 1 | 0 | 5 | 0 |
| render::far | 0 | 1 | 0 | 0 | 6 | 0 |
| render::folk | 0 | 3 | 4 | 0 | 13 | 0 |
| render::lights | 0 | 0 | 0 | 0 | 4 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| render::people | 0 | 8 | 0 | 0 | 47 | 0 |
| render::signals | 0 | 1 | 1 | 0 | 5 | 0 |
| render::strays | 0 | 1 | 1 | 0 | 4 | 0 |
| render::telly | 0 | 1 | 2 | 0 | 8 | 0 |
| render::traps | 0 | 3 | 0 | 0 | 8 | 0 |
| roads::tests_height | 0 | 0 | 4 | 0 | 12 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 21 | 0 |
| sim::pops | 0 | 1 | 1 | 0 | 7 | 0 |
| sim::rngs | 0 | 1 | 0 | 0 | 3 | 0 |
| sim::traffic_tests | 0 | 3 | 2 | 0 | 6 | 0 |
| story::director::days | 0 | 2 | 2 | 0 | 25 | 0 |
| story::director::dip | 0 | 1 | 2 | 0 | 11 | 0 |
| story::director::sight | 0 | 2 | 0 | 0 | 27 | 0 |
| tex::allot | 0 | 21 | 3 | 0 | 27 | 0 |
| tex::decals | 0 | 3 | 6 | 0 | 20 | 0 |
| tex::dial | 0 | 0 | 3 | 0 | 8 | 0 |
| tex::fronts | 0 | 0 | 1 | 0 | 41 | 0 |
| tex::garage | 0 | 2 | 3 | 0 | 23 | 0 |
| tex::hedge | 0 | 18 | 5 | 0 | 24 | 0 |
| tex::limestone | 0 | 0 | 0 | 0 | 6 | 0 |
| tex::superstore | 0 | 6 | 2 | 0 | 14 | 0 |
| tex::works | 0 | 0 | 0 | 0 | 5 | 0 |
| town::camp | 0 | 0 | 0 | 0 | 17 | 0 |
| town::clocks | 0 | 0 | 1 | 0 | 18 | 0 |
| town::docks | 0 | 0 | 10 | 0 | 18 | 0 |
| town::dress | 0 | 0 | 0 | 0 | 5 | 0 |
| town::drystone | 0 | 0 | 4 | 0 | 5 | 0 |
| town::farm | 0 | 2 | 9 | 0 | 63 | 0 |
| town::furniture | 0 | 1 | 5 | 0 | 22 | 0 |
| town::gatehouse | 0 | 0 | 12 | 0 | 18 | 0 |
| town::graph::lxing | 0 | 0 | 7 | 0 | 9 | 0 |
| town::hedge | 0 | 2 | 3 | 0 | 29 | 0 |
| town::places | 0 | 0 | 3 | 0 | 51 | 0 |
| town::places::allot | 0 | 5 | 2 | 0 | 41 | 0 |
| town::pubs | 0 | 0 | 0 | 0 | 13 | 0 |
| town::quarry | 0 | 0 | 0 | 0 | 19 | 0 |
| town::rock | 0 | 3 | 0 | 0 | 26 | 0 |
| town::shopfronts | 0 | 0 | 0 | 0 | 11 | 0 |
| town::sitepave | 0 | 1 | 0 | 0 | 18 | 0 |
| town::stadium | 0 | 0 | 8 | 0 | 32 | 0 |
| town::station | 0 | 0 | 2 | 0 | 14 | 0 |
| town::superstore | 0 | 0 | 11 | 0 | 15 | 0 |
| town::works | 0 | 0 | 5 | 0 | 22 | 0 |

### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)

| struct | fields | pub fields | ambiguous names | ext. refs | ext. writes | files reading | files writing |
|---|---|---|---|---|---|---|---|
| meshgen::Vertex | 4 | 4 | 1 | 38 | 18 | 10 | 6 |
| gfx::Node | 13 | 10 | 7 | 20 | 0 | 4 | 0 |
| gfx::Scene | 7 | 3 | 1 | 12 | 8 | 6 | 4 |
| roads::hill::Crag | 8 | 8 | 0 | 12 | 0 | 2 | 0 |
| tex::TexOut | 8 | 8 | 3 | 12 | 4 | 5 | 4 |
| roads::hill::Hill | 12 | 7 | 4 | 6 | 0 | 2 | 0 |
| app::App | 24 | 9 | 5 | 4 | 3 | 2 | 2 |
| meshgen::Influence | 2 | 2 | 0 | 4 | 0 | 2 | 0 |
| gfx::Sprite | 9 | 9 | 8 | 3 | 0 | 1 | 0 |
| record::Page | 4 | 4 | 1 | 3 | 0 | 1 | 0 |
| record::RunRecord | 18 | 16 | 9 | 3 | 3 | 2 | 2 |
| signals::Phase | 4 | 4 | 2 | 3 | 0 | 2 | 0 |
| roads::ground::Deck | 8 | 1 | 0 | 2 | 0 | 2 | 0 |
| story::data::Word | 8 | 1 | 0 | 2 | 0 | 1 | 0 |
| crowd::Stay | 7 | 1 | 1 | 0 | 0 | 0 | 0 |
| face::Shape | 8 | 8 | 5 | 0 | 0 | 0 | 0 |
| fight::Venue | 4 | 1 | 1 | 0 | 0 | 0 | 0 |
| fight::Bout | 14 | 1 | 1 | 0 | 0 | 0 | 0 |
| gfx::Light | 5 | 5 | 5 | 0 | 0 | 0 | 0 |
| gfx::Skin | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
| gfx::Changes | 4 | 4 | 1 | 0 | 0 | 0 | 0 |
| gfx::Camera | 3 | 3 | 3 | 0 | 0 | 0 | 0 |
| jobs::catalog::Job | 36 | 1 | 0 | 0 | 0 | 0 | 0 |
| meshgen::MeshData | 4 | 4 | 4 | 0 | 0 | 0 | 0 |
| plan::Landmark | 5 | 1 | 1 | 0 | 0 | 0 | 0 |
| ragdoll::fall::Body | 11 | 11 | 9 | 0 | 0 | 0 | 0 |
| ragdoll::fall::Fall | 8 | 8 | 7 | 0 | 0 | 0 | 0 |
| roads::Edge | 13 | 1 | 1 | 0 | 0 | 0 | 0 |
| roads::layout::Water | 3 | 1 | 1 | 0 | 0 | 0 | 0 |
| roads::layout::Rail | 2 | 1 | 1 | 0 | 0 | 0 | 0 |

Total external field refs (unique names): 124; external writes: 36
- `app::App` most-touched fields: time_scale (2 refs/1 w/2 files), gfx (2 refs/2 w/2 files), keys (0 refs/0 w/0 files), pressed (0 refs/0 w/0 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- coats (12): CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, coloured, FACE, LEG, describe
- story::gen (10): TAKE_EXT, take_file, spoken, voice_script, actor_scripts, manifest, default_path, scenario, outputs, status_lines
- meshgen (7): Influence, cuboid_rep, parse_hwm, PERSON_CAST, CAST_OWN, FOLK_WALKERS, HORSE_MORE_PNG
- fight (6): Venue, watchers, fight_json, boxing_snapshot, box_command, v3z
- jobs (5): reset_progress, job_approach, grant, jobs_json, jobs_snapshot
- strays (5): COAT_BRINDLE, COAT_GREY, Haunt, haunts, Pack
- prejudice (4): Search, prej_json, prej_snapshot, prej_command
- record (4): MIN_PAGES, hurt_total, killed_total, demo
- roads::ground (4): BeckSpan, beck_span_half, beck_depth, FAR_SQUARE
- stealth (4): Aware, stealth_json, stealth_snapshot, stealth_command
- story::check (4): Needed, errors_in, take_timing, take_lengths
- world (4): MAX_I, LANE, terrain, solid_at
- gang (3): gang_json, gang_snapshot, gang_command
- roads (3): chaikin, junction_rim, junction_rim_where
- story::data (3): Cue, PropDef, Opt
- gesture (2): STRUM_BPM, TAB_LEN
- plan (2): takes_block, cells_outside
- ragdoll::fall (2): FALL, kneel
- sim::carry (2): gear_overlap, gear_gap
- tex (2): PHOTO, sun_dir
- town (2): park_trees, hedge_trees
- app (1): MPH
- boxing (1): REACT
- crowd (1): busking
- face (1): TALK_JAW
- gfx (1): is_live
- roads::hill (1): smax
- sim::moves (1): moves_snapshot
- sim::parking (1): TIRED_COLORS
- sim::people (1): FOLK_LOOK
- story::director (1): scene_id
- story::mouth (1): RATE

## Public surface check (generated by pubcheck.py)

Top-level items `pub`: 292 of 948 (31%; target 55%). `pub` items named nowhere outside their file: 101 (target 40). A target is missed.

`pub` top-level items no client names (239): they are `pub` only for other core modules, or as the type of a `pub` field or result a client reaches.

- core/src/story/data.rs (22): Issue, Look, Word, Cue, Frame, Pose, PropDef, Cond, Effect, Verb, StageDef, Line, Opt, DItem, CamMove, Shot, Ev, Cut, Need, Start, Story, Seg
- core/src/js.rs (18): K_S, K_A, K_D, K_SHIFT, K_SPACE, K_FIRE, K_USE, K_1, K_2, K_3, K_4, K_CANCEL, K_ROLL_R, K_ROLL_F, K_LOCK, K_SLIP, K_SHOVE, K_HOLSTER
- core/src/meshgen.rs (18): Vertex, TriangleDefinition, Influence, Geo, Model, Bone, CAST_OWN, CAST_MORE, FOLK_COUNT, FOLK_PENSIONER, FOLK_MUM, FOLK_POSTIE, FOLK_HEADSCARF, FOLK_GOTH, FOLK_BUSKER, PropModel, Parts, Slider
- core/src/tex.rs (14): TexOut, T_PRISON_STONE, T_QUAY_GRANITE, T_RENDER, T_CORRUG_RUST, T_BLOCK, T_PANEL, T_FOLK_PROP, T_CRAG, T_SEATS, T_PITCH, HORSE_MORE, T_HOLDER, T_TOWER
- core/src/coats.rs (13): BAY, SKEWBALD, GREY, CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, COATS, Marks
- core/src/world.rs (12): LANE, District, CellKind, Collider, Obb, PropKind, PropSpawn, HorseSpot, SheepSpot, CourseSpot, Cell, World
- core/src/roads/layout.rs (9): Pattern, District, Area, Rise, Place, Rail, Layout, Land, PlotKind
- core/src/roads.rs (7): Class, NodeKind, Edge, Hit, Surface, Plot, Net
- core/src/roads/ground.rs (7): Deck, BECK_PARAPET, BECK_PARAPET_H, BeckSpan, PARAPET_H, Flow, Body
- core/src/strays.rs (7): COAT_TERRIER, COAT_GREY, Haunt, Act, Stray, Pack, Strays
- core/src/gesture.rs (6): Perform, Body, Tab, HandRig, pose_hand, Puppets
- core/src/jobs/catalog.rs (6): JobKind, Mode, Act, Stage, Job, Board
- core/src/sim/people.rs (6): BoardStage, Board, BoardView, HKind, Human, Player
- core/src/boxing.rs (5): Move, Hit, Style, Fighter, BoxPose
- core/src/crowd.rs (5): Act, Kit, Spot, Crowd, Stay
- core/src/animals.rs (4): Horse, Sheep, CoursePhase, Course
- core/src/face.rs (4): Shape, Viseme, Rig, Want
- core/src/jobs.rs (4): RiderState, LoadView, Row, Jobs
- core/src/plan.rs (4): H, Use, Landmark, Plan
- core/src/record.rs (4): Harm, MIN_PAGES, Page, RunRecord
- core/src/sim/cars.rs (4): CarKind, Driver, Ai, Car
- core/src/docks.rs (3): Spot, Room, Lighting
- core/src/fight.rs (3): Venue, Bout, Boxing
- core/src/prejudice.rs (3): Search, Shop, Prejudice
- core/src/ragdoll/fall.rs (3): FallKind, Body, Fall
- core/src/roads/hill.rs (3): Crag, Cover, Hill
- core/src/roads/patterns.rs (3): Theme, GridOpt, RingOpt
- core/src/signals.rs (3): Aspect, Phase, Closings
- core/src/sim.rs (3): Input, Fx, Sim
- core/src/sim/hazards.rs (3): PickKind, Pickup, Prop
- core/src/stealth.rs (3): Aware, NoiseKind, Stealth
- core/src/story/director.rs (3): State, Out, Director
- core/src/gang.rs (2): Front, Gang
- core/src/gfx.rs (2): H, Camera
- core/src/models.rs (2): tab_geo, lighter_geo
- core/src/ragdoll.rs (2): CarSnap, Ragdoll
- core/src/sim/carry.rs (2): Capsule, Give
- core/src/sim/moves.rs (2): Move, Moves
- core/src/story/check.rs (2): Needed, Report
- core/src/town.rs (2): Land, Pasture
- core/src/driven.rs (1): Driven
- core/src/fx.rs (1): Effects
- core/src/render/fightgfx.rs (1): Extra
- core/src/roads/build.rs (1): Ctx
- core/src/roads/spots.rs (1): Spot
- core/src/sim/camera.rs (1): Cam
- core/src/sim/police.rs (1): StoryHold
- core/src/sim/rescue.rs (1): Rescues
- core/src/story/places.rs (1): Spot
- core/src/town/far.rs (1): FarCell
- core/src/weather.rs (1): Cap

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 294 | 26 | 2 | 7 | 1 | 288 |  |
| App | 11 | 1 | 2 | 4 | 1 | 8 |  |
| Render | 13 | 1 | 3 | 7 | 3 | 5 | prop_surfs, sync_props; apply_fx, sync_effects |
| Director | 32 | 1 | 5 | 13 | 1 | 20 |  |
| Gen | 100 | 5 | 2 | 6 | 2 | 94 | sign, sign_face |
| World | 15 | 1 | 1 | 8 | 2 | 6 | collide_circle, collide_circle_at, collide_circle_boxes |
| Net | 42 | 2 | 2 | 10 | 4 | 28 | door, kerb, out, pave; turn, turn_back; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

fight.rs (45), strays.rs (25), jobs.rs (23), stealth.rs (21), gang.rs (19), jobs/run.rs (19), sim/people.rs (16), prejudice.rs (14), sim/cars.rs (13), sim/hazards.rs (13), sim/carry.rs (12), animals.rs (11), sim.rs (11), sim/graph.rs (10), sim/moves.rs (8), driven.rs (7), sim/police.rs (6), crowd.rs (5), sim/parking.rs (5), bus.rs (3), sim/pops.rs (3), garden.rs (1), sim/camera.rs (1), sim/rescue.rs (1), sim/rngs.rs (1), sim/way.rs (1)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| town/graph.rs | 103 | 15 | 1 | 14 | 86% |  |
| fight.rs | 78 | 12 | 1 | 11 | 86% |  |
| tex.rs | 100 | 31 | 2 | 27 | 66% | photo_line, photo_png, tile_m |
| town.rs | 98 | 8 | 1 | 7 | 93% |  |
| meshgen.rs | 67 | 25 | 4 | 19 | 21% | file, hwm_tangents, mend_normals / col, glass, gloss / car_file, car_info, car_models |
| town/farm.rs | 55 | 13 | 1 | 12 | 78% |  |
| town/places.rs | 42 | 8 | 2 | 5 | 74% | scrap_floor, scrap_stacks, shell_bounds |
| render.rs | 22 | 7 | 1 | 5 | 68% |  |
| render/people.rs | 32 | 15 | 2 | 11 | 38% | blend, pose_helpers, pose_ragdoll |
| roads/ground.rs | 53 | 11 | 1 | 10 | 81% |  |
| jobs.rs | 48 | 11 | 4 | 6 | 58% | close_board, hint_due, lost / board_put, board_spawn, default / banner, clocks, fresh_start |
| stealth.rs | 57 | 15 | 1 | 11 | 70% |  |
| strays.rs | 40 | 10 | 1 | 8 | 75% |  |
| story/director.rs | 48 | 16 | 1 | 15 | 69% |  |
| story/data.rs | 40 | 21 | 2 | 13 | 22% | parse_cast, parse_music, parse_rules |
| sim/moves.rs | 21 | 10 | 2 | 8 | 33% | default, foot, footing |
| roads/layout.rs | 32 | 12 | 2 | 9 | 53% | parse, pt, site_half |
| animals.rs | 22 | 4 | 1 | 3 | 86% |  |
| gang.rs | 50 | 8 | 1 | 6 | 84% |  |
| tex/fronts.rs | 38 | 25 | 2 | 23 | 29% | bookies_b, bookies_c, frosted |
| boxing.rs | 23 | 6 | 1 | 4 | 74% |  |
| crowd.rs | 17 | 4 | 2 | 2 | 53% | at, ground_spots, market_stall |
| sim/people.rs | 27 | 6 | 2 | 3 | 56% | board_view, door_open, duration |
| sim/cars.rs | 27 | 10 | 2 | 6 | 52% | door_local, passenger_local, seat_local |
| sim/carry.rs | 36 | 5 | 1 | 4 | 89% |  |
| world.rs | 48 | 20 | 3 | 13 | 29% | lattice, rugged_proc, ruggedness / cast_sphere, ensure, near |
| jobs/catalog.rs | 36 | 25 | 2 | 18 | 11% | find_plot, find_plots, lot_name |
| story/director/stage.rs | 15 | 5 | 1 | 4 | 73% |  |
| town/hedge.rs | 24 | 9 | 1 | 8 | 67% |  |
| beasts.rs | 22 | 7 | 1 | 6 | 73% |  |
| town/places/allot.rs | 32 | 24 | 2 | 21 | 16% | pt, rect, x |
| roads.rs | 75 | 11 | 1 | 9 | 85% |  |
| town/stadium.rs | 24 | 9 | 2 | 7 | 54% | ends, on_land, turnstile_block |
| gesture.rs | 20 | 9 | 1 | 8 | 60% |  |
| story/check.rs | 21 | 10 | 1 | 6 | 43% |  |
| fx.rs | 22 | 14 | 1 | 9 | 23% |  |
| jobs/run.rs | 19 | 6 | 1 | 5 | 74% |  |
| face.rs | 17 | 8 | 1 | 5 | 47% |  |
| prejudice.rs | 24 | 7 | 1 | 6 | 75% |  |
| sim/parking.rs | 26 | 9 | 2 | 6 | 58% | before_lens, kept_clear, seg_d |
| town/docks.rs | 17 | 12 | 1 | 9 | 24% |  |
| story/director/cut.rs | 16 | 5 | 1 | 3 | 69% |  |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| town/works.rs | 15 | 5 | 1 | 4 | 73% |  |
| story/director/sight.rs | 25 | 4 | 2 | 1 | 68% | clear, leave_behind, left_at |
| gfx.rs | 20 | 10 | 1 | 8 | 50% |  |
| clocks.rs | 24 | 9 | 1 | 7 | 62% |  |
| tex/hedge.rs | 18 | 13 | 1 | 10 | 22% |  |
| town/rock.rs | 22 | 5 | 1 | 3 | 77% |  |
| sim/graph.rs | 21 | 3 | 1 | 2 | 90% |  |
| town/furniture.rs | 18 | 5 | 1 | 3 | 72% |  |
| ragdoll/fall.rs | 24 | 4 | 1 | 2 | 83% |  |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| tex/allot.rs | 23 | 22 | 0 | 21 | 9% |  |
| town/quarry.rs | 17 | 5 | 1 | 4 | 76% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15407, land, moor |
| tex/garage.rs | 17 | 10 | 1 | 8 | 41% |  |
| record.rs | 21 | 10 | 1 | 8 | 52% |  |
| signals.rs | 30 | 11 | 2 | 7 | 53% | barrier_back, reach, sin |
| garden.rs | 18 | 8 | 2 | 5 | 44% | goals_of, telly, wander |
| story/director/days.rs | 19 | 4 | 1 | 3 | 84% |  |
| roads/hill.rs | 16 | 3 | 1 | 2 | 88% |  |
| models.rs | 16 | 13 | 1 | 11 | 19% |  |
| js.rs | 35 | 35 | 0 | 35 | 3% |  |
| math.rs | 20 | 13 | 2 | 10 | 25% | hash, keyed, named |

### Who touches `Sim`'s fields (files other than Sim's own; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| fight.rs | 16 | 455 | 118 | boxing:206, player:94, humans:79, fx:23, world:12, rngs:10, cam:7, cars:4 |
| stealth.rs | 10 | 269 | 94 | stealth:125, player:60, fx:22, boxing:15, world:12, time:12, humans:12, cars:5 |
| gang.rs | 17 | 193 | 45 | gang:77, cars:28, player:23, boxing:16, humans:15, world:7, fx:6, rngs:4 |
| jobs.rs | 12 | 153 | 66 | jobs:90, player:28, cars:16, fx:6, cam:4, discovered:3, world:1, pickups:1 |
| prejudice.rs | 11 | 152 | 60 | prej:61, player:27, humans:19, fx:15, boxing:9, cars:7, heat:6, world:5 |
| jobs/run.rs | 12 | 132 | 51 | jobs:36, player:34, cars:30, fx:12, props:6, world:4, pickups:4, humans:2 |
| story/director/stage.rs | 13 | 119 | 42 | player:51, jobs:19, cars:14, boxing:12, humans:9, keep_clear:4, fx:3, world:2 |
| animals.rs | 15 | 109 | 27 | player:24, horses:23, sheep:19, courses:7, world:6, cars:6, cam:6, trap_max:4 |
| app/commands.rs | 9 | 97 | 47 | player:58, cars:12, cam:10, humans:9, sheep:3, courses:2, world:1, heat:1 |
| app.rs | 22 | 86 | 13 | cam:17, player:14, cars:10, heat:7, heli:6, humans:4, world:3, pops:3 |
| strays.rs | 13 | 84 | 11 | strays:26, player:24, world:13, cars:6, cam:6, keep_clear:2, humans:1, props:1 |
| story/director.rs | 12 | 78 | 35 | player:20, cars:13, jobs:11, fx:10, humans:8, cam:5, world:3, boxing:3 |
| sim/carry.rs | 8 | 64 | 10 | humans:30, player:25, world:4, rngs:1, time:1, cars:1, props:1, crowd:1 |
| story/director/sight.rs | 10 | 61 | 19 | humans:15, player:14, cars:13, closed:4, world:3, props:3, cam:3, jobs:3 |
| sim/moves.rs | 7 | 50 | 9 | player:24, cars:7, world:6, cam:6, fx:4, time:2, boxing:1 |
| crowd.rs | 8 | 48 | 8 | crowd:20, rngs:8, humans:6, world:4, hour:4, time:3, player:2, cars:1 |
| sim/graph.rs | 9 | 44 | 5 | rngs:18, cars:6, humans:6, player:4, closed:4, time:3, world:1, closings:1 |
| story/director/cut.rs | 8 | 43 | 14 | player:25, humans:7, cars:4, props:2, record:2, world:1, acting:1, driven:1 |
| sim/parking.rs | 5 | 38 | 9 | cars:18, parking:13, player:4, world:2, props:1 |
| sim/pops.rs | 11 | 37 | 8 | pops:15, cam:6, player:4, time:3, cars:2, view:2, humans:1, props:1 |
| render/people.rs | 7 | 32 | 0 | player:15, cam:7, boxing:4, cars:3, humans:1, acting:1, gang:1 |
| app/photo.rs | 8 | 29 | 20 | cam:18, player:4, parking:2, cars:1, humans:1, sheep:1, courses:1, strays:1 |
| gesture.rs | 4 | 27 | 7 | player:12, humans:8, cam:5, acting:2 |
| driven.rs | 3 | 26 | 12 | cars:10, driven:9, player:7 |
| render.rs | 10 | 22 | 1 | cam:9, world:4, fx:2, player:1, cars:1, rockets:1, pickups:1, props:1 |
| sim/traffic_tests.rs | 4 | 20 | 0 | cars:15, time:2, humans:2, world:1 |
| story/director/camera.rs | 5 | 19 | 0 | player:10, cars:4, world:3, humans:1, horses:1 |
| garden.rs | 7 | 13 | 1 | time:2, garden:2, player:2, humans:2, cam:2, hour:2, crowd:1 |
| clocks.rs | 5 | 12 | 4 | player:4, finds:3, time:2, fx:2, jobs:1 |
| signals.rs | 4 | 11 | 0 | player:4, time:3, closings:3, cars:1 |
| render/stealthgfx.rs | 2 | 10 | 0 | stealth:8, player:2 |
| story/director/days.rs | 3 | 10 | 6 | jobs:6, player:2, prompt:2 |
| bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rngs:1 |
| render/cars.rs | 5 | 9 | 0 | cars:3, player:2, heat:2, cam:1, driven:1 |
| record.rs | 4 | 7 | 1 | record:4, jobs:1, boxing:1, prej:1 |
| render/traps.rs | 5 | 7 | 0 | player:2, cam:2, horses:1, sheep:1, courses:1 |
| busker.rs | 3 | 5 | 0 | player:2, cam:2, crowd:1 |
| story/director/dip.rs | 3 | 5 | 1 | player:2, cars:2, jobs:1 |
| render/clocks.rs | 2 | 4 | 0 | time:3, cam:1 |
| sim/rescue.rs | 3 | 4 | 3 | rescues:2, player:1, cars:1 |
| render/far.rs | 2 | 3 | 0 | player:2, world:1 |
| render/fightgfx.rs | 3 | 3 | 0 | world:1, cam:1, prej:1 |
| sim/way.rs | 1 | 3 | 0 | world:3 |
| radio.rs | 2 | 2 | 0 | player:1, cars:1 |
| render/doors.rs | 2 | 2 | 0 | player:1, humans:1 |
| render/folk.rs | 2 | 2 | 0 | humans:1, crowd:1 |
| render/lights.rs | 2 | 2 | 0 | cam:1, stealth:1 |
| render/signals.rs | 2 | 2 | 0 | time:1, closings:1 |
| sim/rngs.rs | 2 | 2 | 2 | rngs:1, strays:1 |
| story.rs | 2 | 2 | 1 | player:1, jobs:1 |
| story/data.rs | 2 | 2 | 2 | props:1, hour:1 |
| render/strays.rs | 1 | 1 | 0 | strays:1 |
| render/telly.rs | 1 | 1 | 0 | hour:1 |

Sim fields by number of other files touching them: player:41, cars:32, world:26, humans:24, cam:24, jobs:15, time:14, fx:13, props:12, boxing:11, heat:9, rngs:8, hour:7, crowd:7, gang:7, story:6, strays:6, record:6, horses:5, sheep:5, acting:5, prej:5, pickups:4, courses:4, closed:4, view:4, driven:4, stealth:4, closings:3, keep_clear:3, parking:3, heli:2, rescues:2, prompt:2, discovered:2, pops:2, finds:2, rockets:1, skid:1, kept:1, district:1, force_trap:1, trap_seen:1, trap_max:1, trap_cam:1, trap_pops:1, garden:1

Sim: 56 fields; touched from 53 other files; 2620 external refs, 755 external writes (Sim's own files: sim.rs, sim/camera.rs, sim/cars.rs, sim/hazards.rs, sim/people.rs, sim/police.rs; counting every file but sim.rs as outside: 932).

## Complexity (generated by complexity.py)

core non-test functions: 2622; LOC median 9, p90 48, p99 161, max 430

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 1425 | 13% |
| 11-25 | 654 | 21% |
| 26-50 | 298 | 21% |
| 51-100 | 179 | 23% |
| 101-200 | 48 | 12% |
| 201-... | 18 | 10% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| story/check.rs | check | 327 | 430 | 194 | 9 | 18 | 7 |
| sim/moves.rs | foot | 292 | 410 | 129 | 5 | 5 | 68 |
| strays.rs | pack_step | 568 | 384 | 152 | 10 | 7 | 68 |
| roads/build.rs | planarize | 239 | 361 | 111 | 7 | 3 | 16 |
| app/commands.rs | command | 176 | 333 | 145 | 5 | 42 | 48 |
| jobs/catalog.rs | build_job | 611 | 319 | 69 | 4 | 13 | 143 |
| sim/cars.rs | car_ai | 493 | 287 | 114 | 6 | 2 | 81 |
| render/people.rs | pose_human | 694 | 282 | 94 | 4 | 3 | 141 |
| town/graph.rs | node_surface | 1264 | 270 | 75 | 7 | 4 | 96 |
| boxing.rs | pose | 602 | 262 | 60 | 4 | 6 | 275 |
| stealth.rs | update_guards | 949 | 251 | 87 | 7 | 6 | 32 |
| story/gen.rs | scenario | 243 | 240 | 45 | 8 | 13 | 11 |
| town/station.rs | station | 141 | 233 | 26 | 4 | 0 | 342 |
| town/graph.rs | edge_surface | 897 | 232 | 102 | 6 | 6 | 104 |
| story/director/stage.rs | tick | 577 | 226 | 100 | 7 | 13 | 15 |
| fx.rs | update | 451 | 224 | 53 | 6 | 6 | 119 |
| sim.rs | step | 508 | 205 | 60 | 5 | 0 | 18 |
| story/data.rs | parse_scene | 1069 | 203 | 106 | 8 | 25 | 0 |
| fight.rs | fighter_update | 1033 | 185 | 102 | 8 | 4 | 64 |
| roads/picture.rs | render | 191 | 182 | 96 | 6 | 10 | 38 |
| animals.rs | update_animals | 394 | 178 | 64 | 5 | 0 | 71 |
| tex/garage.rs | paint_door | 238 | 176 | 37 | 6 | 4 | 164 |
| story/director/stage.rs | enter | 339 | 175 | 66 | 7 | 18 | 9 |
| render.rs | new | 264 | 167 | 7 | 3 | 0 | 82 |
| roads/ground.rs | new | 355 | 164 | 42 | 4 | 4 | 13 |
| story/director/cut.rs | cut_advance | 104 | 162 | 64 | 6 | 18 | 1 |
| jobs/run.rs | job_tick | 214 | 161 | 85 | 4 | 7 | 10 |
| render/cars.rs | sync_cars | 547 | 161 | 75 | 5 | 3 | 10 |
| crowd.rs | place_spots | 172 | 158 | 58 | 5 | 15 | 178 |
| fight.rs | box_command | 2002 | 156 | 49 | 5 | 13 | 18 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| signfont.rs | glyph_of | 75 |
| tex.rs | generate | 52 |
| app/commands.rs | command | 42 |
| tex.rs | tile_m | 38 |
| story/data.rs | parse_scene | 25 |
| town/dress.rs | front_light | 25 |
| story/data.rs | parse_effects | 24 |
| story/director.rs | apply | 23 |
| gesture.rs | body | 22 |
| story/data.rs | parse_stage | 22 |
| story/data.rs | name | 20 |
| story/data.rs | parse_event | 20 |

Functions nested 7+ braces deep: 17; with > 100 decision points: 9; > 50: 33

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 24598; named `const` items: 1159 (ratio 21:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| town/places.rs | 1259 | 2134 | 169 | 9 | 17 | 236 |
| tex/fronts.rs | 920 | 1509 | 164 | 3 | 3 | 186 |
| town/farm.rs | 1383 | 1447 | 105 | 12 | 12 | 243 |
| tex.rs | 1807 | 1446 | 80 | 145 | 9 | 204 |
| town/graph.rs | 3104 | 1036 | 33 | 38 | 38 | 261 |
| town.rs | 1502 | 888 | 59 | 28 | 17 | 281 |
| town/stadium.rs | 607 | 658 | 108 | 15 | 10 | 262 |
| town/docks.rs | 486 | 648 | 133 | 11 | 5 | 219 |
| tex/superstore.rs | 408 | 601 | 147 | 13 | 3 | 182 |
| town/works.rs | 464 | 592 | 128 | 12 | 1 | 176 |
| town/places/allot.rs | 703 | 561 | 80 | 12 | 8 | 245 |
| town/camp.rs | 328 | 503 | 153 | 3 | 6 | 224 |
| signfont.rs | 271 | 454 | 168 | 9 | 2 | 166 |
| town/pubs.rs | 302 | 400 | 132 | 0 | 1 | 168 |
| boxing.rs | 699 | 399 | 57 | 9 | 11 | 230 |
| beasts.rs | 651 | 398 | 61 | 19 | 5 | 250 |
| town/station.rs | 358 | 385 | 108 | 6 | 4 | 208 |
| fx.rs | 572 | 379 | 66 | 8 | 13 | 268 |
| gesture.rs | 606 | 357 | 59 | 21 | 9 | 258 |
| tex/allot.rs | 418 | 355 | 85 | 27 | 1 | 180 |
| tex/hedge.rs | 435 | 352 | 81 | 27 | 6 | 176 |
| ragdoll/fall.rs | 291 | 351 | 121 | 2 | 19 | 212 |
| models.rs | 224 | 324 | 145 | 13 | 1 | 174 |
| crowd.rs | 672 | 323 | 48 | 10 | 12 | 220 |
| fight.rs | 1894 | 307 | 16 | 6 | 27 | 530 |

Lines over 160 characters: 742 of 64339 code lines (1.2%).
Files over 1000 code lines: 13 (town/graph.rs 3104, fight.rs 1894, tex.rs 1807, town.rs 1502, town/farm.rs 1383, town/places.rs 1259, stealth.rs 1228, strays.rs 1207, story/director.rs 1159, render/people.rs 1112, story/data.rs 1110, roads/ground.rs 1083, meshgen.rs 1060); they hold 29% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::commands`: 54; README command rows: 54; scenario files: 165

- commands not documented in README: none
- README rows that are no command: none
- runner steps that hide a command (it never reaches the game): none
- scenario ops neither harness-native nor a command (a run fails "unknown step"): none
- arms never used by any scenario: ['bolt', 'prej', 'way']

### Snapshot fields

Keys produced by the 21 snapshot functions: 302 (+25 from the page, main.js). Keys the scenarios assert on: 198. README-documented: 293 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): none
- produced but never asserted anywhere: 129 (air_h, alerted, armor, blown, boarding, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_guard, box_foe_stamina, box_guard, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, cam_yaw, car_mph, clock, clocks_d, clocks_gain, clocks_tick, crossing_boom, crossing_dist, crossings_closed_cars, detect, dodge, dog_kmh, dogs_on, g0_dist, g0_lz, g1_cause, g1_dist ...)
- produced but not in README: ['g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'hud_overlap', 'radio_caption', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_quiet', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol', 'score_cue', 'score_on', 'score_playing']
- documented in README but not produced: ['car_ai', 'chore_core', 'graze_ok', 'jobs_overview', 'nothing_pops_in_near_the_camera_across_the_tiles', 'red_amber'] (heuristic: only names that look like fields)
- produced by more than one function (later key silently wins in JSON.parse): none

### window.hw bridge (js.rs extern fns vs main.js)

Rust imports 30 functions from `window.hw`; main.js defines 30.
- imported by Rust but not defined in main.js (a wasm-bindgen import that throws at call time): none
- defined in main.js but not imported: none

### Key bits (js.rs K_* and the table js::KEYS, which main.js builds its key map and hwTest.bits from)

- K_* constants: 22; hwTest.bits: 22
- bits in hwTest with no K_* constant (used via numeric literals or not at all): []
- K_* bits not drivable from a scenario: none

### HUD string

`App::hud` writes a JSON object with 19 named fields; main.js reads positional `f[N]` indexes: none.


### Registration points: shared hub files a gameplay feature has to be wired into

| feature | hub files touched (of 9) | which |
|---|---|---|
| gang | 7 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, README.md |
| prejudice | 5 | sim.rs, render.rs, lib.rs, main.js, README.md |
| boxing | 8 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, README.md |
| moves | 7 | sim.rs, app.rs, render.rs, js.rs, director.rs, main.js, README.md |
| fx | 7 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, README.md |
| story | 8 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, README.md |
| jobs | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| radio | 7 | app.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |

Mean: 7.2 hub files per feature.

Counting code only (no comments; for Rust no tests):

| feature | hub files touched (of 9) | which |
|---|---|---|
| gang | 6 | sim.rs, app.rs, lib.rs, director.rs, main.js, README.md |
| prejudice | 3 | sim.rs, lib.rs, README.md |
| boxing | 6 | sim.rs, app.rs, lib.rs, director.rs, main.js, README.md |
| moves | 5 | sim.rs, app.rs, render.rs, main.js, README.md |
| fx | 7 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, README.md |
| story | 7 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, README.md |
| jobs | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| radio | 4 | lib.rs, main.js, hw.mjs, README.md |

Mean, code only: 5.8 hub files per feature.

## Tests (generated by tests.py)

core #[test] functions: 354 (17 #[ignore]d: reports/pictures run by hand). 185 (52%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 169 test a module through its own API.
Modules with no tests: 50 holding 16082 of 60369 code lines (27%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| story::data | 1110 | 0 | 0 | 0 | 0 | 0.0 |
| tex::fronts | 920 | 0 | 0 | 0 | 0 | 0.0 |
| story::check | 755 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::allot | 703 | 0 | 0 | 0 | 0 | 0.0 |
| beasts | 651 | 0 | 0 | 0 | 0 | 0.0 |
| town::stadium | 607 | 0 | 0 | 0 | 0 | 0.0 |
| roads::patterns | 576 | 0 | 0 | 0 | 0 | 0.0 |
| roads::build | 557 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::sight | 501 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 486 | 0 | 0 | 0 | 0 | 0.0 |
| app::commands | 477 | 0 | 0 | 0 | 0 | 0.0 |
| story::gen | 475 | 0 | 0 | 0 | 0 | 0.0 |
| town::works | 464 | 0 | 0 | 0 | 0 | 0.0 |
| tex::hedge | 435 | 0 | 0 | 0 | 0 | 0.0 |
| sim::graph | 421 | 0 | 0 | 0 | 0 | 0.0 |
| tex::allot | 418 | 0 | 0 | 0 | 0 | 0.0 |
| tex::superstore | 408 | 0 | 0 | 0 | 0 | 0.0 |
| tex::decals | 385 | 0 | 0 | 0 | 0 | 0.0 |
| town::quarry | 364 | 0 | 0 | 0 | 0 | 0.0 |
| roads::picture | 359 | 0 | 0 | 0 | 0 | 0.0 |
| tex::garage | 359 | 0 | 0 | 0 | 0 | 0.0 |
| town::station | 358 | 0 | 0 | 0 | 0 | 0.0 |
| town::camp | 328 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::days | 305 | 0 | 0 | 0 | 0 | 0.0 |
| town::gatehouse | 304 | 0 | 0 | 0 | 0 | 0.0 |
| town::pubs | 302 | 0 | 0 | 0 | 0 | 0.0 |
| town::clocks | 278 | 0 | 0 | 0 | 0 | 0.0 |
| town::sitepave | 246 | 0 | 0 | 0 | 0 | 0.0 |
| models | 224 | 0 | 0 | 0 | 0 | 0.0 |
| app::tests::told | 219 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 206 | 0 | 0 | 0 | 0 | 0.0 |
| render::telly | 177 | 0 | 0 | 0 | 0 | 0.0 |
| tex::limestone | 171 | 0 | 0 | 0 | 0 | 0.0 |
| town::drystone | 155 | 0 | 0 | 0 | 0 | 0.0 |
| tex::works | 153 | 0 | 0 | 0 | 0 | 0.0 |
| render::signals | 133 | 0 | 0 | 0 | 0 | 0.0 |
| tex::dial | 131 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 105 | 0 | 0 | 0 | 0 | 0.0 |
| math | 103 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::dip | 97 | 0 | 0 | 0 | 0 | 0.0 |
| app::photo | 94 | 0 | 0 | 0 | 0 | 0.0 |
| roads::spots | 90 | 0 | 0 | 0 | 0 | 0.0 |
| render::strays | 75 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 74 | 0 | 0 | 0 | 0 | 0.0 |
| feature | 67 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 66 | 0 | 0 | 0 | 0 | 0.0 |
| render::doors | 57 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 47 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 45 | 0 | 0 | 0 | 0 | 0.0 |
| story::places | 41 | 0 | 0 | 0 | 0 | 0.0 |
| radio | 27 | 0 | 0 | 0 | 0 | 0.0 |
| sun | 11 | 0 | 0 | 0 | 0 | 0.0 |
| grid | 10 | 0 | 0 | 0 | 0 | 0.0 |
| sim | 3485 | 27 | 0 | 26 | 901 | 7.7 |
| town::graph | 3104 | 20 | 3 | 1 | 980 | 6.4 |
| story::director | 2835 | 33 | 0 | 33 | 1350 | 11.6 |
| render | 2748 | 12 | 0 | 6 | 562 | 4.4 |
| jobs | 2293 | 21 | 1 | 14 | 516 | 9.2 |
| fight | 1894 | 11 | 0 | 9 | 343 | 5.8 |
| tex | 1807 | 2 | 1 | 0 | 143 | 1.1 |
| town | 1502 | 1 | 0 | 0 | 18 | 0.7 |
| town::farm | 1383 | 2 | 0 | 0 | 49 | 1.4 |
| town::places | 1259 | 4 | 0 | 0 | 134 | 3.2 |
| stealth | 1228 | 7 | 0 | 3 | 131 | 5.7 |
| strays | 1207 | 10 | 2 | 10 | 328 | 8.3 |
| roads::ground | 1083 | 1 | 0 | 0 | 115 | 0.9 |
| meshgen | 1060 | 10 | 0 | 0 | 358 | 9.4 |
| roads::layout | 943 | 4 | 0 | 0 | 85 | 4.2 |
| sim::moves | 816 | 10 | 1 | 10 | 294 | 12.3 |
| gang | 810 | 5 | 0 | 4 | 150 | 6.2 |
| roads | 790 | 13 | 1 | 5 | 404 | 16.5 |
| world | 780 | 4 | 1 | 1 | 86 | 5.1 |
| animals | 699 | 5 | 0 | 5 | 203 | 7.2 |
| boxing | 699 | 7 | 0 | 0 | 232 | 10.0 |
| town::hedge | 674 | 2 | 0 | 0 | 41 | 3.0 |
| crowd | 672 | 5 | 0 | 4 | 166 | 7.4 |
| gesture | 606 | 2 | 0 | 0 | 24 | 3.3 |
| fx | 572 | 2 | 0 | 0 | 68 | 3.5 |
| sim::carry | 519 | 5 | 0 | 4 | 265 | 9.6 |
| prejudice | 499 | 4 | 0 | 3 | 108 | 8.0 |
| face | 427 | 3 | 0 | 0 | 67 | 7.0 |
| app | 423 | 11 | 2 | 10 | 508 | 26.0 |
| sim::parking | 416 | 9 | 2 | 7 | 387 | 21.6 |
| town::rock | 410 | 2 | 0 | 1 | 83 | 4.9 |
| plan | 401 | 3 | 0 | 0 | 43 | 7.5 |
| record | 382 | 8 | 0 | 2 | 178 | 20.9 |
| signals | 345 | 4 | 0 | 1 | 105 | 11.6 |
| town::furniture | 322 | 2 | 1 | 2 | 127 | 6.2 |
| clocks | 317 | 4 | 0 | 2 | 89 | 12.6 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| town::signs | 305 | 1 | 0 | 0 | 28 | 3.3 |
| ragdoll::fall | 291 | 3 | 0 | 0 | 62 | 10.3 |
| signfont | 271 | 2 | 0 | 0 | 29 | 7.4 |
| sim::traffic_tests | 270 | 2 | 1 | 1 | 0 | 7.4 |
| gfx | 248 | 7 | 0 | 3 | 228 | 28.2 |
| roads::hill | 243 | 3 | 0 | 2 | 43 | 12.3 |
| garden | 238 | 3 | 0 | 2 | 89 | 12.6 |
| town::superstore | 234 | 1 | 0 | 0 | 39 | 4.3 |
| js | 217 | 2 | 0 | 0 | 55 | 9.2 |
| ragdoll | 215 | 7 | 0 | 0 | 164 | 32.6 |
| render::folk | 197 | 1 | 0 | 1 | 34 | 5.1 |
| town::graph::lxing | 197 | 1 | 0 | 0 | 38 | 5.1 |
| driven | 171 | 2 | 0 | 2 | 76 | 11.7 |
| render::fightgfx | 149 | 1 | 0 | 0 | 12 | 6.7 |
| story::mouth | 139 | 4 | 0 | 0 | 84 | 28.8 |
| bus | 134 | 2 | 0 | 1 | 56 | 14.9 |
| coats | 127 | 2 | 0 | 0 | 40 | 15.7 |
| roads::tests_height | 115 | 3 | 0 | 0 | 0 | 26.1 |
| town::shopfronts | 115 | 3 | 0 | 0 | 33 | 26.1 |
| render::clocks | 105 | 1 | 0 | 1 | 18 | 9.5 |
| sim::way | 102 | 2 | 0 | 2 | 61 | 19.6 |
| story | 95 | 12 | 1 | 2 | 309 | 126.3 |
| sim::pops | 82 | 3 | 0 | 3 | 207 | 36.6 |
| json | 66 | 2 | 0 | 0 | 18 | 30.3 |
| weather | 63 | 1 | 0 | 0 | 19 | 15.9 |
| busker | 61 | 1 | 0 | 1 | 37 | 16.4 |
| sim::rngs | 42 | 1 | 0 | 0 | 18 | 23.8 |
| sim::rescue | 30 | 1 | 0 | 1 | 17 | 33.3 |

By component (a submodule may be covered by its parent's tests): no tests at all in beasts (651 LOC), models (224 LOC), math (103 LOC), feature (67 LOC), (lib) (45 LOC). Test density per component: town 2.7/kLOC, story 7.7/kLOC, sim 9.7/kLOC, tex 0.4/kLOC, roads 5.0/kLOC, render 3.8/kLOC, jobs 9.2/kLOC, fight 5.8/kLOC, stealth 5.7/kLOC, app 9.1/kLOC, strays 8.3/kLOC, meshgen 9.4/kLOC, gang 6.2/kLOC, world 5.1/kLOC, animals 7.2/kLOC, boxing 10.0/kLOC, crowd 7.4/kLOC, beasts 0.0/kLOC, gesture 3.3/kLOC, fx 3.5/kLOC, ragdoll 19.8/kLOC, prejudice 8.0/kLOC, face 7.0/kLOC, plan 7.5/kLOC, record 20.9/kLOC, signals 11.6/kLOC, clocks 12.6/kLOC, docks 16.3/kLOC

### Harness scenarios

165 scenarios; 37 assert nothing (pure screenshot/looking); 1380 expect/until checks in all; 2281 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 69 | backyards, border, boundaries, boxing, bus, bypass-bridge, cobs, coursing, days, driving ... |
| world/town | 33 | beck, blendswap, border, boxing, bus, clocks, docks, estate, gang, hit-reactions ... |
| animals | 32 | border, boundaries, bypass-bridge, cobs, coursing, follow-camera, gang, green-horse, green-horses, headlamps ... |
| story | 29 | days, ending-camp, gazette-chaotic, gazette-peaceful, green-horse, job-lost-repeat, radio-story, story-01-out, story-02-the-green, story-03-graft ... |
| jobs | 24 | boards, days, fair-fight, fight-feel, hit-reactions, job-boot, job-chippy, job-fair, job-fetch, job-gry ... |
| fight | 10 | boxing, fair-fight, fight-feel, hit-reactions, small-faults, story-05-crossing-over, story-06-the-horse-fair, story-10-the-warehouse, story-11-the-viaduct, viaduct-fight |
| fx | 9 | fire, job-lift, job-lost-repeat, moor-ground, parked, quay-edge, small-faults, trap, vehicles |
| gang | 4 | gang, stealth, story-05-crossing-over, story-11-the-road-back |
| bus | 2 | bus, townsfolk |
| prejudice | 2 | gazette-chaotic, gazette-peaceful |
| radio | 2 | radio-story, radio |
| sim::moves | 1 | moves |

Screenshot-only scenarios: crag, districts, farms, garages, gestures, mapfix, patrol-alley-slab, patrol-author-junctions, patrol-beck-no-bridge, patrol-bypass-underbridge, patrol-corner-facets, patrol-fields-above, patrol-flat-boxes, patrol-flat-roofs, patrol-harbour-steps, patrol-ings-lane-stub, patrol-junction-step, patrol-mine, patrol-night-roads, patrol-rail-underbridge, patrol-slip-blob, patrol-staithe-steps, patrol-station, patrol-supermarket, patrol-turning-head, patrol-van-floor, patrol-wall-float, patrol-wet-puddles, player, quarry, shopfronts, sitepave, skeleton, supermarket-doors, title-still, walkcycle, water

## Change history (generated by history.py)

Non-merge commits: 448 (history spans 2026-11-21 .. 2026-11-26); merges: 140.
Files per non-merge commit (code+docs, generated excluded): median 5, p75 10, p90 17, max 110.
Areas per commit (core, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 2, p90 5.

### Of 322 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| docs | 99 | 31% |
| scenarios | 99 | 31% |
| tasks | 89 | 28% |
| tools | 78 | 24% |
| other | 70 | 22% |
| harness-code | 64 | 20% |
| webgpu | 37 | 11% |
| story | 36 | 11% |
| page | 33 | 10% |
| blender | 25 | 8% |
| map-data | 15 | 5% |
| baked-assets | 12 | 4% |
| executor | 5 | 2% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/town/graph.rs | 71 | 5334 | 3846 | 273066 |
| core/src/tex.rs | 54 | 2951 | 2309 | 124686 |
| core/src/town.rs | 63 | 4589 | 1875 | 118125 |
| core/src/sim.rs | 70 | 8141 | 1586 | 111020 |
| core/src/render.rs | 68 | 7027 | 1432 | 97376 |
| core/src/meshgen.rs | 41 | 2150 | 1790 | 73390 |
| core/src/town/graph/tests.rs | 56 | 1580 | 1162 | 65072 |
| core/src/story/director.rs | 46 | 4171 | 1402 | 64492 |
| core/src/fight.rs | 24 | 3116 | 2625 | 63000 |
| executor-wasm/main.js | 35 | 1935 | 1519 | 53165 |
| core/src/story/director/tests.rs | 33 | 1629 | 1577 | 52041 |
| harness/playthrough.mjs | 21 | 2684 | 2158 | 45318 |
| core/src/town/places.rs | 29 | 2668 | 1486 | 43094 |
| core/src/app.rs | 79 | 3361 | 541 | 42739 |
| core/src/jobs.rs | 26 | 6079 | 1607 | 41782 |
| core/src/app/tests.rs | 58 | 1210 | 597 | 34626 |
| core/src/world.rs | 30 | 2821 | 1093 | 32790 |
| assets/hwm.py | 14 | 2596 | 2340 | 32760 |
| core/src/gang.rs | 25 | 1445 | 1159 | 28975 |
| core/src/roads/ground.rs | 19 | 1773 | 1519 | 28861 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/town/graph/tests.rs | core/src/town/places/tests.rs | 42 | 75% | 75% |
| core/src/town.rs | core/src/town/graph.rs | 37 | 59% | 52% |
| core/src/town.rs | core/src/town/graph/tests.rs | 32 | 51% | 57% |
| core/src/town/graph.rs | core/src/town/graph/tests.rs | 31 | 44% | 55% |
| core/src/town/graph.rs | core/src/town/places/tests.rs | 29 | 41% | 52% |
| core/src/app.rs | core/src/sim.rs | 26 | 33% | 37% |
| core/src/town.rs | core/src/town/places/tests.rs | 25 | 40% | 45% |
| core/src/app.rs | core/src/render.rs | 25 | 32% | 37% |
| core/src/app.rs | executor-wasm/main.js | 24 | 30% | 69% |
| core/src/tex.rs | core/src/town/places/tests.rs | 24 | 44% | 43% |
| core/src/tex.rs | core/src/town/graph/tests.rs | 21 | 39% | 38% |
| core/src/tex.rs | core/src/town.rs | 21 | 39% | 33% |
| core/src/render.rs | core/src/sim.rs | 21 | 31% | 30% |
| core/src/app.rs | harness/hw.mjs | 20 | 25% | 61% |
| core/src/meshgen.rs | core/src/tex.rs | 20 | 49% | 37% |
| core/src/tex.rs | core/src/town/graph.rs | 20 | 37% | 28% |
| core/src/render.rs | core/src/town/graph.rs | 20 | 29% | 28% |
| core/src/app.rs | core/src/js.rs | 19 | 24% | 90% |
| core/src/story/director.rs | core/src/story/director/tests.rs | 19 | 41% | 58% |
| core/src/sim.rs | core/src/story/director.rs | 19 | 27% | 41% |
| core/src/app/tests.rs | core/src/sim.rs | 19 | 33% | 27% |
| core/src/render.rs | core/src/town.rs | 19 | 28% | 30% |
| core/src/story/director.rs | core/src/story/director/stage.rs | 18 | 39% | 67% |
| core/src/app.rs | core/src/app/tests.rs | 18 | 23% | 31% |
| core/src/roads/layout.rs | core/src/town/graph.rs | 17 | 74% | 24% |
| core/src/story/director/stage.rs | core/src/story/director/tests.rs | 17 | 63% | 52% |
| core/src/town.rs | core/src/town/places.rs | 17 | 27% | 59% |
| core/src/meshgen.rs | core/src/render.rs | 17 | 41% | 25% |
| core/src/render.rs | core/src/tex.rs | 17 | 25% | 31% |
| core/src/app/tests.rs | core/src/town/graph.rs | 17 | 29% | 24% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (24); core/src/app.rs + harness/hw.mjs (20); core/src/js.rs + executor-wasm/main.js (14); executor-wasm/main.js + harness/hw.mjs (14); core/src/sim.rs + executor-wasm/main.js (14); core/src/render.rs + harness/hw.mjs (13); core/src/sim.rs + harness/hw.mjs (13); core/src/app.rs + tools/maint/contracts.py (12); core/src/lib.rs + harness/hw.mjs (11); core/src/render.rs + webgpu/src/lib.rs (11); core/src/app/tests.rs + harness/hw.mjs (11); core/src/story/director.rs + executor-wasm/main.js (11); core/src/lib.rs + executor-wasm/main.js (10); core/src/app/tests.rs + executor-wasm/main.js (10); core/src/render.rs + executor-wasm/main.js (10)

### Merge-conflict hotspots: files changed on both sides of a merge (140 merges)

| file | merges where both sides changed it |
|---|---|
| core/src/app/tests.rs | 42 |
| harness/README.md | 37 |
| core/src/render.rs | 37 |
| core/src/town/graph.rs | 33 |
| core/src/town.rs | 30 |
| core/src/app.rs | 29 |
| harness/tasks/visual.md | 28 |
| core/src/town/places/tests.rs | 26 |
| core/src/town/graph/tests.rs | 26 |
| core/src/sim.rs | 26 |
| core/src/tex.rs | 25 |
| harness/hw.mjs | 21 |
| harness/tasks/playthrough.md | 19 |
| core/src/meshgen.rs | 19 |
| executor-wasm/main.js | 19 |
| core/src/story/director.rs | 18 |
| docs/STORY_PIPELINE.md | 17 |
| core/src/story/director/tests.rs | 16 |
| harness/TASKS.md | 15 |
| harness/docs/game.md | 14 |
| core/src/town/places.rs | 14 |
| core/src/sim/cars.rs | 13 |
| core/src/story/director/stage.rs | 13 |
| core/MAP.md | 12 |
| core/src/lib.rs | 12 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 1807 of 76501 lines (2.4%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 216 | 1937 | 11% |
| assets/player.py | 196 | 802 | 24% |
| assets/hwm.py | 189 | 2073 | 9% |
| assets/carkit.py | 104 | 1227 | 8% |
| core/src/story/director/tests.rs | 76 | 1166 | 7% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| core/src/story/gen.rs | 62 | 367 | 17% |
| harness/cutscenes.mjs | 60 | 486 | 12% |
| harness/playthrough.mjs | 53 | 1598 | 3% |
| harness/mouth.mjs | 52 | 575 | 9% |
| core/src/world.rs | 37 | 607 | 6% |
| webgpu/src/fire.rs | 32 | 266 | 12% |
| core/src/tex/allot.rs | 32 | 331 | 10% |
| core/src/tex/hedge.rs | 32 | 354 | 9% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (99); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (40); harness/cutscenes.mjs ~ harness/mouth.mjs (26); harness/cutscenes.mjs ~ harness/playthrough.mjs (22); harness/mouth.mjs ~ harness/playthrough.mjs (17); harness/cutscenes.mjs ~ harness/hw.mjs (14); core/src/tex/allot.rs ~ core/src/tex/hedge.rs (12); harness/hw.mjs ~ harness/playthrough.mjs (11); assets/horse.py ~ assets/shapes.py (10); core/src/gang.rs ~ core/src/sim/police.rs (8); harness/hw.mjs ~ harness/mouth.mjs (8); assets/blendswap.py ~ assets/hwm.py (5); core/src/app/tests.rs ~ core/src/app/tests/told.rs (5); assets/horse.py ~ assets/sheep.py (4)

### renamed: 3099 of 76501 lines (4.1%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 210 | 1937 | 11% |
| core/src/story/director/tests.rs | 201 | 1166 | 17% |
| assets/player.py | 198 | 802 | 25% |
| assets/hwm.py | 151 | 2073 | 7% |
| core/src/tex.rs | 132 | 1516 | 9% |
| core/src/story/data.rs | 85 | 873 | 10% |
| harness/cutscenes.mjs | 81 | 486 | 17% |
| assets/horse.py | 78 | 360 | 22% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| assets/carkit.py | 74 | 1227 | 6% |
| core/src/story/gen.rs | 74 | 367 | 20% |
| harness/playthrough.mjs | 73 | 1598 | 5% |
| core/src/tex/allot.rs | 62 | 331 | 19% |
| core/src/tex/hedge.rs | 61 | 354 | 17% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (85); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (29); harness/cutscenes.mjs ~ harness/playthrough.mjs (28); core/src/tex/allot.rs ~ core/src/tex/hedge.rs (27); harness/cutscenes.mjs ~ harness/mouth.mjs (26); harness/mouth.mjs ~ harness/playthrough.mjs (17); harness/hw.mjs ~ harness/playthrough.mjs (16); harness/cutscenes.mjs ~ harness/hw.mjs (15); assets/horse.py ~ assets/shapes.py (13); harness/hw.mjs ~ harness/mouth.mjs (9); assets/horse.py ~ assets/sheep.py (7); assets/shapes.py ~ assets/sheep.py (7); core/src/gang.rs ~ core/src/prejudice.rs (7); core/src/gang.rs ~ core/src/sim/police.rs (7)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 20 | 20 | 1 | 1 |  |
| core/MAP.md | 16 | 15 | 73 | 73 | harness/out/roads/town.png |
| harness/README.md | 69 | 65 | 29 | 28 | harness/out/, assets/out/, assets/out/player_q_sheet.png, meshgen::embedded_png, story/*.rs |
| docs/STORY_PIPELINE.md | 51 | 47 | 20 | 20 | harness/out/story/check.txt, harness/out/story/build.json, harness/out/story/status.md, story/scenes/NN-name.txt |
| README.md | 27 | 27 | 0 | 0 |  |
| assets/CARS.md | 9 | 9 | 6 | 6 |  |
| assets/PEOPLE.md | 23 | 21 | 10 | 10 | assets/out/person_tex_compare.png, assets/out/ |
| harness/docs/animals.md | 12 | 12 | 13 | 13 |  |
| harness/docs/fight.md | 5 | 5 | 4 | 4 |  |
| harness/docs/game.md | 33 | 33 | 18 | 18 |  |
| harness/docs/gang.md | 4 | 4 | 1 | 1 |  |
| harness/docs/jobs.md | 4 | 4 | 3 | 3 |  |
| harness/docs/moves.md | 6 | 6 | 1 | 1 |  |
| harness/docs/patrol.md | 3 | 3 | 0 | 0 |  |
| harness/docs/playthrough.md | 6 | 6 | 0 | 0 |  |
| harness/docs/prejudice.md | 4 | 4 | 1 | 1 |  |
| harness/docs/record.md | 5 | 5 | 1 | 1 |  |
| harness/docs/stealth.md | 6 | 6 | 4 | 4 |  |
| harness/docs/story.md | 14 | 14 | 0 | 0 |  |
| docs/story/cuts.md | 1 | 1 | 0 | 0 |  |
| docs/story/days.md | 3 | 3 | 0 | 0 |  |
| docs/story/narrators.md | 3 | 3 | 2 | 2 |  |
| docs/story/performance.md | 4 | 4 | 0 | 0 |  |
| docs/story/runtime.md | 6 | 6 | 6 | 6 |  |
| docs/story/sight.md | 3 | 3 | 0 | 0 |  |

Overall: 326/337 path refs and 192/193 symbol refs resolve (97.7%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 227 code files (119339 lines): 0. `#[allow(dead_code|unused)]`: 1 (core/src/render.rs 1).
"<NAME> HOOK" comments marking where a feature is wired into shared files: 176 in 33 files (sim.rs 23, render/people.rs 20, fight.rs 12, app.rs 11, render.rs 10, sim/people.rs 9, sim/cars.rs 8, gang.rs 6, story/director/stage.rs 6, prejudice.rs 5).

### include_bytes!/include_str! (compile-time coupling to data files)

65 includes; by top directory of the target: {'harness/': 3, 'core/': 18, 'executor-wasm/': 3, 'game/': 12, 'story/': 27, 'voice/': 2}. Files including: {'core/src/app/tests.rs': 5, 'core/src/js.rs': 4, 'core/src/meshgen.rs': 9, 'core/src/plan.rs': 10, 'core/src/prejudice.rs': 1, 'core/src/roads.rs': 1, 'core/src/roads/hill.rs': 1, 'core/src/roads/tests.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 25, 'core/src/story/mouth.rs': 4, 'webgpu/src/character.rs': 1, 'webgpu/src/grade.rs': 2}

### cfg switches

test: 80, feature="embed-models": 6, target_arch="wasm32": 3
