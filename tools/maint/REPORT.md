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

**Overall (weighted): 4.5 / 10**

| dimension | weight % | score | inputs -> sub-scores |
|---|---|---|---|
| 1 Module dependency structure | 15 | 3.2 | largest component cycle 28/30 -> 0.8; mutual component pairs 24 -> 0.4; component graph density 0.19 -> 5.0; core modules used per client [5, 7] -> 8.2 |
| 2 Cohesion | 12 | 2.6 | code in files >1000 lines 51% -> 3.2; Sim methods 215 in 12 files -> 1.7; largest file 3051 code lines -> 3.0 |
| 3 API surface and encapsulation | 15 | 3.8 | pub share of all struct fields 70% -> 2.6; external writes to Sim fields 782 from 21 files -> 0.2; top-level items pub 74% -> 3.2; string contracts: 0 mismatches, schema-checked: yes -> 10.0 |
| 4 Change coupling (history) | 15 | 4.1 | hub files per feature 8.0/9 -> 1.4; core commits also touching harness code / page 28% -> 5.0; busiest file in 33% of commits -> 2.2; top code merge hotspot in 52% of merges -> 3.9; median files per commit 5 -> 7.8 |
| 5 Two-client contract | 10 | 5.7 | core commits touching Fyrox client 6% -> 7.9; core commits touching WebGPU client 20% -> 5.7; core items imported by clients 73 -> 5.9; contract tests in gfx.rs 2 -> 3.3 |
| 6 Complexity | 8 | 4.8 | p90 function length 54 -> 6.6; core functions >100 lines 42 -> 3.3; core functions >50 decision points 25 -> 5.3; literals per named const 26:1 -> 4.1 |
| 7 Tests as a safety net | 12 | 4.8 | code in modules without tests 40% -> 5.0; end-to-end share of unit tests 53% -> 6.2; tests per kLOC 4.3 -> 2.9; harness checks 588, deterministic stepping: no -> 5.2 |
| 8 Duplication | 5 | 8.3 | exact clone lines 3.0% -> 8.2; renamed clone lines 4.1% -> 8.4 |
| 9 Docs and hygiene | 5 | 7.5 | doc code refs resolving 93.3% -> 6.6; TODO/FIXME 0 -> 10.0; dead-code allows 0 -> 10.0; harness/README.md changed on both sides of 57% of merges -> 3.3 |
| 10 Build/asset/parallel-work factors | 3 | 5.2 | core crate 33418 code lines in one compilation unit -> 4.1; core include_bytes! into game/assets 11 -> 6.3 |

## Module graph (generated by modgraph.py)

Components (top-level modules): 31; component edges: 166; density 0.18
File modules: 55; file edges: 267

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| world | 852 | 22 | 5 | 0.19 | 20 | meshgen, plan, math, roads, town |
| meshgen | 1238 | 18 | 4 | 0.18 | 34 | tex, models, math, gfx |
| roads | 3873 | 15 | 4 | 0.21 | 36 | tex, plan, math, world |
| sim | 5454 | 14 | 18 | 0.56 | 29 | docks, meshgen, math, world, fight, ragdoll, animals, roads, crowd, bus, boxing, jobs, gang, stealth, prejudice, fx, driven, gesture |
| math | 126 | 10 | 0 | 0.0 | 16 |  |
| gfx | 431 | 8 | 2 | 0.2 | 11 | meshgen, tex |
| boxing | 615 | 6 | 2 | 0.25 | 8 | meshgen, math |
| docks | 529 | 5 | 4 | 0.44 | 32 | app, roads, math, world |
| plan | 525 | 5 | 1 | 0.17 | 10 | world |
| tex | 1693 | 5 | 3 | 0.38 | 17 | meshgen, math, world |
| animals | 535 | 4 | 4 | 0.5 | 5 | sim, roads, town, world |
| bus | 235 | 4 | 3 | 0.43 | 4 | sim, roads, world |
| crowd | 665 | 4 | 5 | 0.56 | 4 | plan, world, roads, bus, sim |
| gesture | 566 | 4 | 8 | 0.67 | 16 | story, face, meshgen, world, gfx, render, models, sim |
| jobs | 2890 | 4 | 5 | 0.56 | 7 | meshgen, plan, world, roads, sim |
| render | 3197 | 4 | 21 | 0.84 | 12 | docks, math, world, models, meshgen, fight, jobs, boxing, tex, face, app, gang, fx, town, gfx, ragdoll, animals, beasts, prejudice, sim, gesture |
| town | 5935 | 4 | 11 | 0.73 | 12 | docks, meshgen, plan, math, world, gfx, animals, roads, crowd, bus, tex |
| face | 339 | 3 | 3 | 0.5 | 7 | meshgen, render, gfx |
| fight | 2040 | 3 | 6 | 0.67 | 4 | meshgen, world, roads, crowd, boxing, sim |
| fx | 847 | 3 | 5 | 0.62 | 4 | meshgen, math, gfx, world, sim |
| gang | 990 | 3 | 5 | 0.62 | 5 | world, crowd, roads, boxing, sim |
| models | 147 | 3 | 1 | 0.25 | 14 | meshgen |
| prejudice | 660 | 3 | 4 | 0.57 | 3 | story, sim, roads, world |
| story | 5053 | 3 | 9 | 0.75 | 7 | meshgen, face, world, roads, boxing, jobs, sim, js, gesture |
| app | 1230 | 2 | 16 | 0.89 | 2 | story, docks, meshgen, world, fight, gfx, render, roads, bus, jobs, prejudice, fx, town, js, gesture, sim |
| js | 235 | 2 | 0 | 0.0 | 49 |  |
| ragdoll | 200 | 2 | 2 | 0.5 | 2 | meshgen, world |
| beasts | 377 | 1 | 4 | 0.8 | 13 | gfx, meshgen, render, world |
| driven | 249 | 1 | 3 | 0.75 | 1 | sim, roads, world |
| stealth | 1487 | 1 | 8 | 0.89 | 3 | docks, meshgen, world, animals, roads, boxing, gang, sim |
| (root) | 39 | 0 | 0 | 0.0 | 0 |  |

### Cycles

Component-level strongly connected components (size>1): 1
- size 28: animals, app, beasts, boxing, bus, crowd, docks, driven, face, fight, fx, gang, gesture, gfx, jobs, meshgen, models, plan, prejudice, ragdoll, render, roads, sim, stealth, story, tex, town, world

Mutual (two-way) component pairs: 24 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| animals | sim | 3 | Driver, Sim, horse_stride | 2 | Course, Horse |
| animals | town | 1 | verge_horses | 1 | COURSE_MEN |
| app | docks | 1 | world | 1 | sun_at |
| app | render | 1 | Render | 1 | DEFAULT_HOUR |
| beasts | render | 11 | H, Surfs, blend, mesh_node, parts_surfaces, pivot, rot_x, rot_y | 13 | DogMood, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf, animate_dog, animate_hare |
| bus | sim | 6 | Ai, Car, CarKind, Driver, Sim, leave | 3 | BUS_WAIT, bus_next, bus_stop_at |
| crowd | sim | 4 | HKind, Human, Sim, lerp_angle | 1 | Stay |
| driven | sim | 3 | Ai, Driver, Sim | 1 | Driven |
| face | render | 4 | rot_x, rot_y, rot_z, smooth | 4 | NEAR, Rig, Want, rig |
| fight | sim | 7 | Driver, Fx, HKind, Human, Input, Sim, lerp_angle | 1 | Boxing |
| fx | sim | 3 | Car, CarKind, Fx | 2 | FUSE, WRECK_GONE |
| gang | sim | 9 | Ai, CAR_COLORS, CarKind, Driver, Fx, HKind, Sim, leave | 1 | Gang |
| gesture | render | 3 | rot_y, rot_z, smooth | 12 | *, Body, H_FIST, H_OPEN, H_REINS, H_RELAXED, HandRig, Perform |
| gesture | sim | 1 | Sim | 1 | Perform |
| gesture | story | 1 | line_secs | 5 | GESTURES, HANDS, Perform, once, seat |
| gfx | meshgen | 2 | MeshData, V3 | 2 | Light, Mesh |
| jobs | sim | 15 | CAR_COLORS, Car, CarKind, Driver, Fx, HKind, Input, PickKind | 1 | Jobs |
| meshgen | models | 1 | rest_joints | 4 | Geo, Parts, pal_uv, v3 |
| meshgen | tex | 6 | *, T_CARS, T_PEOPLE, T_PROPS, T_TREES, is_car | 1 | PERSON_COUNT |
| plan | world | 5 | CELL, District, block_center, road_x, road_z | 5 | H, I0, J0, plan, weight |
| prejudice | sim | 7 | Ai, CarKind, Driver, Fx, HKind, Sim, lerp_angle | 1 | Prejudice |
| roads | world | 9 | CELL, Rng, SHORE, cell_of, hash, road_x, road_z, ruggedness | 5 | cache, deck_y, height, net, uncache |
| sim | stealth | 3 | CROUCH_V, NoiseKind, Stealth | 9 | CarKind, Driver, Fx, HKind, Input, Move, Sim, WALK |
| town | world | 3 | *, ground_y, pier_z | 4 | district_graph, district_name_graph, gen_cell, surface_y_graph |

