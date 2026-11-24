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

**Overall (weighted): 5.8 / 10**

| dimension | weight % | score | inputs -> sub-scores |
|---|---|---|---|
| 1 Module dependency structure | 15 | 4.4 | largest component cycle 21/35 -> 5.0; mutual component pairs 30 -> 0.0; component graph density 0.18 -> 5.6; core modules used per client [5, 9] -> 7.3 |
| 2 Cohesion | 12 | 5.0 | code in files >1000 lines 26% -> 7.4; Sim methods 220 in 18 files -> 1.4; largest file 2014 code lines -> 6.2 |
| 3 API surface and encapsulation | 15 | 5.7 | pub share of all struct fields 67% -> 3.0; external writes to Sim fields 615 from 31 files -> 2.5; top-level items pub 40% -> 10.0; string contracts: 0 mismatches, schema-checked: yes -> 10.0 |
| 4 Change coupling (history) | 15 | 5.2 | hub files per feature 7.8/9 -> 1.8; core commits also touching harness code / page 16% -> 7.7; busiest file in 29% of commits -> 3.3; top code merge hotspot in 42% of merges -> 5.4; median files per commit 5 -> 7.8 |
| 5 Two-client contract | 10 | 7.7 | core commits touching Fyrox client 6% -> 8.0; core commits touching WebGPU client 14% -> 7.4; core items imported by clients 81 -> 5.3; contract tests in gfx.rs 7 -> 10.0 |
| 6 Complexity | 8 | 4.9 | p90 function length 51 -> 7.0; core functions >100 lines 44 -> 2.9; core functions >50 decision points 25 -> 5.3; literals per named const 24:1 -> 4.6 |
| 7 Tests as a safety net | 12 | 6.4 | code in modules without tests 37% -> 5.6; end-to-end share of unit tests 50% -> 6.7; tests per kLOC 4.9 -> 3.3; harness checks 828, deterministic stepping: yes -> 10.0 |
| 8 Duplication | 5 | 8.1 | exact clone lines 3.2% -> 8.0; renamed clone lines 4.4% -> 8.2 |
| 9 Docs and hygiene | 5 | 8.0 | doc code refs resolving 93.0% -> 6.5; TODO/FIXME 0 -> 10.0; dead-code allows 1 -> 9.7; harness/README.md changed on both sides of 39% of merges -> 5.8 |
| 10 Build/asset/parallel-work factors | 3 | 5.0 | core crate 35373 code lines in one compilation unit -> 3.7; core include_bytes! into game/assets 11 -> 6.3 |

## Module graph (generated by modgraph.py)

Components (top-level modules): 36; component edges: 210; density 0.17
File modules: 76; file edges: 363

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| math | 126 | 25 | 0 | 0.0 | 16 |  |
| world | 852 | 20 | 6 | 0.23 | 14 | meshgen, roads, plan, math, grid, town |
| roads | 4537 | 17 | 5 | 0.23 | 47 | plan, math, grid, world, tex |
| sim | 5546 | 15 | 20 | 0.57 | 29 | ragdoll, animals, gang, jobs, meshgen, roads, story, docks, math, grid, prejudice, gesture, feature, bus, fight, driven, stealth, crowd, world, fx |
| meshgen | 1261 | 13 | 4 | 0.24 | 23 | gfx, tex, math, models |
| grid | 19 | 12 | 0 | 0.0 | 4 |  |
| story | 5139 | 10 | 11 | 0.52 | 6 | js, meshgen, roads, jobs, math, face, world, boxing, sim, gesture, feature |
| feature | 92 | 9 | 10 | 0.53 | 5 | js, fight, json, gang, story, jobs, prejudice, stealth, sim, radio |
| gfx | 695 | 8 | 3 | 0.27 | 14 | meshgen, math, tex |
| boxing | 615 | 5 | 1 | 0.17 | 8 | math |
| tex | 1813 | 5 | 2 | 0.29 | 17 | math, meshgen |
| animals | 537 | 4 | 5 | 0.56 | 5 | roads, math, sim, world, town |
| bus | 235 | 4 | 3 | 0.43 | 4 | sim, grid, roads |
| crowd | 702 | 4 | 7 | 0.64 | 5 | bus, roads, plan, math, grid, sim, world |
| docks | 529 | 4 | 4 | 0.5 | 32 | roads, world, math, sun |
| fight | 2192 | 4 | 9 | 0.69 | 5 | roads, crowd, story, math, grid, boxing, sim, world, feature |
| gang | 1140 | 4 | 9 | 0.69 | 6 | roads, crowd, story, math, grid, boxing, sim, world, feature |
| gesture | 585 | 4 | 8 | 0.67 | 17 | gfx, meshgen, story, math, face, sim, world, models |
| jobs | 3068 | 4 | 7 | 0.64 | 7 | roads, story, math, grid, sim, world, feature |
| js | 323 | 4 | 0 | 0.0 | 49 |  |
| plan | 526 | 4 | 2 | 0.33 | 10 | world, grid |
| town | 6306 | 4 | 12 | 0.75 | 12 | gfx, bus, meshgen, animals, roads, plan, docks, math, grid, crowd, world, tex |
| face | 340 | 3 | 3 | 0.5 | 7 | gfx, meshgen, math |
| fx | 848 | 3 | 5 | 0.62 | 4 | gfx, meshgen, math, sim, world |
| json | 109 | 3 | 0 | 0.0 | 3 |  |
| models | 148 | 3 | 2 | 0.4 | 14 | meshgen, math |
| prejudice | 711 | 3 | 7 | 0.7 | 4 | roads, story, math, grid, sim, world, feature |
| sun | 19 | 3 | 0 | 0.0 | 2 |  |
| ragdoll | 204 | 2 | 2 | 0.5 | 2 | world, math |
| render | 3887 | 2 | 23 | 0.92 | 8 | ragdoll, face, sun, boxing, models, beasts, animals, gang, jobs, sim, meshgen, roads, docks, math, grid, prejudice, gesture, gfx, fight, town, world, fx, tex |
| stealth | 1617 | 2 | 10 | 0.83 | 4 | animals, gang, roads, story, docks, math, boxing, sim, world, feature |
| beasts | 379 | 1 | 5 | 0.83 | 13 | gfx, meshgen, render, math, world |
| driven | 249 | 1 | 3 | 0.75 | 1 | sim, world, roads |
| radio | 41 | 1 | 5 | 0.83 | 1 | js, json, roads, story, feature |
| (root) | 42 | 0 | 0 | 0.0 | 0 |  |
| app | 950 | 0 | 17 | 1.0 | 0 | gfx, bus, js, meshgen, town, fight, json, roads, render, story, math, sun, sim, world, feature, fx, gesture |

### Cycles

Component-level strongly connected components (size>1): 3
- size 4: gfx, meshgen, models, tex
- size 21: animals, bus, crowd, docks, driven, feature, fight, fx, gang, gesture, jobs, plan, prejudice, radio, ragdoll, roads, sim, stealth, story, town, world
- size 2: beasts, render

Mutual (two-way) component pairs: 30 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| animals | sim | 3 | Driver, Sim, horse_stride | 2 | Course, Horse |
| animals | town | 1 | verge_horses | 1 | COURSE_MEN |
| beasts | render | 7 | H, Surfs, blend, mesh_node, parts_surfaces, pivot, set | 13 | DogMood, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf, animate_dog, animate_hare |
| bus | sim | 6 | Ai, Car, CarKind, Driver, Sim, leave | 3 | BUS_WAIT, bus_next, bus_stop_at |
| crowd | sim | 3 | HKind, Human, Sim | 1 | Crowd |
| driven | sim | 3 | Ai, Driver, Sim | 1 | Driven |
| feature | fight | 1 | Fists | 3 | Cx, Feature, Page |
| feature | gang | 1 | Mallone | 3 | Cx, Feature, Page |
| feature | jobs | 1 | Work | 3 | Cx, Feature, Page |
| feature | prejudice | 1 | Prej | 3 | Cx, Feature, Page |
| feature | radio | 1 | Radio | 2 | Cx, Feature |
| feature | sim | 2 | Moveset, Sim | 2 | Cx, Feature |
| feature | stealth | 1 | Warehouse | 3 | Cx, Feature, Page |
| feature | story | 2 | Director, Scenes | 2 | Cx, Feature |
| fight | sim | 7 | Driver, Fx, HKind, Human, Input, Sim, WEAPONS | 1 | Boxing |
| fx | sim | 3 | Car, CarKind, Fx | 2 | FUSE, WRECK_GONE |
| gang | sim | 8 | Ai, CAR_COLORS, CarKind, Driver, Fx, HKind, Sim, leave | 1 | Gang |
| gesture | sim | 1 | Sim | 2 | Acting, Perform |
| gesture | story | 1 | line_secs | 5 | GESTURES, HANDS, Perform, once, seat |
| gfx | meshgen | 1 | MeshData | 3 | Light, Mesh, WaterKind |
| jobs | sim | 14 | CAR_COLORS, Car, CarKind, Driver, Fx, HKind, Input, PickKind | 1 | Jobs |
| jobs | story | 1 | Director | 2 | JobKind, Mode |
| meshgen | models | 1 | rest_joints | 3 | Geo, Parts, pal_uv |
| meshgen | tex | 6 | *, T_CARS, T_PEOPLE, T_PROPS, T_TREES, is_car | 1 | PERSON_COUNT |
| plan | world | 2 | District, block_center | 5 | H, I0, J0, plan, weight |
| prejudice | sim | 6 | Ai, CarKind, Driver, Fx, HKind, Sim | 1 | Prejudice |
| roads | world | 3 | SHORE, ruggedness, terrain_base | 5 | cache, deck_y, height, net, uncache |
| sim | stealth | 3 | CROUCH_V, NoiseKind, Stealth | 8 | CarKind, Driver, Fx, HKind, Input, Move, Sim, WALK |
| sim | story | 1 | Director | 13 | CAR_COLORS, CarKind, Driver, Fx, HKind, Input, NAMED_LOOK, Prop |
| town | world | 3 | *, ground_y, pier_z | 4 | district_graph, district_name_graph, gen_cell, surface_y_graph |