File-level SCCs (size>1): 1
- size 46: animals, app, beasts, boxing, bus, crowd, docks, driven, face, fight, fx, gang, gesture, gfx, jobs, meshgen, models, plan, prejudice, ragdoll, render, render::fightgfx, render::moves, render::stealthgfx, roads, roads::build, roads::ground, roads::layout, roads::patterns, roads::spots, sim, sim::graph, sim::moves, stealth, story, story::data, story::director, story::places, tex, town, town::dress, town::graph, town::places, town::rail, town::water, world

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| world | 852 | 27 | 6 | 0.18 |
| meshgen | 1238 | 25 | 4 | 0.14 |
| roads | 791 | 22 | 1 | 0.04 |
| sim | 3897 | 19 | 21 | 0.53 |
| gfx | 431 | 13 | 2 | 0.13 |
| town | 1356 | 12 | 9 | 0.43 |
| math | 126 | 10 | 0 | 0.0 |
| docks | 529 | 8 | 4 | 0.33 |
| roads::layout | 876 | 8 | 4 | 0.33 |
| tex | 1693 | 8 | 3 | 0.27 |
| boxing | 615 | 7 | 2 | 0.22 |
| plan | 525 | 7 | 1 | 0.12 |
| render | 2643 | 7 | 22 | 0.76 |
| roads::spots | 133 | 6 | 2 | 0.25 |
| gesture | 566 | 5 | 8 | 0.62 |
| jobs | 2890 | 5 | 7 | 0.58 |
| roads::ground | 460 | 5 | 3 | 0.38 |
| story::data | 1211 | 5 | 4 | 0.44 |
| animals | 535 | 4 | 4 | 0.5 |
| bus | 235 | 4 | 5 | 0.56 |
| crowd | 665 | 4 | 7 | 0.64 |
| face | 339 | 4 | 3 | 0.43 |
| fight | 2040 | 4 | 6 | 0.6 |
| models | 147 | 4 | 1 | 0.2 |
| fx | 847 | 3 | 5 | 0.62 |
| gang | 990 | 3 | 7 | 0.7 |
| prejudice | 660 | 3 | 4 | 0.57 |
| sim::graph | 316 | 3 | 2 | 0.4 |
| sim::moves | 1241 | 3 | 5 | 0.62 |
| story::director | 2209 | 3 | 10 | 0.77 |
| app | 1230 | 2 | 19 | 0.9 |
| js | 235 | 2 | 0 | 0.0 |
| ragdoll | 200 | 2 | 2 | 0.5 |
| roads::build | 600 | 2 | 1 | 0.33 |
| stealth | 1487 | 2 | 9 | 0.82 |
| story::places | 57 | 2 | 1 | 0.33 |
| town::graph | 1855 | 2 | 9 | 0.82 |
| beasts | 377 | 1 | 4 | 0.8 |
| driven | 249 | 1 | 3 | 0.75 |
| render::fightgfx | 208 | 1 | 7 | 0.88 |
| render::moves | 256 | 1 | 6 | 0.86 |
| render::stealthgfx | 90 | 1 | 2 | 0.67 |
| roads::patterns | 647 | 1 | 5 | 0.83 |
| story | 393 | 1 | 3 | 0.75 |
| story::check | 685 | 1 | 3 | 0.75 |
| town::dress | 127 | 1 | 6 | 0.86 |
| town::places | 1525 | 1 | 7 | 0.88 |
| town::rail | 34 | 1 | 1 | 0.5 |
| town::water | 93 | 1 | 1 | 0.5 |
| (lib) | 39 | 0 | 0 | 0.0 |
| roads::picture | 366 | 0 | 4 | 1.0 |
| story::gen | 498 | 0 | 2 | 1.0 |
| town::docks | 560 | 0 | 3 | 1.0 |
| town::far | 51 | 0 | 3 | 1.0 |
| town::signs | 334 | 0 | 4 | 1.0 |

### Clients -> chore_core

- **fyrox**: `app` (1: App); `gfx` (4: Changes, Mat, Mesh, Scene); `js` (11: K_1, K_A, K_CANCEL, K_D, K_FIRE, K_S, K_SHIFT, K_SPACE, K_USE, K_W, ready); `meshgen` (4: MeshData, embedded_png, palette_rgba, shipped_rough); `tex` (6: T_COUNT, T_SKY, generate, is_car, sun_dir, tint_gain)
- **webgpu**: `(root)` (1: nalgebra); `app` (3: App, DEFAULT_HOUR, sun_at); `fx` (1: WIND_DIR); `gfx` (9: Changes, Light, LightKind, Mat, Node, Scene, Skin, Sprite, SpriteKind); `js` (2: loading, ready); `meshgen` (9: MODEL_FILES, MeshData, V3, car_json_files, palette_rgba, provide_car_json, provide_model, shipped_png, shipped_rough); `tex` (22: T_ATLAS1, T_ATLAS2, T_BRICK, T_BRICK_BUFF, T_COBBLE, T_CONCRETE, T_CORRUG, T_COUNT, T_FIELD, T_GRASS, T_PANTILE, T_PAVE...)

### Client files -> core modules

- game/src/backend.rs: gfx(4), meshgen(4), tex(5)
- game/src/lib.rs: app(1), js(11), tex(1)
- webgpu/src/fire.rs: fx(1), gfx(2)
- webgpu/src/grass.rs: gfx(1), meshgen(1), tex(2)
- webgpu/src/lib.rs: app(1), gfx(2), js(2), meshgen(5), tex(2)
- webgpu/src/lights.rs: gfx(2)
- webgpu/src/mats.rs: gfx(1), meshgen(3), tex(19)
- webgpu/src/mirror.rs: (root)(1), gfx(4), meshgen(2)
- webgpu/src/sky.rs: app(2)
- webgpu/src/surfaces.rs: tex(6)

## API surface (generated by surface.py)