File-level SCCs (size>1): 4
- size 4: gfx, meshgen, models, tex
- size 34: animals, bus, crowd, docks, driven, feature, fight, gang, gesture, jobs, plan, prejudice, radio, ragdoll, roads, roads::build, roads::ground, roads::layout, roads::patterns, roads::spots, sim, sim::graph, sim::moves, stealth, story, story::data, story::director, story::places, town, town::dress, town::graph, town::places, town::water, world
- size 5: beasts, render, render::fightgfx, render::moves, render::stealthgfx
- size 2: app, app::photo

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| math | 126 | 34 | 0 | 0.0 |
| sim | 1130 | 30 | 14 | 0.32 |
| roads | 791 | 27 | 1 | 0.04 |
| world | 852 | 26 | 7 | 0.21 |
| meshgen | 1261 | 18 | 4 | 0.18 |
| gfx | 695 | 15 | 3 | 0.17 |
| grid | 19 | 15 | 0 | 0.0 |
| town | 1358 | 12 | 11 | 0.48 |
| gesture | 585 | 10 | 8 | 0.44 |
| render | 1085 | 10 | 21 | 0.68 |
| feature | 92 | 9 | 11 | 0.55 |
| jobs | 1477 | 9 | 9 | 0.5 |
| tex | 1813 | 9 | 2 | 0.18 |
| roads::layout | 944 | 8 | 5 | 0.38 |
| story | 445 | 8 | 5 | 0.38 |
| docks | 529 | 7 | 4 | 0.36 |
| face | 340 | 7 | 3 | 0.3 |
| boxing | 615 | 6 | 1 | 0.14 |
| plan | 526 | 6 | 2 | 0.25 |
| roads::ground | 1056 | 6 | 4 | 0.4 |
| roads::spots | 133 | 6 | 2 | 0.25 |
| story::director | 1073 | 6 | 7 | 0.54 |
| bus | 235 | 5 | 5 | 0.5 |
| fight | 2192 | 5 | 9 | 0.64 |
| js | 323 | 5 | 0 | 0.0 |
| story::data | 1219 | 5 | 4 | 0.44 |
| animals | 537 | 4 | 5 | 0.56 |
| crowd | 702 | 4 | 9 | 0.69 |
| gang | 1140 | 4 | 11 | 0.73 |
| models | 148 | 4 | 2 | 0.33 |
| stealth | 1617 | 4 | 11 | 0.73 |
| fx | 848 | 3 | 5 | 0.62 |
| json | 109 | 3 | 0 | 0.0 |
| prejudice | 711 | 3 | 8 | 0.73 |
| sim::moves | 1290 | 3 | 7 | 0.7 |
| sun | 19 | 3 | 0 | 0.0 |
| app | 453 | 2 | 15 | 0.88 |
| ragdoll | 204 | 2 | 2 | 0.5 |
| roads::build | 600 | 2 | 1 | 0.33 |
| sim::graph | 317 | 2 | 3 | 0.6 |
| story::places | 57 | 2 | 1 | 0.33 |
| town::graph | 2359 | 2 | 12 | 0.86 |
| app::photo | 87 | 1 | 1 | 0.5 |
| beasts | 379 | 1 | 5 | 0.83 |
| driven | 249 | 1 | 3 | 0.75 |
| radio | 41 | 1 | 5 | 0.83 |
| render::fightgfx | 208 | 1 | 7 | 0.88 |
| render::moves | 259 | 1 | 6 | 0.86 |
| render::stealthgfx | 90 | 1 | 2 | 0.67 |
| roads::patterns | 647 | 1 | 5 | 0.83 |
| story::check | 685 | 1 | 3 | 0.75 |
| town::dress | 128 | 1 | 6 | 0.86 |
| town::places | 1420 | 1 | 6 | 0.86 |
| town::water | 93 | 1 | 2 | 0.67 |
| (lib) | 42 | 0 | 0 | 0.0 |
| app::commands | 410 | 0 | 9 | 1.0 |
| jobs::catalog | 935 | 0 | 2 | 1.0 |
| jobs::run | 656 | 0 | 2 | 1.0 |
| render::cars | 634 | 0 | 5 | 1.0 |
| render::far | 112 | 0 | 3 | 1.0 |
| render::lights | 45 | 0 | 1 | 1.0 |
| render::people | 1182 | 0 | 8 | 1.0 |
| render::traps | 272 | 0 | 3 | 1.0 |
| roads::picture | 366 | 0 | 4 | 1.0 |
| sim::camera | 77 | 0 | 2 | 1.0 |
| sim::cars | 938 | 0 | 5 | 1.0 |
| sim::hazards | 666 | 0 | 3 | 1.0 |
| sim::people | 824 | 0 | 2 | 1.0 |
| sim::police | 304 | 0 | 2 | 1.0 |
| story::director::camera | 153 | 0 | 3 | 1.0 |
| story::director::cut | 429 | 0 | 5 | 1.0 |
| story::director::stage | 580 | 0 | 4 | 1.0 |
| story::gen | 498 | 0 | 2 | 1.0 |
| town::docks | 561 | 0 | 4 | 1.0 |
| town::far | 51 | 0 | 3 | 1.0 |
| town::signs | 336 | 0 | 6 | 1.0 |

### Clients -> chore_core

- **fyrox**: `app` (1: App); `gfx` (6: Caps, Changes, Mat, Mesh, Scene, WaterKind); `js` (14: K_1, K_2, K_3, K_4, K_A, K_CANCEL, K_D, K_FIRE, K_S, K_SHIFT, K_SPACE, K_USE...); `meshgen` (4: MeshData, embedded_png, palette_rgba, shipped_rough); `tex` (7: T_COUNT, T_SKY, T_WATER, generate, is_car, sun_dir, tint_gain)
- **webgpu**: `(root)` (1: nalgebra); `app` (1: App); `fx` (1: WIND_DIR); `gfx` (11: Caps, Changes, Light, LightKind, Mat, Node, Scene, Skin, Sprite, SpriteKind, WaterKind); `js` (2: loading, ready); `math` (1: V3); `meshgen` (8: MODEL_FILES, MeshData, car_json_files, palette_rgba, provide_car_json, provide_model, shipped_png, shipped_rough); `sun` (2: DEFAULT_HOUR, sun_at); `tex` (22: T_ATLAS1, T_ATLAS2, T_BRICK, T_BRICK_BUFF, T_COBBLE, T_CONCRETE, T_CORRUG, T_COUNT, T_FIELD, T_GRASS, T_PANTILE, T_PAVE...)

### Client files -> core modules

- game/src/backend.rs: gfx(5), meshgen(4), tex(6)
- game/src/lib.rs: app(1), gfx(1), js(14), tex(1)
- webgpu/src/fire.rs: fx(1), gfx(2)
- webgpu/src/grass.rs: gfx(1), meshgen(1), tex(2)
- webgpu/src/lib.rs: app(1), gfx(3), js(2), meshgen(5), tex(2)
- webgpu/src/lights.rs: gfx(2)
- webgpu/src/mats.rs: gfx(2), meshgen(3), tex(19)
- webgpu/src/mirror.rs: (root)(1), gfx(4), math(1), meshgen(1)
- webgpu/src/sky.rs: sun(2)
- webgpu/src/surfaces.rs: gfx(1), tex(6)
- webgpu/src/water.rs: gfx(1)

## API surface (generated by surface.py)

Top-level items: 215 pub, 324 private/pub(crate) (40% pub). Methods/assoc: 667 pub, 1127 private (37% pub).
pub items (incl. methods) never named in any other file: 59.
Struct fields in core: 1717; pub: 1147 in 146 structs with pub fields (67%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| js | 18 | 0 | 1 | 63 | 4 | 0 |
| roads | 13 | 6 | 1 | 52 | 4 | 1 |
| meshgen | 10 | 8 | 10 | 50 | 13 | 4 |
| story::data | 24 | 9 | 3 | 19 | 27 | 3 |
| tex | 18 | 53 | 7 | 25 | 84 | 1 |
| world | 11 | 10 | 2 | 27 | 18 | 3 |
| docks | 3 | 15 | 1 | 33 | 8 | 0 |
| gfx | 14 | 1 | 0 | 21 | 3 | 1 |
| roads::ground | 5 | 0 | 8 | 27 | 19 | 4 |
| plan | 5 | 2 | 1 | 19 | 10 | 3 |
| story::director | 3 | 2 | 5 | 21 | 21 | 1 |
| math | 1 | 2 | 0 | 18 | 0 | 0 |
| sim::cars | 4 | 1 | 0 | 15 | 15 | 0 |
| boxing | 4 | 3 | 0 | 14 | 4 | 0 |
| roads::layout | 9 | 0 | 1 | 9 | 19 | 0 |
| fight | 3 | 3 | 2 | 14 | 60 | 6 |
| gesture | 4 | 8 | 0 | 13 | 7 | 0 |
| jobs | 4 | 8 | 2 | 12 | 41 | 6 |
| sim::moves | 2 | 12 | 2 | 14 | 23 | 1 |
| gang | 2 | 2 | 3 | 13 | 39 | 3 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| stealth | 5 | 8 | 0 | 10 | 56 | 4 |
| jobs::catalog | 6 | 3 | 1 | 8 | 31 | 0 |
| roads::build | 2 | 0 | 3 | 11 | 4 | 0 |
| fx | 2 | 0 | 5 | 10 | 21 | 0 |
| sim::people | 6 | 0 | 0 | 6 | 22 | 0 |
| animals | 3 | 2 | 1 | 8 | 7 | 0 |
| face | 2 | 0 | 8 | 8 | 3 | 0 |
| models | 0 | 4 | 1 | 10 | 1 | 0 |
| prejudice | 3 | 2 | 2 | 7 | 20 | 4 |
| story::gen | 0 | 0 | 0 | 10 | 4 | 10 |
| ragdoll | 2 | 7 | 2 | 7 | 2 | 0 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| sim | 3 | 0 | 0 | 5 | 6 | 0 |
| crowd | 4 | 3 | 2 | 3 | 10 | 0 |
| roads::picture | 1 | 0 | 1 | 6 | 7 | 0 |
| town | 2 | 0 | 2 | 4 | 91 | 2 |
| town::graph | 0 | 0 | 7 | 6 | 68 | 0 |
| app | 1 | 0 | 0 | 4 | 10 | 0 |
| driven | 1 | 0 | 0 | 4 | 4 | 0 |
| jobs::run | 0 | 1 | 0 | 5 | 12 | 0 |
| story::check | 2 | 0 | 1 | 3 | 14 | 2 |
| town::signs | 0 | 0 | 3 | 5 | 8 | 0 |
| bus | 0 | 2 | 1 | 4 | 7 | 0 |
| grid | 0 | 0 | 0 | 4 | 0 | 0 |
| sim::hazards | 3 | 3 | 0 | 1 | 13 | 0 |
| story::places | 1 | 0 | 0 | 3 | 0 | 0 |
| render | 1 | 0 | 0 | 2 | 21 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 7 | 0 |
| render::stealthgfx | 0 | 1 | 0 | 2 | 1 | 0 |
| sim::police | 1 | 1 | 0 | 1 | 6 | 0 |
| story::director::cut | 0 | 1 | 0 | 2 | 11 | 0 |
| sun | 0 | 0 | 0 | 2 | 0 | 0 |
| town::far | 1 | 0 | 0 | 1 | 2 | 0 |
| app::commands | 0 | 0 | 0 | 1 | 6 | 0 |
| beasts | 0 | 5 | 1 | 1 | 11 | 0 |
| sim::camera | 1 | 0 | 0 | 0 | 1 | 0 |
| story | 0 | 1 | 0 | 1 | 8 | 0 |
| story::director::camera | 0 | 0 | 0 | 1 | 5 | 0 |
| story::director::stage | 0 | 2 | 0 | 1 | 9 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| app::photo | 0 | 1 | 1 | 0 | 1 | 0 |
| feature | 0 | 3 | 0 | 0 | 13 | 0 |
| json | 0 | 1 | 0 | 0 | 8 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| radio | 0 | 1 | 0 | 0 | 4 | 0 |
| render::cars | 0 | 5 | 1 | 0 | 14 | 0 |
| render::far | 0 | 1 | 0 | 0 | 6 | 0 |
| render::lights | 0 | 0 | 0 | 0 | 4 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| render::people | 0 | 6 | 0 | 0 | 40 | 0 |
| render::traps | 0 | 2 | 0 | 0 | 7 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 12 | 0 |
| town::docks | 0 | 0 | 9 | 0 | 16 | 0 |
| town::dress | 0 | 0 | 0 | 0 | 6 | 0 |
| town::places | 0 | 0 | 1 | 0 | 37 | 0 |

### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)

| struct | fields | pub fields | ambiguous names | ext. refs | ext. writes | files reading | files writing |
|---|---|---|---|---|---|---|---|
| sim::Sim | 37 | 26 | 16 | 385 | 136 | 27 | 16 |
| boxing::Fighter | 46 | 46 | 19 | 151 | 67 | 5 | 3 |
| roads::Net | 13 | 6 | 3 | 135 | 2 | 16 | 1 |
| sim::people::Player | 28 | 28 | 20 | 121 | 60 | 18 | 14 |
| roads::Edge | 13 | 13 | 8 | 111 | 4 | 12 | 1 |
| sim::cars::Car | 39 | 39 | 23 | 87 | 52 | 19 | 16 |
| world::Cell | 8 | 8 | 4 | 81 | 74 | 8 | 5 |
| jobs::catalog::Job | 35 | 31 | 16 | 55 | 14 | 2 | 1 |
| sim::Input | 18 | 18 | 9 | 50 | 23 | 8 | 3 |
| sim::people::Human | 39 | 39 | 30 | 50 | 31 | 13 | 11 |
| roads::layout::Layout | 8 | 8 | 2 | 42 | 0 | 7 | 0 |
| sim::cars::Ai | 17 | 17 | 5 | 40 | 15 | 10 | 3 |
| town::far::FarCell | 6 | 6 | 1 | 37 | 29 | 3 | 2 |
| sim::police::Heat | 6 | 6 | 2 | 34 | 4 | 11 | 2 |
| roads::Plot | 11 | 11 | 9 | 30 | 0 | 5 | 0 |
| story::data::Story | 6 | 4 | 3 | 29 | 0 | 6 | 0 |
| fight::Boxing | 36 | 20 | 7 | 27 | 13 | 7 | 5 |
| meshgen::Vertex | 4 | 4 | 1 | 26 | 8 | 7 | 3 |
| meshgen::Geo | 4 | 4 | 3 | 23 | 23 | 8 | 8 |
| sim::camera::Cam | 8 | 8 | 5 | 23 | 11 | 7 | 5 |
| story::data::StageDef | 8 | 8 | 6 | 23 | 0 | 4 | 0 |
| meshgen::Model | 4 | 4 | 3 | 22 | 0 | 7 | 0 |
| story::data::Word | 8 | 8 | 3 | 22 | 0 | 3 | 0 |
| story::data::Line | 9 | 9 | 8 | 20 | 0 | 4 | 0 |
| world::Collider | 6 | 6 | 2 | 20 | 0 | 3 | 0 |
| gfx::Node | 13 | 10 | 7 | 19 | 0 | 4 | 0 |
| story::director::Director | 19 | 8 | 3 | 18 | 9 | 5 | 3 |
| boxing::MoveSpec | 8 | 8 | 6 | 17 | 0 | 6 | 0 |
| jobs::catalog::Target | 11 | 11 | 6 | 17 | 1 | 2 | 1 |
| story::data::Scene | 21 | 16 | 11 | 16 | 0 | 7 | 0 |

Total external field refs (unique names): 1980; external writes: 614
- `sim::Sim` most-touched fields: jobs (148 refs/67 w/9 files), world (79 refs/2 w/22 files), prej (66 refs/36 w/4 files), heat (49 refs/11 w/11 files), crowd (21 refs/12 w/4 files), driven (11 refs/5 w/3 files), jets (4 refs/2 w/1 files), discovered (4 refs/1 w/2 files), prompt (2 refs/0 w/1 files), skid (1 refs/0 w/1 files)
- `app::App` most-touched fields: keys (5 refs/4 w/1 files), render (3 refs/1 w/1 files), time_scale (2 refs/1 w/2 files), gfx (2 refs/2 w/2 files), pressed (1 refs/1 w/1 files), puppets (1 refs/0 w/1 files), fps (0 refs/0 w/0 files), fixed_step (0 refs/0 w/0 files)
- `world::World` most-touched fields: new_geo (2 refs/1 w/1 files), fresh (1 refs/1 w/1 files)
- `story::director::Director` most-touched fields: st (10 refs/4 w/4 files), autostart (3 refs/2 w/2 files), voice_level (3 refs/1 w/2 files), book (1 refs/1 w/1 files), errors (1 refs/1 w/1 files)
- `jobs::Jobs` most-touched fields: rows (2 refs/0 w/2 files), upgrades (1 refs/0 w/1 files), at_board (1 refs/1 w/1 files), cob_away (1 refs/1 w/1 files), owned (0 refs/0 w/0 files), page (0 refs/0 w/0 files), menu_title (0 refs/0 w/0 files), menu_note (0 refs/0 w/0 files), last_pay (0 refs/0 w/0 files), banner (0 refs/0 w/0 files), banner_t (0 refs/0 w/0 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- story::gen (10): TAKE_EXT, take_file, spoken, voice_script, actor_scripts, manifest, default_path, scenario, outputs, status_lines
- fight (6): Venue, watchers, fight_json, boxing_snapshot, box_command, v3z
- jobs (6): reset_progress, job_approach, nearest_board, grant, jobs_json, jobs_snapshot
- meshgen (4): Vertex, Influence, cuboid_rep, parse_hwm
- prejudice (4): Search, prej_json, prej_snapshot, prej_command
- roads::ground (4): beck_depth, viaduct_y, beck, viaduct_y
- stealth (4): Aware, stealth_json, stealth_snapshot, stealth_command
- gang (3): gang_json, gang_snapshot, gang_command
- plan (3): takes_block, Plan, cells_outside
- story::data (3): Cue, PropDef, Opt
- world (3): MAX_I, LANE, terrain
- story::check (2): Needed, errors_in
- town (2): park_trees, hedge_trees
- gfx (1): is_live
- roads (1): chaikin
- sim::moves (1): moves_snapshot
- story::director (1): scene_id
- tex (1): TexOut

## Public surface check (generated by pubcheck.py)

Top-level items `pub`: 215 of 539 (40%; target 55%). `pub` items named nowhere outside their file: 59 (target 40). A target is missed.

`pub` top-level items no client names (153): they are `pub` only for other core modules, or as the type of a `pub` field or result a client reaches.

- core/src/story/data.rs (23): Issue, Look, Word, Cue, Frame, Face, Pose, PropDef, Cond, Effect, Verb, StageDef, Line, Opt, DItem, CamMove, Shot, Ev, Cut, Need, Start, Story, Seg
- core/src/world.rs (11): LANE, District, CellKind, Collider, Obb, PropKind, PropSpawn, HorseSpot, CourseSpot, Cell, World
- core/src/roads/layout.rs (8): Pattern, District, Area, Place, Rail, Layout, Land, PlotKind
- core/src/meshgen.rs (7): Vertex, Influence, Geo, Model, Bone, PropModel, Parts
- core/src/roads.rs (7): Class, NodeKind, Edge, Hit, Surface, Plot, Net
- core/src/jobs/catalog.rs (6): JobKind, Mode, Act, Stage, Job, Board
- core/src/js.rs (6): K_ROLL_R, K_ROLL_F, K_LOCK, K_SLIP, K_SHOVE, K_HOLSTER
- core/src/sim/people.rs (6): BoardStage, Board, BoardView, HKind, Human, Player
- core/src/plan.rs (5): H, Use, Kind, Landmark, Plan
- core/src/boxing.rs (4): Move, Style, Fighter, BoxPose
- core/src/crowd.rs (4): Act, Spot, Crowd, Stay
- core/src/gesture.rs (4): Perform, Body, HandRig, Puppets
- core/src/jobs.rs (4): RiderState, LoadView, Row, Jobs
- core/src/roads/ground.rs (4): Deck, PARAPET_H, Flow, Body
- core/src/sim/cars.rs (4): CarKind, Driver, Ai, Car
- core/src/animals.rs (3): Horse, CoursePhase, Course
- core/src/docks.rs (3): Spot, Room, Lighting
- core/src/fight.rs (3): Venue, Bout, Boxing
- core/src/prejudice.rs (3): Search, Shop, Prejudice
- core/src/roads/patterns.rs (3): Theme, GridOpt, RingOpt
- core/src/sim.rs (3): Input, Fx, Sim
- core/src/sim/hazards.rs (3): PickKind, Pickup, Prop
- core/src/stealth.rs (3): Aware, NoiseKind, Stealth
- core/src/face.rs (2): Rig, Want
- core/src/gang.rs (2): Front, Gang
- core/src/ragdoll.rs (2): CarSnap, Ragdoll
- core/src/roads/build.rs (2): Raw, Ctx
- core/src/sim/moves.rs (2): Move, Moves
- core/src/story/check.rs (2): Needed, Report
- core/src/story/director.rs (2): Out, Director
- core/src/town.rs (2): Land, Pasture
- core/src/driven.rs (1): Driven
- core/src/fx.rs (1): Effects
- core/src/gfx.rs (1): H
- core/src/render.rs (1): Render
- core/src/render/fightgfx.rs (1): Extra
- core/src/roads/spots.rs (1): Spot
- core/src/sim/camera.rs (1): Cam
- core/src/story/places.rs (1): Spot
- core/src/tex.rs (1): TexOut
- core/src/town/far.rs (1): FarCell

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 220 | 18 | 2 | 8 | 1 | 213 |  |
| App | 10 | 1 | 2 | 4 | 1 | 7 |  |
| Render | 12 | 1 | 2 | 6 | 3 | 5 | prop_surfs, sync_props; apply_fx, sync_effects |
| Director | 27 | 1 | 5 | 12 | 1 | 16 |  |
| Gen | 84 | 5 | 3 | 6 | 1 | 79 |  |
| World | 10 | 1 | 1 | 6 | 2 | 3 | collide_circle, collide_circle_at, collide_circle_boxes |
| Net | 33 | 2 | 2 | 6 | 3 | 24 | door, kerb, out, pave; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

fight.rs (42), jobs.rs (23), stealth.rs (21), gang.rs (19), jobs/run.rs (17), sim/people.rs (15), prejudice.rs (14), sim/cars.rs (12), sim/hazards.rs (12), sim.rs (11), sim/moves.rs (8), driven.rs (7), sim/police.rs (6), animals.rs (4), bus.rs (3), sim/graph.rs (3), crowd.rs (2), sim/camera.rs (1)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| town/graph.rs | 60 | 14 | 3 | 10 | 68% | build_plot, build_site, guest_house / front_range, promenade, surface_y_graph |
| fight.rs | 71 | 11 | 1 | 10 | 86% |  |
| tex.rs | 91 | 28 | 1 | 25 | 68% |  |
| town/places.rs | 35 | 10 | 3 | 6 | 34% | bus_station, fence_run, field / fair, glass, gline |
| stealth.rs | 57 | 15 | 1 | 11 | 70% |  |
| town.rs | 86 | 7 | 1 | 6 | 93% |  |
| jobs.rs | 45 | 10 | 4 | 6 | 60% | close_board, hint_due, lost / board_put, board_spawn, default / banner, clocks, fresh_start |
| render/people.rs | 28 | 14 | 3 | 7 | 18% | blend, pose_helpers, pose_ragdoll / sync_humans, sync_player, sync_rider |
| meshgen.rs | 58 | 24 | 5 | 19 | 24% | file, hwm_tangents, mend_normals / col, gloss, glow / car_info, json_numbers, parse_car_info |
| render.rs | 21 | 6 | 1 | 4 | 71% |  |
| sim/moves.rs | 21 | 11 | 2 | 8 | 29% | ahead, dodging, hit_scale |
| gang.rs | 50 | 8 | 1 | 6 | 84% |  |
| roads/ground.rs | 33 | 9 | 1 | 8 | 76% |  |
| story/data.rs | 38 | 26 | 2 | 19 | 16% | parse_cond, parse_effects, tail |
| story/director.rs | 42 | 14 | 1 | 13 | 69% |  |
| roads/layout.rs | 24 | 13 | 2 | 10 | 33% | parse, pt, site_half |
| jobs/catalog.rs | 35 | 24 | 2 | 17 | 11% | find_plot, find_plots, lot_name |
| fx.rs | 23 | 15 | 2 | 10 | 17% | default, new, pose_diamonds |
| sim/cars.rs | 25 | 10 | 1 | 6 | 52% |  |
| world.rs | 40 | 15 | 2 | 10 | 42% | lattice, rugged_proc, ruggedness |
| story/check.rs | 16 | 6 | 1 | 4 | 62% |  |
| sim/people.rs | 22 | 4 | 2 | 2 | 59% | board_view, door_open, duration |
| jobs/run.rs | 17 | 3 | 1 | 2 | 88% |  |
| prejudice.rs | 24 | 7 | 1 | 6 | 75% |  |
| roads.rs | 62 | 10 | 1 | 8 | 84% |  |
| gfx.rs | 20 | 10 | 1 | 8 | 50% |  |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| town/docks.rs | 16 | 6 | 1 | 3 | 56% |  |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15365, land, moor |
| js.rs | 33 | 33 | 0 | 33 | 3% |  |
| math.rs | 18 | 13 | 1 | 11 | 28% |  |

### Who touches `Sim`'s fields (files other than Sim's own; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| fight.rs | 14 | 391 | 116 | boxing:176, player:81, humans:70, fx:21, rng:10, world:7, cam:6, cars:4 |
| stealth.rs | 10 | 269 | 94 | stealth:125, player:60, fx:22, boxing:15, world:12, time:12, humans:12, cars:5 |
| gang.rs | 14 | 181 | 41 | gang:75, cars:28, player:23, humans:15, boxing:12, world:7, fx:6, rng:4 |
| prejudice.rs | 11 | 152 | 60 | prej:61, player:27, humans:19, fx:15, boxing:9, cars:7, heat:6, world:5 |
| jobs.rs | 10 | 142 | 58 | jobs:82, player:28, cars:15, fx:6, cam:4, discovered:3, world:1, pickups:1 |
| jobs/run.rs | 10 | 130 | 56 | player:41, jobs:31, cars:28, fx:12, props:6, world:4, pickups:4, humans:2 |
| app/commands.rs | 7 | 74 | 45 | player:45, cars:11, cam:10, humans:4, courses:2, world:1, rng:1 |
| story/director.rs | 10 | 66 | 33 | cars:15, player:14, jobs:11, humans:7, fx:6, cam:5, world:3, props:2 |
| story/director/stage.rs | 8 | 58 | 24 | player:23, jobs:14, boxing:8, humans:6, cars:3, fx:2, heat:1, driven:1 |
| app.rs | 16 | 55 | 11 | player:12, cam:11, cars:7, heat:7, humans:3, world:2, prompt:2, district:2 |
| sim/moves.rs | 7 | 50 | 9 | player:24, cars:7, world:6, cam:6, fx:4, time:2, boxing:1 |
| animals.rs | 6 | 43 | 12 | horses:16, player:14, courses:7, world:3, cars:2, rng:1 |
| crowd.rs | 8 | 36 | 6 | crowd:14, rng:8, humans:4, world:3, time:3, player:2, cars:1, hour:1 |
| sim/graph.rs | 5 | 31 | 4 | rng:18, player:4, cars:4, humans:4, force_trap:1 |
| driven.rs | 3 | 26 | 12 | cars:10, driven:9, player:7 |
| story/director/cut.rs | 3 | 26 | 8 | player:19, humans:6, cars:1 |
| gesture.rs | 3 | 25 | 7 | player:12, humans:8, cam:5 |
| render/people.rs | 6 | 25 | 0 | player:9, cam:7, boxing:4, cars:3, humans:1, gang:1 |
| app/photo.rs | 4 | 18 | 12 | cam:12, player:4, cars:1, courses:1 |
| render.rs | 7 | 15 | 1 | cam:5, world:4, fx:2, player:1, cars:1, pickups:1, props:1 |
| render/stealthgfx.rs | 2 | 10 | 0 | stealth:8, player:2 |
| bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rng:1 |
| render/cars.rs | 4 | 7 | 0 | player:2, cars:2, heat:2, cam:1 |
| story/director/camera.rs | 3 | 6 | 0 | player:3, cars:2, world:1 |
| render/traps.rs | 3 | 4 | 0 | cam:2, horses:1, courses:1 |
| render/far.rs | 2 | 3 | 0 | player:2, world:1 |
| render/fightgfx.rs | 3 | 3 | 0 | world:1, cam:1, prej:1 |
| radio.rs | 2 | 2 | 0 | player:1, cars:1 |
| render/lights.rs | 2 | 2 | 0 | cam:1, stealth:1 |
| story/data.rs | 2 | 2 | 2 | props:1, hour:1 |
| story.rs | 1 | 1 | 1 | jobs:1 |

Sim fields by number of other files touching them: player:26, cars:23, world:17, cam:17, humans:14, fx:11, jobs:9, heat:8, boxing:8, rng:7, props:6, gang:6, time:5, pickups:4, courses:4, hour:4, prej:4, stealth:4, crowd:3, discovered:2, horses:2, driven:2, skid:1, prompt:1, district:1, force_trap:1

Sim: 34 fields; touched from 31 other files; 1862 external refs, 615 external writes (Sim's own files: sim.rs, sim/camera.rs, sim/cars.rs, sim/hazards.rs, sim/people.rs, sim/police.rs; counting every file but sim.rs as outside: 775).

## Complexity (generated by complexity.py)

core non-test functions: 1499; LOC median 9, p90 51, p99 177, max 410

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 845 | 13% |
| 11-25 | 331 | 18% |
| 26-50 | 169 | 20% |
| 51-100 | 110 | 25% |
| 101-200 | 33 | 15% |
| 201-... | 11 | 10% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| sim/moves.rs | foot | 292 | 410 | 129 | 5 | 5 | 68 |
| story/check.rs | check | 291 | 381 | 165 | 7 | 13 | 6 |
| roads/build.rs | planarize | 221 | 361 | 111 | 7 | 3 | 16 |
| jobs/catalog.rs | build_job | 584 | 310 | 65 | 4 | 13 | 141 |
| app/commands.rs | command | 114 | 261 | 112 | 5 | 38 | 34 |
| stealth.rs | update_guards | 949 | 251 | 87 | 7 | 6 | 32 |
| sim/cars.rs | car_ai | 423 | 237 | 99 | 6 | 2 | 67 |
| render/people.rs | pose_human | 558 | 236 | 79 | 4 | 3 | 136 |
| story/gen.rs | scenario | 232 | 223 | 38 | 8 | 13 | 11 |
| fx.rs | update | 451 | 222 | 58 | 6 | 6 | 114 |
| town/graph.rs | edge_surface | 438 | 216 | 96 | 6 | 5 | 83 |
| sim.rs | step | 401 | 187 | 54 | 5 | 0 | 18 |
| story/data.rs | parse_scene | 985 | 187 | 92 | 8 | 19 | 0 |
| story/director/stage.rs | tick | 387 | 184 | 69 | 7 | 13 | 11 |
| fight.rs | fighter_update | 853 | 177 | 94 | 8 | 4 | 63 |
| town/graph.rs | node_surface | 675 | 177 | 44 | 7 | 3 | 78 |
| render.rs | new | 203 | 171 | 10 | 3 | 0 | 85 |
| roads/picture.rs | render | 191 | 170 | 87 | 5 | 10 | 38 |
| jobs/run.rs | job_tick | 216 | 160 | 82 | 4 | 7 | 10 |
| story/director/stage.rs | enter | 175 | 155 | 62 | 7 | 18 | 7 |
| crowd.rs | place_spots | 136 | 152 | 53 | 5 | 16 | 190 |
| render/cars.rs | sync_cars | 475 | 148 | 67 | 5 | 3 | 10 |
| sim/hazards.rs | update_props | 449 | 137 | 37 | 6 | 3 | 36 |
| roads/ground.rs | new | 304 | 135 | 32 | 4 | 4 | 14 |
| sim/cars.rs | car_physics | 674 | 135 | 52 | 4 | 0 | 54 |
| plan.rs | parse | 260 | 134 | 64 | 6 | 9 | 0 |
| webgpu/src/lib.rs | load_step | 100 | 130 | 42 | 5 | 3 | 2 |
| roads/layout.rs | plots | 758 | 128 | 43 | 5 | 3 | 17 |
| story/director.rs | start | 272 | 126 | 54 | 4 | 10 | 4 |
| boxing.rs | pose | 389 | 125 | 27 | 4 | 5 | 126 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| app/commands.rs | command | 38 |
| tex.rs | generate | 28 |
| story/data.rs | parse_stage | 22 |
| tex.rs | tile_m | 22 |
| story/data.rs | name | 20 |
| plan.rs | from_char | 19 |
| story/data.rs | parse_effects | 19 |
| story/data.rs | parse_scene | 19 |
| plan.rs | to_char | 18 |
| stealth.rs | stealth_command | 18 |
| story/director.rs | apply | 18 |
| story/director/stage.rs | enter | 18 |

Functions nested 7+ braces deep: 14; with > 100 decision points: 4; > 50: 25

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 11713; named `const` items: 487 (ratio 24:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| town/places.rs | 1257 | 2448 | 195 | 1 | 20 | 236 |
| tex.rs | 1540 | 1292 | 84 | 86 | 7 | 188 |
| town/graph.rs | 2014 | 921 | 46 | 17 | 27 | 218 |
| town.rs | 1149 | 858 | 75 | 9 | 14 | 293 |
| town/docks.rs | 471 | 635 | 135 | 9 | 5 | 219 |
| fx.rs | 626 | 373 | 60 | 7 | 13 | 268 |
| crowd.rs | 468 | 269 | 57 | 7 | 3 | 220 |
| beasts.rs | 300 | 261 | 87 | 2 | 4 | 250 |
| sim/cars.rs | 834 | 251 | 30 | 5 | 3 | 230 |
| fight.rs | 1634 | 246 | 15 | 3 | 23 | 530 |
| render/people.rs | 914 | 238 | 26 | 10 | 6 | 363 |
| boxing.rs | 406 | 222 | 55 | 5 | 7 | 186 |
| jobs/catalog.rs | 796 | 171 | 21 | 3 | 16 | 248 |
| gesture.rs | 428 | 164 | 38 | 11 | 5 | 226 |
| roads/layout.rs | 817 | 157 | 19 | 3 | 15 | 372 |
| stealth.rs | 1228 | 140 | 11 | 14 | 11 | 468 |
| models.rs | 111 | 139 | 125 | 10 | 0 | 126 |
| town/signs.rs | 286 | 139 | 49 | 0 | 1 | 209 |
| sim/people.rs | 735 | 137 | 19 | 6 | 0 | 153 |
| town/water.rs | 66 | 130 | 197 | 2 | 5 | 316 |
| render/moves.rs | 206 | 126 | 61 | 1 | 5 | 221 |
| render.rs | 578 | 119 | 21 | 2 | 13 | 388 |
| gang.rs | 802 | 113 | 14 | 2 | 16 | 382 |
| sim/hazards.rs | 627 | 113 | 18 | 1 | 0 | 139 |
| sim/moves.rs | 806 | 111 | 14 | 28 | 3 | 212 |

Lines over 160 characters: 439 of 38426 code lines (1.1%).
Files over 1000 code lines: 7 (town/graph.rs 2014, fight.rs 1634, tex.rs 1540, town/places.rs 1257, stealth.rs 1228, town.rs 1149, story/data.rs 1044); they hold 26% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::command` arms: 43; hw.mjs PASS_THROUGH: 43; README command rows: 43; scenario files: 89

- in PASS_THROUGH but no `App::command` arm (silently ignored by the game: "Unknown commands are ignored"): none
- `App::command` arms not in PASS_THROUGH (only reachable as `cmd ...`): none
- arms not documented in README: none
- README rows with no arm: none
- scenario ops neither harness-native nor PASS_THROUGH (a run fails "unknown step"): none
- arms never used by any scenario: ['bolt', 'own', 'prej', 'seed']

### Snapshot fields

Keys produced by the 10 snapshot functions: 210 (+11 radio_* from main.js). Keys the scenarios assert on: 120. README-documented: 193 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): none
- produced but never asserted anywhere: 101 (air_h, alerted, armor, blown, boarding, bolting, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_down, box_foe_guard, box_foe_stamina, box_guard, box_last, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, cam_yaw, clock, detect, dodge, dog_kmh, dogs_on, g0_dist, g0_lz, g1_cause, g1_dist, g1_lx, g1_lz, g1_state, g1_sus ...)
- produced but not in README: ['g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol']
- documented in README but not produced: ['chore_core', 'jobs_overview'] (heuristic: only names that look like fields)
- produced by more than one function (later key silently wins in JSON.parse): none

### window.hw bridge (js.rs extern fns vs main.js)

Rust imports 28 functions from `window.hw`; main.js defines 28.
- imported by Rust but not defined in main.js (a wasm-bindgen import that throws at call time): none
- defined in main.js but not imported: none

### Key bits (js.rs K_* and the table js::KEYS, which main.js builds its key map and hwTest.bits from; the Fyrox desktop mapping uses the K_* constants)

- K_* constants: 22; hwTest.bits: 22
- bits in hwTest with no K_* constant (used via numeric literals or not at all): []
- K_* bits not drivable from a scenario: none

### HUD string

`App::hud` writes a JSON object with 19 named fields; main.js reads positional `f[N]` indexes: none.


### Registration points: shared hub files a gameplay feature has to be wired into

| feature | hub files touched (of 9) | which |
|---|---|---|
| gang | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| prejudice | 6 | sim.rs, render.rs, lib.rs, main.js, hw.mjs, README.md |
| boxing | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| moves | 7 | sim.rs, app.rs, render.rs, js.rs, director.rs, main.js, README.md |
| fx | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| story | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| jobs | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| radio | 6 | app.rs, js.rs, lib.rs, main.js, hw.mjs, README.md |

Mean: 7.8 hub files per feature.

Counting code only (no comments; for Rust no tests):

| feature | hub files touched (of 9) | which |
|---|---|---|
| gang | 7 | sim.rs, app.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| prejudice | 4 | sim.rs, lib.rs, hw.mjs, README.md |
| boxing | 6 | sim.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| moves | 5 | sim.rs, app.rs, render.rs, main.js, README.md |
| fx | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| story | 6 | app.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| jobs | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| radio | 4 | lib.rs, main.js, hw.mjs, README.md |

Mean, code only: 6.0 hub files per feature.

## Tests (generated by tests.py)

core #[test] functions: 174 (5 #[ignore]d: reports/pictures run by hand). 87 (50%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 87 test a module through its own API.
Modules with no tests: 36 holding 12959 of 35373 code lines (37%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| story::data | 1044 | 0 | 0 | 0 | 0 | 0.0 |
| render::people | 914 | 0 | 0 | 0 | 0 | 0.0 |
| sim::cars | 834 | 0 | 0 | 0 | 0 | 0.0 |
| jobs::catalog | 796 | 0 | 0 | 0 | 0 | 0.0 |
| sim::people | 735 | 0 | 0 | 0 | 0 | 0.0 |
| story::check | 636 | 0 | 0 | 0 | 0 | 0.0 |
| sim::hazards | 627 | 0 | 0 | 0 | 0 | 0.0 |
| jobs::run | 601 | 0 | 0 | 0 | 0 | 0.0 |
| roads::patterns | 576 | 0 | 0 | 0 | 0 | 0.0 |
| roads::build | 542 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::stage | 533 | 0 | 0 | 0 | 0 | 0.0 |
| render::cars | 531 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 471 | 0 | 0 | 0 | 0 | 0.0 |
| story::gen | 449 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::cut | 383 | 0 | 0 | 0 | 0 | 0.0 |
| app::commands | 349 | 0 | 0 | 0 | 0 | 0.0 |
| roads::picture | 347 | 0 | 0 | 0 | 0 | 0.0 |
| beasts | 300 | 0 | 0 | 0 | 0 | 0.0 |
| sim::police | 288 | 0 | 0 | 0 | 0 | 0.0 |
| town::signs | 286 | 0 | 0 | 0 | 0 | 0.0 |
| sim::graph | 269 | 0 | 0 | 0 | 0 | 0.0 |
| render::traps | 232 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 206 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::camera | 133 | 0 | 0 | 0 | 0 | 0.0 |
| models | 111 | 0 | 0 | 0 | 0 | 0.0 |
| math | 96 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 94 | 0 | 0 | 0 | 0 | 0.0 |
| roads::spots | 90 | 0 | 0 | 0 | 0 | 0.0 |
| render::far | 86 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 74 | 0 | 0 | 0 | 0 | 0.0 |
| app::photo | 68 | 0 | 0 | 0 | 0 | 0.0 |
| sim::camera | 67 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 66 | 0 | 0 | 0 | 0 | 0.0 |
| feature | 51 | 0 | 0 | 0 | 0 | 0.0 |
| story::places | 38 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 36 | 0 | 0 | 0 | 0 | 0.0 |
| radio | 27 | 0 | 0 | 0 | 0 | 0.0 |
| render::lights | 27 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 27 | 0 | 0 | 0 | 0 | 0.0 |
| grid | 10 | 0 | 0 | 0 | 0 | 0.0 |
| sun | 9 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph | 2014 | 1 | 0 | 0 | 149 | 0.5 |
| fight | 1634 | 9 | 0 | 7 | 270 | 5.5 |
| tex | 1540 | 1 | 0 | 0 | 68 | 0.6 |
| town::places | 1257 | 1 | 0 | 0 | 41 | 0.8 |
| stealth | 1228 | 7 | 0 | 3 | 131 | 5.7 |
| town | 1149 | 1 | 0 | 0 | 18 | 0.9 |
| story::director | 930 | 3 | 0 | 3 | 110 | 3.2 |
| meshgen | 852 | 5 | 0 | 0 | 164 | 5.9 |
| roads::layout | 817 | 4 | 0 | 0 | 85 | 4.9 |
| jobs | 814 | 19 | 1 | 13 | 459 | 23.3 |
| sim::moves | 806 | 9 | 1 | 9 | 283 | 11.2 |
| gang | 802 | 5 | 0 | 4 | 148 | 6.2 |
| roads::ground | 773 | 1 | 0 | 0 | 91 | 1.3 |
| roads | 639 | 13 | 1 | 5 | 392 | 20.3 |
| fx | 626 | 3 | 0 | 0 | 82 | 4.8 |
| world | 601 | 4 | 1 | 1 | 86 | 6.7 |
| render | 578 | 8 | 0 | 5 | 340 | 13.8 |
| sim | 536 | 15 | 0 | 15 | 463 | 28.0 |
| prejudice | 499 | 4 | 0 | 3 | 108 | 8.0 |
| crowd | 468 | 4 | 0 | 3 | 131 | 8.5 |
| gesture | 428 | 2 | 0 | 0 | 24 | 4.7 |
| boxing | 406 | 3 | 0 | 0 | 80 | 7.4 |
| plan | 401 | 3 | 0 | 0 | 43 | 7.5 |
| animals | 367 | 3 | 0 | 3 | 94 | 8.2 |
| app | 364 | 7 | 0 | 6 | 290 | 19.2 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| gfx | 258 | 7 | 0 | 3 | 233 | 27.1 |
| face | 231 | 2 | 0 | 0 | 34 | 8.7 |
| js | 209 | 2 | 0 | 0 | 55 | 9.6 |
| ragdoll | 177 | 6 | 0 | 0 | 146 | 33.9 |
| driven | 167 | 1 | 0 | 1 | 43 | 6.0 |
| render::fightgfx | 159 | 1 | 0 | 0 | 12 | 6.3 |
| bus | 126 | 2 | 0 | 1 | 56 | 15.9 |
| story | 85 | 11 | 1 | 2 | 272 | 129.4 |
| json | 66 | 2 | 0 | 0 | 18 | 30.3 |

By component (a submodule may be covered by its parent's tests): no tests at all in beasts (300 LOC), models (111 LOC), math (96 LOC), feature (51 LOC), (lib) (36 LOC). Test density per component: town 0.6/kLOC, story 3.3/kLOC, sim 5.8/kLOC, roads 4.8/kLOC, render 3.2/kLOC, jobs 8.6/kLOC, fight 5.5/kLOC, tex 0.6/kLOC, stealth 5.7/kLOC, meshgen 5.9/kLOC, gang 6.2/kLOC, app 9.0/kLOC, fx 4.8/kLOC, world 6.7/kLOC, prejudice 8.0/kLOC, crowd 8.5/kLOC, gesture 4.7/kLOC, boxing 7.4/kLOC, plan 7.5/kLOC, animals 8.2/kLOC, docks 16.3/kLOC

### Harness scenarios

89 scenarios; 5 assert nothing (pure screenshot/looking); 828 expect/until checks in all; 1189 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 49 | border, boxing, bus, bypass-bridge, coursing, driving, dusk, enter-car, escape, faces ... |
| world/town | 24 | beck, border, boxing, bus, docks, estate, gang, job-fair, job-match, job-stall ... |
| animals | 21 | border, bypass-bridge, coursing, gang, headlamps, home, horses, job-fair, job-gry, joints ... |
| jobs | 19 | boards, fair-fight, job-boot, job-chippy, job-fair, job-fetch, job-gry, job-hay, job-lift, job-match ... |
| story | 15 | story-01-out, story-02-the-green, story-03-graft, story-04-the-old-man, story-05-crossing-over, story-06-market-day, story-06-the-horse-fair, story-07-the-approach, story-08-the-ordeal, story-09-the-exchange ... |
| fight | 6 | boxing, fair-fight, story-05-crossing-over, story-06-the-horse-fair, story-10-the-warehouse, story-11-the-viaduct |
| fx | 4 | fire, job-lift, trap, vehicles |
| gang | 4 | gang, stealth, story-05-crossing-over, story-11-the-road-back |
| bus | 1 | bus |
| sim::moves | 1 | moves |
| radio | 1 | radio |

Screenshot-only scenarios: districts, player, skeleton, walkcycle, water

## Change history (generated by history.py)

Non-merge commits: 181 (history spans 2026-11-21 .. 2026-11-23); merges: 33.
Files per non-merge commit (code+docs, generated excluded): median 5, p75 9, p90 16, max 110.
Areas per commit (core, fyrox, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 3, p90 5.

### Of 135 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| tools | 67 | 50% |
| other | 66 | 49% |
| scenarios | 34 | 25% |
| docs | 30 | 22% |
| harness-code | 21 | 16% |
| webgpu | 19 | 14% |
| page | 17 | 13% |
| tasks | 12 | 9% |
| map-data | 9 | 7% |
| fyrox | 8 | 6% |
| story | 8 | 6% |
| blender | 5 | 4% |
| executor | 3 | 2% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/town/graph.rs | 22 | 2662 | 2358 | 51876 |
| core/src/render.rs | 37 | 6527 | 1084 | 40108 |
| core/src/sim.rs | 35 | 7488 | 1129 | 39515 |
| core/src/fight.rs | 16 | 2459 | 2191 | 35056 |
| core/src/tex.rs | 14 | 2052 | 1812 | 25368 |
| core/src/app.rs | 53 | 3177 | 452 | 23956 |
| core/src/jobs.rs | 16 | 5647 | 1476 | 23616 |
| core/src/town.rs | 16 | 3403 | 1357 | 21712 |
| core/src/town/places.rs | 14 | 1883 | 1419 | 19866 |
| core/src/meshgen.rs | 15 | 1340 | 1260 | 18900 |
| executor-wasm/main.js | 17 | 1347 | 1075 | 18275 |
| core/src/story/director.rs | 17 | 3493 | 1072 | 18224 |
| assets/hwm.py | 8 | 2272 | 2074 | 16592 |
| core/src/stealth.rs | 10 | 1856 | 1616 | 16160 |
| core/src/gang.rs | 14 | 1339 | 1139 | 15946 |
| core/src/sim/moves.rs | 12 | 1350 | 1289 | 15468 |
| core/src/world.rs | 17 | 2458 | 852 | 14484 |
| core/src/roads/layout.rs | 13 | 1133 | 943 | 12259 |
| core/src/roads/ground.rs | 11 | 1201 | 1055 | 11605 |
| assets/person_kit.py | 6 | 2102 | 1752 | 10512 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/app.rs | core/src/sim.rs | 18 | 34% | 51% |
| core/src/app.rs | core/src/render.rs | 17 | 32% | 46% |
| core/src/app.rs | executor-wasm/main.js | 16 | 30% | 94% |
| core/src/app.rs | core/src/js.rs | 15 | 28% | 88% |
| core/src/app.rs | harness/hw.mjs | 13 | 25% | 76% |
| core/src/render.rs | core/src/sim.rs | 12 | 32% | 34% |
| core/src/app.rs | core/src/world.rs | 10 | 19% | 59% |
| core/src/js.rs | executor-wasm/main.js | 10 | 59% | 59% |
| core/src/app.rs | core/src/feature.rs | 9 | 17% | 100% |
| core/src/app.rs | tools/maint/contracts.py | 9 | 17% | 90% |
| core/src/app.rs | core/src/lib.rs | 9 | 17% | 75% |
| core/src/render.rs | webgpu/src/lib.rs | 9 | 24% | 69% |
| core/src/roads/layout.rs | core/src/town/graph.rs | 9 | 69% | 41% |
| core/src/fight.rs | core/src/gang.rs | 9 | 56% | 64% |
| core/src/sim.rs | executor-wasm/main.js | 9 | 26% | 53% |
| core/src/lib.rs | core/src/sim.rs | 8 | 67% | 23% |
| core/src/town.rs | core/src/town/places.rs | 8 | 50% | 57% |
| core/src/fight.rs | core/src/sim.rs | 8 | 50% | 23% |
| core/src/jobs.rs | core/src/sim.rs | 8 | 50% | 23% |
| core/src/town.rs | core/src/town/graph.rs | 8 | 50% | 36% |
| core/src/app.rs | core/src/jobs.rs | 8 | 15% | 50% |
| core/src/sim.rs | core/src/story/director.rs | 8 | 23% | 47% |
| core/src/sim.rs | core/src/world.rs | 8 | 23% | 47% |
| core/src/js.rs | core/src/sim.rs | 8 | 47% | 23% |
| core/src/render.rs | core/src/town/graph.rs | 8 | 22% | 36% |
| webgpu/src/lib.rs | webgpu/src/sky.rs | 7 | 54% | 70% |
| core/src/roads/ground.rs | core/src/town/graph.rs | 7 | 64% | 32% |
| core/src/gfx.rs | core/src/render.rs | 7 | 64% | 19% |
| core/src/gfx.rs | webgpu/src/lib.rs | 7 | 64% | 54% |
| core/src/app.rs | core/src/sim/moves.rs | 7 | 13% | 58% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (16); core/src/app.rs + harness/hw.mjs (13); core/src/js.rs + executor-wasm/main.js (10); core/src/app.rs + tools/maint/contracts.py (9); core/src/render.rs + webgpu/src/lib.rs (9); core/src/sim.rs + executor-wasm/main.js (9); core/src/gfx.rs + webgpu/src/lib.rs (7); core/src/render.rs + executor-wasm/main.js (7); core/src/render.rs + harness/hw.mjs (7); executor-wasm/main.js + harness/hw.mjs (6); core/src/app.rs + game/src/lib.rs (5); core/src/app.rs + webgpu/src/lib.rs (5); harness/hw.mjs + webgpu/src/lib.rs (5); core/src/sim.rs + harness/hw.mjs (5); core/src/render.rs + game/src/lib.rs (4)

### Merge-conflict hotspots: files changed on both sides of a merge (33 merges)

| file | merges where both sides changed it |
|---|---|
| harness/TASKS.md | 15 |
| core/src/render.rs | 14 |
| harness/README.md | 13 |
| core/src/app.rs | 11 |
| harness/hw.mjs | 9 |
| core/src/sim.rs | 7 |
| executor-wasm/main.js | 7 |
| core/src/js.rs | 6 |
| core/src/town/graph.rs | 4 |
| core/src/lib.rs | 4 |
| webgpu/src/lib.rs | 3 |
| core/src/town/places.rs | 3 |
| executor-wasm/styles.css | 3 |
| executor-wasm/index.html | 3 |
| core/src/town.rs | 3 |
| core/src/gfx.rs | 2 |
| core/src/tex.rs | 2 |
| docs/STORY_PIPELINE.md | 2 |
| core/src/world.rs | 2 |
| README.md | 2 |
| story/scenes/11-the-viaduct.txt | 1 |
| story/scenes/08-the-ordeal.txt | 1 |
| story/scenes/11-the-road-back.txt | 1 |
| story/scenes/12-the-papers.txt | 1 |
| story/scenes/07-the-approach.txt | 1 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 1431 of 44528 lines (3.2%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 279 | 1460 | 19% |
| assets/player.py | 252 | 792 | 32% |
| assets/hwm.py | 180 | 1842 | 10% |
| assets/carkit.py | 104 | 1227 | 8% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| core/src/story/gen.rs | 62 | 351 | 18% |
| webgpu/src/fire.rs | 32 | 266 | 12% |
| harness/cutscenes.mjs | 29 | 475 | 6% |
| harness/hw.mjs | 29 | 219 | 13% |
| core/src/jobs/catalog.rs | 28 | 671 | 4% |
| core/src/world.rs | 25 | 471 | 5% |
| assets/horse.py | 23 | 158 | 15% |
| core/src/gang.rs | 20 | 632 | 3% |
| core/src/sim/police.rs | 20 | 235 | 9% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (140); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (40); harness/cutscenes.mjs ~ harness/hw.mjs (14); assets/horse.py ~ assets/shapes.py (10); core/src/gang.rs ~ core/src/sim/police.rs (10); assets/cart.py ~ assets/horse.py (3); assets/cart.py ~ assets/vardo.py (3); assets/hare.py ~ assets/hound.py (3); assets/horse.py ~ assets/vardo.py (2); core/src/story/director.rs ~ core/src/story/director/stage.rs (2); assets/people.py ~ assets/props.py (1); core/src/gesture.rs ~ core/src/roads/layout.rs (1); core/src/math.rs ~ webgpu/src/fire.rs (1); core/src/render/cars.rs ~ core/src/render/traps.rs (1)

### renamed: 1960 of 44528 lines (4.4%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 290 | 1460 | 20% |
| assets/player.py | 263 | 792 | 33% |
| assets/hwm.py | 151 | 1842 | 8% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| assets/carkit.py | 74 | 1227 | 6% |
| core/src/story/gen.rs | 74 | 351 | 21% |
| core/src/tex.rs | 70 | 1277 | 5% |
| core/src/story/data.rs | 55 | 815 | 7% |
| assets/trees.py | 44 | 824 | 5% |
| core/src/world.rs | 41 | 471 | 9% |
| core/src/town/places.rs | 40 | 1011 | 4% |
| harness/cutscenes.mjs | 36 | 475 | 8% |
| harness/hw.mjs | 35 | 219 | 16% |
| core/src/jobs/catalog.rs | 33 | 671 | 5% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (124); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (29); harness/cutscenes.mjs ~ harness/hw.mjs (15); assets/horse.py ~ assets/shapes.py (13); core/src/gang.rs ~ core/src/prejudice.rs (7); core/src/gang.rs ~ core/src/sim/police.rs (7); core/src/fight.rs ~ core/src/gang.rs (6); core/src/sim/moves.rs ~ core/src/tex.rs (6); assets/cart.py ~ assets/vardo.py (5); core/src/fight.rs ~ core/src/prejudice.rs (5); assets/carkit.py ~ assets/trees.py (3); assets/people.py ~ assets/player.py (3); core/src/fx.rs ~ webgpu/src/fire.rs (3); harness/cutscenes.mjs ~ harness/story.mjs (3)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 18 | 18 | 1 | 1 |  |
| core/MAP.md | 12 | 11 | 36 | 36 | harness/out/roads/town.png |
| harness/README.md | 50 | 43 | 27 | 27 | executor-wasm/pkg/, executor-wasm/pkg-webgpu/, harness/out/, assets/music, assets/out/, assets/out/player_q_sheet.png, story/*.rs |
| docs/STORY_PIPELINE.md | 44 | 33 | 23 | 23 | harness/out/story/check.txt, executor-wasm/pkg*, harness/out/story/build.json, harness/out/story/status.md, story/scenes/NN-name.txt, assets/music/, story/data.rs, story/check.rs, story/gen.rs, story/places.rs, story/director.rs |
| README.md | 17 | 16 | 0 | 0 | assets/music/ |
| assets/CARS.md | 7 | 7 | 0 | 0 |  |
| assets/PEOPLE.md | 12 | 10 | 0 | 0 | assets/out/person_tex_compare.png, assets/out/ |
| harness/docs/animals.md | 6 | 6 | 2 | 2 |  |
| harness/docs/fight.md | 5 | 5 | 1 | 1 |  |
| harness/docs/game.md | 10 | 10 | 6 | 6 |  |
| harness/docs/gang.md | 4 | 4 | 1 | 1 |  |
| harness/docs/jobs.md | 3 | 3 | 2 | 2 |  |
| harness/docs/moves.md | 5 | 5 | 0 | 0 |  |
| harness/docs/prejudice.md | 4 | 4 | 1 | 1 |  |
| harness/docs/stealth.md | 6 | 6 | 4 | 4 |  |
| harness/docs/story.md | 8 | 8 | 0 | 0 |  |

Overall: 189/211 path refs and 104/104 symbol refs resolve (93.0%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 137 code files (66609 lines): 0. `#[allow(dead_code|unused)]`: 1 (core/src/render.rs 1).
"<NAME> HOOK" comments marking where a feature is wired into shared files: 131 in 28 files (sim.rs 18, fight.rs 12, render/people.rs 11, app.rs 10, sim/people.rs 9, render.rs 8, gang.rs 5, prejudice.rs 5, sim/cars.rs 5, story/data.rs 5).

### include_bytes!/include_str! (compile-time coupling to data files)

51 includes; by top directory of the target: {'harness/': 1, 'core/': 17, 'executor-wasm/': 3, 'game/': 11, 'story/': 19}. Files including: {'core/src/app/tests.rs': 3, 'core/src/js.rs': 4, 'core/src/meshgen.rs': 11, 'core/src/plan.rs': 10, 'core/src/prejudice.rs': 1, 'core/src/roads.rs': 1, 'core/src/roads/tests.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 19}

### cfg switches

test: 44, feature="embed-models": 6, target_arch="wasm32": 4, feature="embed-textures": 2, feature="dylib": 2