Top-level items: 382 pub, 135 private/pub(crate) (74% pub). Methods/assoc: 783 pub, 775 private (50% pub).
pub items (incl. methods) never named in any other file: 242.
Struct fields in core: 1662; pub: 1156 in 143 structs with pub fields (70%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| tex | 71 | 0 | 7 | 25 | 80 | 12 |
| js | 15 | 0 | 0 | 68 | 0 | 0 |
| roads | 19 | 0 | 1 | 53 | 3 | 3 |
| story::data | 33 | 0 | 3 | 35 | 11 | 23 |
| meshgen | 16 | 2 | 10 | 51 | 10 | 8 |
| sim | 27 | 0 | 1 | 35 | 50 | 15 |
| docks | 18 | 0 | 1 | 39 | 2 | 6 |
| jobs | 19 | 0 | 6 | 36 | 52 | 19 |
| world | 21 | 0 | 2 | 29 | 16 | 6 |
| stealth | 12 | 0 | 0 | 32 | 15 | 30 |
| sim::moves | 13 | 0 | 2 | 24 | 6 | 21 |
| story::director | 5 | 0 | 8 | 31 | 40 | 9 |
| gfx | 12 | 0 | 0 | 19 | 3 | 1 |
| plan | 7 | 0 | 1 | 22 | 7 | 6 |
| boxing | 7 | 0 | 0 | 18 | 0 | 5 |
| fight | 5 | 0 | 2 | 20 | 29 | 11 |
| gesture | 11 | 0 | 0 | 14 | 4 | 4 |
| math | 3 | 0 | 0 | 18 | 0 | 0 |
| roads::layout | 9 | 0 | 1 | 12 | 15 | 3 |
| roads::ground | 2 | 0 | 4 | 16 | 7 | 3 |
| gang | 3 | 0 | 3 | 14 | 13 | 1 |
| ragdoll | 9 | 0 | 2 | 7 | 2 | 2 |
| prejudice | 4 | 0 | 2 | 11 | 8 | 6 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| app | 1 | 0 | 2 | 13 | 6 | 10 |
| fx | 2 | 0 | 5 | 12 | 19 | 2 |
| models | 4 | 0 | 1 | 10 | 1 | 0 |
| animals | 5 | 0 | 1 | 8 | 7 | 2 |
| roads::build | 2 | 0 | 3 | 11 | 4 | 0 |
| crowd | 6 | 0 | 2 | 6 | 4 | 6 |
| bus | 2 | 0 | 1 | 8 | 3 | 3 |
| face | 2 | 0 | 8 | 8 | 3 | 0 |
| story::check | 2 | 0 | 1 | 8 | 9 | 7 |
| story::gen | 0 | 0 | 0 | 10 | 4 | 10 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| roads::picture | 1 | 0 | 1 | 7 | 6 | 1 |
| town | 2 | 0 | 2 | 4 | 91 | 2 |
| town::graph | 0 | 0 | 6 | 6 | 51 | 0 |
| driven | 1 | 0 | 0 | 4 | 4 | 0 |
| town::places | 2 | 0 | 1 | 3 | 37 | 5 |
| town::signs | 0 | 0 | 3 | 5 | 8 | 0 |
| story::places | 1 | 0 | 0 | 3 | 0 | 0 |
| render | 1 | 0 | 14 | 2 | 57 | 0 |
| render::stealthgfx | 1 | 0 | 0 | 2 | 1 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 7 | 0 |
| town::far | 1 | 0 | 0 | 1 | 2 | 0 |
| beasts | 0 | 5 | 1 | 1 | 11 | 0 |
| story | 0 | 0 | 0 | 1 | 0 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 12 | 0 |
| town::docks | 0 | 0 | 9 | 0 | 16 | 0 |
| town::dress | 0 | 0 | 0 | 0 | 6 | 0 |
| town::rail | 0 | 0 | 0 | 0 | 2 | 0 |

### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)

| struct | fields | pub fields | ambiguous names | ext. refs | ext. writes | files reading | files writing |
|---|---|---|---|---|---|---|---|
| sim::Sim | 37 | 29 | 18 | 348 | 147 | 16 | 11 |
| boxing::Fighter | 46 | 46 | 19 | 152 | 68 | 5 | 3 |
| roads::Net | 13 | 6 | 3 | 121 | 2 | 15 | 1 |
| roads::Edge | 13 | 13 | 8 | 107 | 4 | 11 | 1 |
| sim::Human | 44 | 44 | 32 | 103 | 60 | 10 | 8 |
| sim::Player | 28 | 28 | 20 | 89 | 40 | 11 | 8 |
| world::Cell | 8 | 8 | 4 | 76 | 69 | 8 | 5 |
| sim::Car | 41 | 41 | 24 | 69 | 34 | 12 | 10 |
| sim::Input | 18 | 18 | 9 | 43 | 23 | 6 | 3 |
| roads::layout::Layout | 7 | 7 | 1 | 36 | 0 | 7 | 0 |
| fight::Boxing | 35 | 20 | 7 | 31 | 15 | 8 | 6 |
| story::data::Story | 6 | 6 | 4 | 31 | 0 | 4 | 0 |
| town::far::FarCell | 6 | 6 | 1 | 31 | 23 | 3 | 2 |
| roads::Plot | 11 | 11 | 9 | 26 | 0 | 4 | 0 |
| story::data::Scene | 21 | 21 | 15 | 26 | 0 | 5 | 0 |
| meshgen::Vertex | 4 | 4 | 1 | 24 | 8 | 6 | 2 |
| sim::Ai | 17 | 17 | 5 | 24 | 8 | 6 | 2 |
| sim::Heat | 6 | 6 | 2 | 24 | 1 | 8 | 1 |
| meshgen::Geo | 4 | 4 | 3 | 23 | 23 | 6 | 6 |
| story::data::StageDef | 8 | 8 | 6 | 23 | 0 | 3 | 0 |
| story::data::Word | 8 | 8 | 3 | 22 | 0 | 3 | 0 |
| meshgen::Model | 4 | 4 | 3 | 20 | 0 | 5 | 0 |
| story::data::Line | 9 | 9 | 8 | 20 | 0 | 3 | 0 |
| world::Collider | 6 | 6 | 2 | 20 | 0 | 3 | 0 |
| gfx::Node | 13 | 10 | 7 | 19 | 0 | 3 | 0 |
| boxing::MoveSpec | 8 | 8 | 6 | 17 | 0 | 6 | 0 |
| gfx::Scene | 7 | 3 | 1 | 15 | 9 | 6 | 4 |
| sim::Cam | 8 | 8 | 5 | 14 | 6 | 4 | 3 |
| story::data::Cut | 5 | 5 | 3 | 13 | 0 | 3 | 0 |
| app::App | 21 | 16 | 7 | 12 | 6 | 3 | 2 |

Total external field refs (unique names): 1783; external writes: 578
- `sim::Sim` most-touched fields: jobs (166 refs/97 w/7 files), prej (66 refs/36 w/5 files), world (63 refs/2 w/13 files), heat (29 refs/2 w/8 files), driven (10 refs/5 w/2 files), discovered (4 refs/1 w/1 files), crowd (4 refs/2 w/1 files), crowd_t (3 refs/2 w/1 files), prompt (2 refs/0 w/1 files), skid (1 refs/0 w/1 files), jets (0 refs/0 w/0 files)
- `sim::Player` most-touched fields: moves (40 refs/13 w/5 files), cash (22 refs/12 w/5 files), board (19 refs/14 w/9 files), aim_t (4 refs/0 w/2 files), armor (2 refs/0 w/1 files), ammo (2 refs/1 w/2 files), regen_t (0 refs/0 w/0 files), fire_latch (0 refs/0 w/0 files)
- `sim::Car` most-touched fields: ai (13 refs/10 w/6 files), burn (11 refs/1 w/4 files), own (11 refs/1 w/2 files), pristine (10 refs/10 w/6 files), throttle (6 refs/5 w/5 files), officers (6 refs/3 w/2 files), odo (4 refs/0 w/1 files), wreck_t (3 refs/1 w/2 files), boost (2 refs/2 w/1 files), yaw_rate (2 refs/0 w/1 files), bolt (1 refs/1 w/1 files), stuck (0 refs/0 w/0 files), rev (0 refs/0 w/0 files), rev_steer (0 refs/0 w/0 files), fx_t (0 refs/0 w/0 files)
- `sim::Human` most-touched fields: fight (59 refs/30 w/5 files), actor (15 refs/12 w/5 files), stay (13 refs/9 w/3 files), remove (9 refs/5 w/5 files), signal (3 refs/2 w/3 files), beach (2 refs/2 w/1 files), jx (1 refs/0 w/1 files), jz (1 refs/0 w/1 files), dead_t (0 refs/0 w/0 files), stuck_t (0 refs/0 w/0 files), lx (0 refs/0 w/0 files), lz (0 refs/0 w/0 files)
- `app::App` most-touched fields: keys (5 refs/4 w/1 files), sim (4 refs/0 w/3 files), pressed (1 refs/1 w/1 files), time_scale (1 refs/0 w/1 files), gfx (1 refs/1 w/1 files), render (0 refs/0 w/0 files), fps (0 refs/0 w/0 files), fixed_step (0 refs/0 w/0 files), puppets (0 refs/0 w/0 files)
- `world::World` most-touched fields: new_geo (2 refs/1 w/1 files), fresh (1 refs/1 w/1 files)
- `story::director::Director` most-touched fields: st (6 refs/3 w/2 files), camera (3 refs/0 w/2 files), book (1 refs/1 w/1 files), autostart (1 refs/1 w/1 files), voice_level (1 refs/1 w/1 files), errors (0 refs/0 w/0 files)
- `jobs::Jobs` most-touched fields: rows (1 refs/0 w/1 files), cob_away (1 refs/1 w/1 files), owned (0 refs/0 w/0 files), upgrades (0 refs/0 w/0 files), at_board (0 refs/0 w/0 files), offers (0 refs/0 w/0 files), page (0 refs/0 w/0 files), menu_title (0 refs/0 w/0 files), menu_note (0 refs/0 w/0 files), last_pay (0 refs/0 w/0 files), banner (0 refs/0 w/0 files), banner_t (0 refs/0 w/0 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- stealth (30): SIGHT, CONE, CONE_ALERT, FRINGE, TOUCH, SUSPICIOUS, INVESTIGATE, PATROL_V, LOOK_V, CHASE_V, Aware, sight_range, sight_rate, from_name, alarming, WALL, hears, heard, next_state, ITEMS, item_spec, Guard, Dog, deep, stealth_guard ...
- story::data (23): Cast, Rules, Cue, PlaceRef, Mark, Placement, VehicleDef, PropDef, Opt, Dialogue, CutEv, tokens, parse_cast, parse_words, parse_rules, parse_music, parse_effects, parse_scene, CAST, WORDS, RULES, SCENES, parse_story
- sim::moves (21): SPRINT, BLOWN, STAMINA_S, RECOVER_S, UNBLOWN, GRAVITY, JUMP_STAND, JUMP_SPRINT, AIR_ACCEL, ROLL_V, ROLL_DODGE_T, ROLL_HIT, ROLLOUT_IMPACT, ROLLOUT_IMPACT_RUN, FALL_RAGDOLL, MANTLE, SWIM_DEPTH, FLOAT, SWIM, dodging, jump_peak
- jobs (19): CAMP_KERB, TIERS, tier_of, OWN_HATCH, OWN_VAN, OWN_JEEP, UP_SPRINGS, UP_TUNE, GRY_HOME, min_tier, Target, Rider, RiderView, JobProp, estimate, Offer, boards_in, build_job, tier
- sim (15): TRAP_WALK, TRAP_TROT, TRAP_CANTER, horse_gait, Spec, BOARD_REACH, BOARD_IN, BOARD_OUT, BOARD_CLEAR, BOARD_RUN, duration, Weapon, Cam, Rocket, Heli
- tex (12): C3, fbm, Img, TexOut, BrickPal, BRICK_RED, BRICK_SOOT, BRICK_BUFF, BRICK_LBC, F_VARDO, T_FOLIAGE, T_PIEBALD
- fight (11): Venue, BoutStage, Outcome, resolve, watchers, venue_spot, clear_ring, bout_offer, bill, start_bout, v3z
- app (10): FIXED_DT, SEED, place_at, place_stand, street_stand, sign_stand, COMMANDS, SNAPSHOT_KEYS, snapshot_json, radio_files
- story::gen (10): TAKE_EXT, take_file, spoken, voice_script, actor_scripts, manifest, default_path, scenario, outputs, status_lines
- story::director (9): HEARD, MET, KNOWN, lens_fov, scene_id, next_scene, render_hud, shot_camera, SOUNDS
- meshgen (8): Vertex, Influence, cuboid_rep, Hwm, parse_hwm, parse_hwm_file, CAR_COUNT, CarInfo
- story::check (7): known_places, network_places, place_known, Needed, errors_in, flags_set, reachable
- crowd (6): MORNING, DAY, EVENING, NIGHT, place_spots, CROWD_MAX
- docks (6): MAIN_CEIL, EDGES, YARD_EDGES, STORE_EDGE, room_local, daylight
- plan (6): BLEND, to_char, is_country, takes_block, Plan, cells_outside
- prejudice (6): BIAS, SearchStage, Search, shop_standing, shop_mode, search_begin
- world (6): MAX_I, LANE, LOAD_R, CALM, terrain, ground_normal
- boxing (5): MoveSpec, StyleSpec, SLIP, SLIP_SAFE, TIRED
- town::places (5): viaduct_deck, VIADUCT_PIERS, VIADUCT_HALF, VIADUCT_PIER, MAST_H
- gesture (4): POSES, H_POINT, H_POCKETS, Puppet
- bus (3): BUS_COLOR, Stop, BusStop
- roads (3): chaikin, ALL, bounds
- roads::ground (3): BASIN_Y, Deck, DECK_CLEAR
- roads::layout (3): min_depth, free_site, site_corners
- animals (2): Runner, HARE_STRIDE
- fx (2): WRECK_FLAMES, WRECK_SMOULDER
- ragdoll (2): H_L, H_R
- town (2): park_trees, hedge_trees
- gang (1): Turf
- gfx (1): is_live
- roads::picture (1): dashed

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 215 | 12 | 2 | 6 | 1 | 210 |  |
| App | 8 | 1 | 2 | 2 | 1 | 7 |  |
| Render | 15 | 1 | 2 | 4 | 1 | 12 |  |
| Director | 51 | 1 | 2 | 6 | 1 | 46 |  |
| Gen | 84 | 5 | 3 | 6 | 1 | 79 |  |
| World | 10 | 1 | 1 | 6 | 2 | 3 | collide_circle, collide_circle_at, collide_circle_boxes |
| Net | 33 | 2 | 2 | 6 | 3 | 24 | door, kerb, out, pave; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

sim.rs (56), fight.rs (40), jobs.rs (39), stealth.rs (21), gang.rs (19), prejudice.rs (14), driven.rs (7), sim/moves.rs (7), animals.rs (4), bus.rs (3), sim/graph.rs (3), crowd.rs (2)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| sim.rs | 77 | 2 | 1 | 1 | 99% |  |
| render.rs | 45 | 10 | 2 | 6 | 58% | blend, limb_frame, pose_face |
| jobs.rs | 78 | 16 | 2 | 12 | 74% | find_plot, find_plots, lot_name |
| story/director.rs | 68 | 6 | 1 | 5 | 93% |  |
| town/graph.rs | 48 | 20 | 5 | 14 | 23% | at, bridges, disc_paint / build_plot, build_site, guest_house / front_range, promenade, surface_y_graph |
| fight.rs | 47 | 10 | 1 | 8 | 79% |  |
| town/places.rs | 37 | 11 | 3 | 6 | 32% | bus_station, fence_run, field / fair, glass, gline |
| tex.rs | 89 | 27 | 1 | 25 | 70% |  |
| town.rs | 86 | 7 | 1 | 6 | 93% |  |
| stealth.rs | 39 | 16 | 1 | 10 | 49% |  |
| app.rs | 15 | 6 | 2 | 4 | 53% | lineup, new, radio_files |
| meshgen.rs | 56 | 24 | 5 | 19 | 23% | file, hwm_tangents, mend_normals / col, gloss, glow / car_info, json_numbers, parse_car_info |
| sim/moves.rs | 15 | 5 | 1 | 4 | 73% |  |
| story/data.rs | 38 | 26 | 2 | 19 | 16% | parse_cond, parse_effects, tail |
| gang.rs | 26 | 9 | 2 | 5 | 54% | fronts, gang_json, level |
| roads/layout.rs | 23 | 12 | 2 | 9 | 35% | parse, pt, site_half |
| fx.rs | 23 | 15 | 2 | 10 | 17% | default, new, pose_diamonds |
| world.rs | 40 | 15 | 2 | 10 | 42% | lattice, rugged_proc, ruggedness |
| story/check.rs | 16 | 6 | 1 | 4 | 62% |  |
| roads.rs | 62 | 10 | 1 | 8 | 84% |  |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| town/docks.rs | 16 | 6 | 1 | 3 | 56% |  |
| prejudice.rs | 17 | 4 | 1 | 3 | 82% |  |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15313, land, moor |
| roads/ground.rs | 17 | 4 | 1 | 3 | 82% |  |
| gfx.rs | 20 | 10 | 1 | 8 | 50% |  |
| js.rs | 32 | 32 | 0 | 32 | 3% |  |
| math.rs | 18 | 13 | 1 | 11 | 28% |  |

### Who touches `Sim`'s fields (files other than sim.rs; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| fight.rs | 13 | 380 | 166 | boxing:171, player:79, humans:70, fx:21, rng:10, world:7, cam:6, cars:4 |
| stealth.rs | 10 | 297 | 127 | stealth:158, player:60, fx:22, world:12, time:12, humans:12, boxing:10, cars:5 |
| jobs.rs | 11 | 286 | 141 | jobs:129, player:69, cars:41, fx:18, props:7, world:5, pickups:5, cam:4 |
| gang.rs | 13 | 202 | 81 | gang:106, cars:28, player:23, humans:15, world:7, fx:6, rng:4, boxing:4 |
| app.rs | 20 | 178 | 85 | player:72, cam:33, cars:24, humans:7, heat:7, heli:6, jobs:5, world:4 |
| story/director.rs | 11 | 150 | 65 | player:59, jobs:24, cars:21, humans:19, fx:8, boxing:6, cam:5, world:4 |
| prejudice.rs | 11 | 149 | 60 | prej:59, player:27, humans:19, fx:15, boxing:8, cars:7, heat:6, world:5 |
| render.rs | 15 | 55 | 1 | player:15, cam:14, cars:6, world:5, boxing:3, heat:2, fx:2, humans:1 |
| sim/moves.rs | 7 | 46 | 9 | player:21, world:6, cars:6, cam:6, fx:4, time:2, boxing:1 |
| animals.rs | 6 | 43 | 12 | horses:16, player:14, courses:7, world:3, cars:2, rng:1 |
| sim/graph.rs | 5 | 31 | 4 | rng:18, player:4, cars:4, humans:4, force_trap:1 |
| crowd.rs | 9 | 29 | 6 | rng:8, humans:4, crowd:4, world:3, time:3, crowd_t:3, player:2, cars:1 |
| driven.rs | 3 | 26 | 12 | cars:10, driven:9, player:7 |
| gesture.rs | 3 | 25 | 7 | player:12, humans:8, cam:5 |
| render/stealthgfx.rs | 2 | 10 | 0 | stealth:8, player:2 |
| bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rng:1 |
| render/fightgfx.rs | 3 | 3 | 0 | world:1, cam:1, prej:1 |
| story/data.rs | 2 | 2 | 2 | props:1, hour:1 |
| story.rs | 1 | 1 | 1 | jobs:1 |
| game/src/lib.rs | 1 | 1 | 0 | cam:1 |
| webgpu/src/lib.rs | 1 | 1 | 0 | cam:1 |

Sim fields by number of other files touching them: player:16, cars:14, world:13, cam:13, humans:11, fx:9, boxing:8, rng:7, heat:7, jobs:7, time:5, props:5, prej:5, hour:4, stealth:4, pickups:3, courses:3, gang:3, heli:2, horses:2, driven:2, rockets:1, skid:1, prompt:1, district:1, discovered:1, force_trap:1, crowd:1, crowd_t:1

Sim: 37 fields; touched from 21 other files; 1924 external refs, 782 external writes.

## Complexity (generated by complexity.py)

core non-test functions: 1304; LOC median 9, p90 54, p99 187, max 479

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 693 | 11% |
| 11-25 | 304 | 17% |
| 26-50 | 158 | 20% |
| 51-100 | 107 | 25% |
| 101-200 | 31 | 15% |
| 201-... | 11 | 12% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| render.rs | sync | 1867 | 479 | 188 | 6 | 4 | 71 |
| sim/moves.rs | foot | 292 | 410 | 129 | 5 | 5 | 68 |
| story/check.rs | check | 291 | 381 | 165 | 7 | 13 | 6 |
| roads/build.rs | planarize | 221 | 361 | 111 | 7 | 3 | 16 |
| app.rs | command | 237 | 332 | 150 | 6 | 47 | 42 |
| jobs.rs | build_job | 763 | 310 | 65 | 4 | 13 | 141 |
| stealth.rs | update_guards | 858 | 259 | 89 | 7 | 6 | 32 |
| sim.rs | car_ai | 1907 | 237 | 99 | 6 | 2 | 67 |
| story/gen.rs | scenario | 232 | 223 | 38 | 8 | 13 | 11 |
| fx.rs | update | 450 | 222 | 58 | 6 | 6 | 114 |
| town/graph.rs | edge_surface | 388 | 216 | 95 | 6 | 5 | 83 |
| app.rs | frame | 822 | 187 | 48 | 4 | 7 | 17 |
| sim.rs | step | 3168 | 187 | 54 | 5 | 0 | 18 |
| story/data.rs | parse_scene | 985 | 187 | 92 | 8 | 19 | 0 |
| story/director.rs | tick | 1178 | 184 | 69 | 7 | 13 | 11 |
| fight.rs | fighter_update | 725 | 177 | 94 | 8 | 4 | 63 |
| town/graph.rs | node_surface | 625 | 177 | 44 | 7 | 3 | 78 |
| roads/picture.rs | render | 191 | 170 | 87 | 5 | 10 | 38 |
| render.rs | pose_human | 734 | 161 | 56 | 3 | 3 | 106 |
| render.rs | new | 1235 | 161 | 8 | 2 | 0 | 85 |
| jobs.rs | job_tick | 1479 | 160 | 82 | 4 | 7 | 10 |
| story/director.rs | enter | 967 | 154 | 62 | 7 | 18 | 7 |
| crowd.rs | place_spots | 100 | 152 | 53 | 5 | 16 | 190 |
| sim.rs | update_props | 2693 | 137 | 37 | 6 | 3 | 36 |
| sim.rs | car_physics | 2158 | 135 | 52 | 4 | 0 | 54 |
| plan.rs | parse | 259 | 134 | 64 | 6 | 9 | 0 |
| webgpu/src/lib.rs | load_step | 99 | 130 | 42 | 5 | 3 | 2 |
| roads/layout.rs | plots | 693 | 128 | 43 | 5 | 3 | 17 |
| story/director.rs | start | 326 | 126 | 54 | 4 | 10 | 4 |
| boxing.rs | pose | 389 | 125 | 27 | 4 | 5 | 126 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| app.rs | command | 47 |
| tex.rs | generate | 26 |
| story/data.rs | parse_stage | 22 |
| story/data.rs | name | 20 |
| tex.rs | tile_m | 20 |
| plan.rs | from_char | 19 |
| story/data.rs | parse_effects | 19 |
| story/data.rs | parse_scene | 19 |
| plan.rs | to_char | 18 |
| stealth.rs | stealth_command | 18 |
| story/director.rs | apply | 18 |
| story/director.rs | enter | 18 |

Functions nested 7+ braces deep: 14; with > 100 decision points: 5; > 50: 25

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 11506; named `const` items: 449 (ratio 26:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| town/places.rs | 1349 | 2491 | 185 | 4 | 22 | 236 |
| tex.rs | 1506 | 1272 | 84 | 84 | 7 | 188 |
| town.rs | 1147 | 858 | 75 | 9 | 14 | 293 |
| town/graph.rs | 1614 | 761 | 47 | 12 | 16 | 218 |
| sim.rs | 3051 | 669 | 22 | 13 | 13 | 348 |
| town/docks.rs | 470 | 635 | 135 | 9 | 5 | 219 |
| render.rs | 2002 | 425 | 21 | 15 | 25 | 365 |
| fx.rs | 625 | 373 | 60 | 7 | 13 | 268 |
| crowd.rs | 442 | 269 | 61 | 7 | 3 | 184 |
| jobs.rs | 2088 | 262 | 13 | 15 | 27 | 368 |
| beasts.rs | 298 | 261 | 88 | 2 | 4 | 250 |
| fight.rs | 1531 | 246 | 16 | 2 | 20 | 530 |
| boxing.rs | 406 | 222 | 55 | 5 | 7 | 186 |
| gesture.rs | 415 | 164 | 40 | 11 | 5 | 226 |
| roads/layout.rs | 760 | 142 | 19 | 3 | 15 | 372 |
| stealth.rs | 1141 | 140 | 12 | 13 | 10 | 468 |
| models.rs | 110 | 139 | 126 | 10 | 0 | 126 |
| town/signs.rs | 284 | 139 | 49 | 0 | 1 | 209 |
| town/water.rs | 66 | 130 | 197 | 2 | 5 | 294 |
| render/moves.rs | 205 | 126 | 61 | 1 | 5 | 221 |
| gang.rs | 704 | 113 | 16 | 1 | 14 | 325 |
| sim/moves.rs | 773 | 108 | 14 | 27 | 3 | 212 |
| animals.rs | 366 | 107 | 29 | 5 | 4 | 218 |
| roads/patterns.rs | 576 | 95 | 16 | 10 | 7 | 580 |
| app.rs | 868 | 87 | 10 | 4 | 21 | 563 |

Lines over 160 characters: 417 of 36328 code lines (1.1%).
Files over 1000 code lines: 11 (sim.rs 3051, jobs.rs 2088, render.rs 2002, story/director.rs 1960, town/graph.rs 1614, fight.rs 1531, tex.rs 1506, town/places.rs 1349, town.rs 1147, stealth.rs 1141, story/data.rs 1036); they hold 51% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::command` arms: 43; hw.mjs PASS_THROUGH: 43; README command rows: 43; scenario files: 73

- in PASS_THROUGH but no `App::command` arm (silently ignored by the game: "Unknown commands are ignored"): none
- `App::command` arms not in PASS_THROUGH (only reachable as `cmd ...`): none
- arms not documented in README: none
- README rows with no arm: none
- scenario ops neither harness-native nor PASS_THROUGH (a run fails "unknown step"): none
- arms never used by any scenario: ['bolt', 'face', 'own', 'prej', 'seed']

### Snapshot fields

Keys produced by the 10 snapshot functions: 210 (+11 radio_* from main.js). Keys the scenarios assert on: 120. README-documented: 193 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): none
- produced but never asserted anywhere: 101 (air_h, alerted, armor, blown, boarding, bolting, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_down, box_foe_guard, box_foe_stamina, box_guard, box_last, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, cam_yaw, clock, detect, dodge, dog_kmh, dogs_on, g0_dist, g0_lz, g1_cause, g1_dist, g1_lx, g1_lz, g1_state, g1_sus ...)
- produced but not in README: ['g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol']
- documented in README but not produced: ['chore_core', 'jobs_overview'] (heuristic: only names that look like fields)
- produced by more than one function (later key silently wins in JSON.parse): none

### window.hw bridge (js.rs extern fns vs main.js)

Rust imports 31 functions from `window.hw`; main.js defines 31.
- imported by Rust but not defined in main.js (a wasm-bindgen import that throws at call time): none
- defined in main.js but not imported: none

### Key bits (three copies: js.rs K_*, main.js key map, main.js hwTest.bits; plus the Fyrox desktop key mapping)

- K_* constants: 19; hwTest.bits: 22
- bits in hwTest with no K_* constant (used via numeric literals or not at all): [512, 1024, 2048]
- K_* bits not drivable from a scenario: none

### HUD string

`App::hud` writes about 19 `|`-separated positional fields; main.js reads indexes [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18]. A field inserted in the middle shifts every later index on the JS side with no error.


### Registration points: shared hub files a gameplay feature has to be wired into

| feature | hub files touched (of 9) | which |
|---|---|---|
| gang | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| prejudice | 8 | sim.rs, app.rs, render.rs, js.rs, lib.rs, main.js, hw.mjs, README.md |
| boxing | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| moves | 7 | sim.rs, app.rs, render.rs, js.rs, director.rs, main.js, README.md |
| fx | 8 | sim.rs, app.rs, render.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| story | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| jobs | 9 | sim.rs, app.rs, render.rs, js.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| radio | 5 | app.rs, js.rs, main.js, hw.mjs, README.md |

Mean: 8.0 hub files per feature.

## Tests (generated by tests.py)

core #[test] functions: 144 (5 #[ignore]d: reports/pictures run by hand). 76 (53%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 68 test a module through its own API.
Modules with no tests: 26 holding 13453 of 33418 code lines (40%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| story::director | 1960 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph | 1614 | 0 | 0 | 0 | 0 | 0.0 |
| tex | 1506 | 0 | 0 | 0 | 0 | 0.0 |
| town::places | 1349 | 0 | 0 | 0 | 0 | 0.0 |
| story::data | 1036 | 0 | 0 | 0 | 0 | 0.0 |
| roads::layout | 760 | 0 | 0 | 0 | 0 | 0.0 |
| story::check | 636 | 0 | 0 | 0 | 0 | 0.0 |
| roads::patterns | 576 | 0 | 0 | 0 | 0 | 0.0 |
| roads::build | 542 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 470 | 0 | 0 | 0 | 0 | 0.0 |
| story::gen | 449 | 0 | 0 | 0 | 0 | 0.0 |
| roads::ground | 379 | 0 | 0 | 0 | 0 | 0.0 |
| roads::picture | 347 | 0 | 0 | 0 | 0 | 0.0 |
| beasts | 298 | 0 | 0 | 0 | 0 | 0.0 |
| town::signs | 284 | 0 | 0 | 0 | 0 | 0.0 |
| sim::graph | 268 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 205 | 0 | 0 | 0 | 0 | 0.0 |
| ragdoll | 174 | 0 | 0 | 0 | 0 | 0.0 |
| models | 110 | 0 | 0 | 0 | 0 | 0.0 |
| math | 96 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 93 | 0 | 0 | 0 | 0 | 0.0 |
| roads::spots | 90 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 74 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 66 | 0 | 0 | 0 | 0 | 0.0 |
| story::places | 38 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 33 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 27 | 0 | 0 | 0 | 0 | 0.0 |
| town::rail | 23 | 0 | 0 | 0 | 0 | 0.0 |
| sim | 3051 | 15 | 0 | 15 | 463 | 4.9 |
| jobs | 2088 | 19 | 1 | 13 | 459 | 9.1 |
| render | 2002 | 5 | 0 | 3 | 200 | 2.5 |
| fight | 1531 | 9 | 0 | 7 | 270 | 5.9 |
| town | 1147 | 1 | 0 | 0 | 18 | 0.9 |
| stealth | 1141 | 7 | 0 | 3 | 131 | 6.1 |
| app | 868 | 5 | 0 | 3 | 166 | 5.8 |
| meshgen | 836 | 5 | 0 | 0 | 163 | 6.0 |
| sim::moves | 773 | 9 | 1 | 9 | 282 | 11.6 |
| gang | 704 | 5 | 0 | 4 | 148 | 7.1 |
| roads | 639 | 13 | 1 | 5 | 392 | 20.3 |
| fx | 625 | 3 | 0 | 0 | 82 | 4.8 |
| world | 601 | 4 | 1 | 1 | 86 | 6.7 |
| prejudice | 462 | 4 | 0 | 3 | 108 | 8.7 |
| crowd | 442 | 4 | 0 | 3 | 130 | 9.0 |
| gesture | 415 | 2 | 0 | 0 | 24 | 4.8 |
| boxing | 406 | 3 | 0 | 0 | 80 | 7.4 |
| plan | 400 | 3 | 0 | 0 | 43 | 7.5 |
| animals | 366 | 3 | 0 | 3 | 93 | 8.2 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| face | 230 | 2 | 0 | 0 | 34 | 8.7 |
| gfx | 230 | 2 | 0 | 0 | 56 | 8.7 |
| driven | 167 | 1 | 0 | 1 | 43 | 6.0 |
| render::fightgfx | 159 | 1 | 0 | 0 | 12 | 6.3 |
| js | 150 | 1 | 0 | 0 | 41 | 6.7 |
| bus | 126 | 2 | 0 | 1 | 56 | 15.9 |
| story | 49 | 11 | 1 | 2 | 272 | 224.5 |

By component (a submodule may be covered by its parent's tests): no tests at all in tex (1506 LOC), beasts (298 LOC), ragdoll (174 LOC), models (110 LOC), math (96 LOC), (lib) (33 LOC). Test density per component: town 0.2/kLOC, story 2.6/kLOC, sim 5.9/kLOC, roads 3.9/kLOC, render 2.5/kLOC, jobs 9.1/kLOC, fight 5.9/kLOC, tex 0.0/kLOC, stealth 6.1/kLOC, app 5.8/kLOC, meshgen 6.0/kLOC, gang 7.1/kLOC, fx 4.8/kLOC, world 6.7/kLOC, prejudice 8.7/kLOC, crowd 9.0/kLOC, gesture 4.8/kLOC, boxing 7.4/kLOC, plan 7.5/kLOC, animals 8.2/kLOC, docks 16.3/kLOC

### Harness scenarios

73 scenarios; 3 assert nothing (pure screenshot/looking); 588 expect/until checks in all; 924 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 41 | border, boxing, bus, bypass-bridge, coursing, driving, dusk, enter-car, escape, faces ... |
| world/town | 19 | beck, border, boxing, bus, docks, estate, gang, job-fair, job-match, job-stall ... |
| jobs | 18 | boards, fair-fight, job-boot, job-chippy, job-fair, job-fetch, job-gry, job-hay, job-lift, job-match ... |
| animals | 17 | border, bypass-bridge, coursing, gang, headlamps, home, horses, job-fair, job-gry, joints ... |
| story | 7 | story-01-out, story-02-the-green, story-03-graft, story-04-the-old-man, story-05-crossing-over, story-06-market-day, story-06-the-horse-fair |
| fight | 4 | boxing, fair-fight, story-05-crossing-over, story-06-the-horse-fair |
| fx | 4 | fire, job-lift, trap, vehicles |
| gang | 3 | gang, stealth, story-05-crossing-over |
| bus | 1 | bus |
| sim::moves | 1 | moves |
| radio | 1 | radio |

Screenshot-only scenarios: districts, player, walkcycle

## Change history (generated by history.py)

Non-merge commits: 94 (history spans 2026-11-21 .. 2026-11-23); merges: 21.
Files per non-merge commit (code+docs, generated excluded): median 5, p75 11, p90 18, max 110.
Areas per commit (core, fyrox, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 2, p90 5.

### Of 65 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| scenarios | 26 | 40% |
| docs | 25 | 38% |
| harness-code | 18 | 28% |
| page | 14 | 22% |
| webgpu | 13 | 20% |
| tools | 12 | 18% |
| other | 11 | 17% |
| tasks | 9 | 14% |
| map-data | 8 | 12% |
| story | 7 | 11% |
| fyrox | 4 | 6% |
| executor | 3 | 5% |
| blender | 3 | 5% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/sim.rs | 21 | 4597 | 3896 | 81816 |
| core/src/render.rs | 20 | 3407 | 2642 | 52840 |
| core/src/app.rs | 31 | 1602 | 1229 | 38099 |
| core/src/jobs.rs | 9 | 3841 | 2889 | 26001 |
| core/src/town/graph.rs | 12 | 2026 | 1854 | 22248 |
| core/src/story/director.rs | 10 | 2297 | 2208 | 22080 |
| core/src/town.rs | 14 | 3397 | 1355 | 18970 |
| core/src/town/places.rs | 10 | 1756 | 1524 | 15240 |
| executor-wasm/main.js | 14 | 1234 | 1054 | 14756 |
| core/src/fight.rs | 6 | 2059 | 2039 | 12234 |
| assets/hwm.py | 6 | 2081 | 1971 | 11826 |
| assets/person_kit.py | 6 | 2102 | 1752 | 10512 |
| core/src/world.rs | 12 | 2417 | 852 | 10224 |
| core/src/tex.rs | 6 | 1718 | 1692 | 10152 |
| core/src/sim/moves.rs | 8 | 1257 | 1240 | 9920 |
| core/src/roads/layout.rs | 9 | 1055 | 875 | 7875 |
| core/src/meshgen.rs | 6 | 1289 | 1237 | 7422 |
| assets/people.py | 6 | 1053 | 991 | 5946 |
| core/src/crowd.rs | 8 | 904 | 664 | 5312 |
| core/src/gang.rs | 5 | 1005 | 989 | 4945 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/app.rs | core/src/sim.rs | 17 | 55% | 81% |
| core/src/app.rs | core/src/render.rs | 15 | 48% | 75% |
| core/src/app.rs | executor-wasm/main.js | 13 | 42% | 93% |
| core/src/app.rs | harness/hw.mjs | 12 | 39% | 75% |
| core/src/render.rs | core/src/sim.rs | 12 | 60% | 57% |
| core/src/app.rs | core/src/js.rs | 11 | 35% | 85% |
| core/src/sim.rs | executor-wasm/main.js | 9 | 43% | 64% |
| core/src/roads/layout.rs | core/src/town/graph.rs | 8 | 89% | 67% |
| core/src/lib.rs | core/src/sim.rs | 8 | 80% | 38% |
| core/src/sim.rs | core/src/world.rs | 8 | 38% | 67% |
| core/src/js.rs | executor-wasm/main.js | 8 | 62% | 57% |
| core/src/js.rs | core/src/sim.rs | 8 | 62% | 38% |
| core/src/app.rs | core/src/lib.rs | 7 | 23% | 70% |
| core/src/lib.rs | core/src/render.rs | 7 | 70% | 35% |
| core/src/app.rs | core/src/story/director.rs | 7 | 23% | 70% |
| core/src/town.rs | core/src/town/places.rs | 7 | 50% | 70% |
| core/src/app.rs | core/src/world.rs | 7 | 23% | 58% |
| core/src/town.rs | core/src/town/graph.rs | 7 | 50% | 58% |
| core/src/town.rs | core/src/world.rs | 7 | 50% | 58% |
| core/src/render.rs | core/src/town.rs | 7 | 35% | 50% |
| core/src/render.rs | executor-wasm/main.js | 7 | 35% | 50% |
| core/src/sim.rs | core/src/town.rs | 7 | 33% | 50% |
| core/src/render.rs | harness/hw.mjs | 7 | 35% | 44% |
| core/src/app.rs | core/src/sim/moves.rs | 6 | 19% | 75% |
| webgpu/src/lib.rs | webgpu/src/sky.rs | 6 | 60% | 75% |
| core/src/crowd.rs | core/src/town.rs | 6 | 75% | 43% |
| core/src/app.rs | core/src/jobs.rs | 6 | 19% | 67% |
| core/src/render.rs | webgpu/src/lib.rs | 6 | 30% | 60% |
| core/src/render.rs | core/src/story/director.rs | 6 | 30% | 60% |
| core/src/render.rs | core/src/world.rs | 6 | 30% | 50% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (13); core/src/app.rs + harness/hw.mjs (12); core/src/sim.rs + executor-wasm/main.js (9); core/src/js.rs + executor-wasm/main.js (8); core/src/render.rs + executor-wasm/main.js (7); core/src/render.rs + harness/hw.mjs (7); core/src/render.rs + webgpu/src/lib.rs (6); executor-wasm/main.js + harness/hw.mjs (6); harness/hw.mjs + webgpu/src/lib.rs (5); core/src/sim.rs + harness/hw.mjs (5); core/src/gfx.rs + webgpu/src/lib.rs (4); core/src/sim/moves.rs + executor-wasm/main.js (4); core/src/roads/layout.rs + harness/hw.mjs (4); core/src/story/director.rs + executor-wasm/main.js (4); core/src/town/graph.rs + harness/hw.mjs (4)

### Merge-conflict hotspots: files changed on both sides of a merge (21 merges)

| file | merges where both sides changed it |
|---|---|
| harness/README.md | 12 |
| core/src/app.rs | 11 |
| core/src/render.rs | 11 |
| harness/TASKS.md | 9 |
| harness/hw.mjs | 9 |
| core/src/sim.rs | 7 |
| executor-wasm/main.js | 7 |
| core/src/js.rs | 6 |
| core/src/lib.rs | 4 |
| executor-wasm/styles.css | 3 |
| executor-wasm/index.html | 3 |
| core/src/town.rs | 3 |
| webgpu/src/lib.rs | 2 |
| core/src/world.rs | 2 |
| core/src/town/places.rs | 2 |
| README.md | 2 |
| core/src/sim/moves.rs | 1 |
| core/src/crowd.rs | 1 |
| core/src/story/gen.rs | 1 |
| core/src/story/data.rs | 1 |
| core/src/story/check.rs | 1 |
| docs/STORY_PIPELINE.md | 1 |
| core/src/story/director.rs | 1 |
| story/cast.txt | 1 |
| CLAUDE.md | 1 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 1233 of 41246 lines (3.0%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 279 | 1460 | 19% |
| assets/player.py | 252 | 792 | 32% |
| assets/hwm.py | 180 | 1758 | 10% |
| assets/carkit.py | 104 | 1227 | 8% |
| core/src/story/gen.rs | 62 | 351 | 18% |
| core/src/sim.rs | 32 | 2488 | 1% |
| webgpu/src/fire.rs | 32 | 266 | 12% |
| core/src/jobs.rs | 28 | 1684 | 2% |
| core/src/world.rs | 25 | 471 | 5% |
| assets/horse.py | 23 | 158 | 15% |
| core/src/app.rs | 20 | 691 | 3% |
| core/src/gang.rs | 20 | 566 | 4% |
| core/src/stealth.rs | 20 | 914 | 2% |
| assets/props.py | 18 | 673 | 3% |
| assets/shapes.py | 15 | 27 | 56% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (140); assets/carkit.py ~ assets/hwm.py (40); assets/horse.py ~ assets/shapes.py (10); core/src/gang.rs ~ core/src/sim.rs (10); assets/cart.py ~ assets/horse.py (3); assets/cart.py ~ assets/vardo.py (3); assets/hare.py ~ assets/hound.py (3); assets/horse.py ~ assets/vardo.py (2); assets/people.py ~ assets/props.py (1); core/src/gesture.rs ~ core/src/roads/layout.rs (1); core/src/math.rs ~ webgpu/src/fire.rs (1); tools/maint/cohesion.py ~ tools/maint/surface.py (1)

### renamed: 1707 of 41246 lines (4.1%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 290 | 1460 | 20% |
| assets/player.py | 263 | 792 | 33% |
| assets/hwm.py | 151 | 1758 | 9% |
| core/src/tex.rs | 81 | 1252 | 6% |
| core/src/story/data.rs | 75 | 807 | 9% |
| assets/carkit.py | 74 | 1227 | 6% |
| core/src/story/gen.rs | 74 | 351 | 21% |
| assets/trees.py | 44 | 824 | 5% |
| core/src/world.rs | 42 | 471 | 9% |
| core/src/jobs.rs | 40 | 1684 | 2% |
| core/src/town/places.rs | 40 | 1085 | 4% |
| core/src/sim.rs | 38 | 2488 | 2% |
| core/src/town.rs | 33 | 921 | 4% |
| webgpu/src/fire.rs | 32 | 266 | 12% |
| core/src/render.rs | 27 | 1643 | 2% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (124); assets/carkit.py ~ assets/hwm.py (29); assets/horse.py ~ assets/shapes.py (13); core/src/gang.rs ~ core/src/sim.rs (7); assets/cart.py ~ assets/vardo.py (5); assets/carkit.py ~ assets/trees.py (3); assets/people.py ~ assets/player.py (3); core/src/fx.rs ~ webgpu/src/fire.rs (3); core/src/gesture.rs ~ core/src/stealth.rs (2); core/src/jobs.rs ~ core/src/stealth.rs (2); harness/hw.mjs ~ harness/story.mjs (2); tools/maint/cohesion.py ~ tools/maint/surface.py (2); assets/hwm.py ~ assets/trees.py (1); core/src/docks.rs ~ core/src/gesture.rs (1); core/src/docks.rs ~ core/src/js.rs (1)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 16 | 16 | 1 | 1 |  |
| core/MAP.md | 10 | 9 | 30 | 30 | harness/out/roads/town.png |
| harness/README.md | 73 | 69 | 36 | 36 | assets/music, assets/out/, assets/out/player_q_sheet.png, story/*.rs |
| docs/STORY_PIPELINE.md | 44 | 34 | 23 | 23 | harness/out/story/check.txt, harness/out/story/build.json, harness/out/story/status.md, story/scenes/NN-name.txt, assets/music/, story/data.rs, story/check.rs, story/gen.rs, story/places.rs, story/director.rs |
| README.md | 17 | 16 | 0 | 0 | assets/music/ |
| assets/CARS.md | 7 | 7 | 0 | 0 |  |
| assets/PEOPLE.md | 11 | 9 | 0 | 0 | assets/out/person_tex_compare.png, assets/out/ |

Overall: 160/178 path refs and 90/90 symbol refs resolve (93.3%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 102 code files (60912 lines): 0. `#[allow(dead_code|unused)]`: 0 ().
"<NAME> HOOK" comments marking where a feature is wired into shared files: 148 in 16 files (sim.rs 39, app.rs 24, render.rs 23, fight.rs 12, story/director.rs 9, js.rs 6, gang.rs 5, jobs.rs 5, prejudice.rs 5, story/data.rs 5).

### include_bytes!/include_str! (compile-time coupling to data files)

41 includes; by top directory of the target: {'harness/': 2, 'core/': 16, 'executor-wasm/': 1, 'game/': 11, 'story/': 11}. Files including: {'core/src/app.rs': 3, 'core/src/js.rs': 2, 'core/src/meshgen.rs': 11, 'core/src/plan.rs': 10, 'core/src/prejudice.rs': 1, 'core/src/roads.rs': 1, 'core/src/roads/tests.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 11}

### cfg switches

test: 32, feature="embed-models": 6, target_arch="wasm32": 4, feature="embed-textures": 2, feature="dylib": 2
