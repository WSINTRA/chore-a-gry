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

**Overall (weighted): 6.8 / 10**

| dimension | weight % | score | inputs -> sub-scores |
|---|---|---|---|
| 1 Module dependency structure | 15 | 4.8 | largest component cycle 28/56 -> 6.2; mutual component pairs 42 -> 0.0; component graph density 0.12 -> 8.3; core modules used per client [9] -> 5.5 |
| 2 Cohesion | 12 | 4.7 | code in files >1000 lines 22% -> 7.9; Sim methods 365 in 29 files -> 0.0; largest file 2004 code lines -> 6.2 |
| 3 API surface and encapsulation | 15 | 7.0 | pub share of all struct fields 14% -> 10.0; external writes to Sim fields 905 from 70 files -> 0.0; top-level items pub 32% -> 10.0; string contracts: 0 mismatches, schema-checked: yes -> 10.0 |
| 4 Change coupling (history) | 15 | 8.2 | hub files per merge 2.5/9 (the last 30 merges) -> 9.2; core commits also touching harness code / page 20% -> 6.7; busiest file in 15% of commits -> 7.7; top code merge hotspot in 20% of merges -> 8.5; median files per commit 4 -> 8.9 |
| 5 Client contract | 10 | 9.1 | core commits touching WebGPU client 9% -> 8.9; core items imported by the client and tools 41 -> 8.4; contract tests (gfx, app::tests::mirror) 7 -> 10.0 |
| 6 Complexity | 8 | 5.1 | p90 function length 47 -> 7.6; core functions >100 lines 60 -> 0.0; core functions >50 decision points 21 -> 6.2; literals per named const 17:1 -> 6.6 |
| 7 Tests as a safety net | 12 | 7.8 | code in modules without tests 16% -> 8.9; end-to-end share of unit tests 48% -> 7.0; tests per kLOC 7.9 -> 5.3; harness checks 1913, deterministic stepping: yes -> 10.0 |
| 8 Duplication | 5 | 8.9 | exact clone lines 2.0% -> 9.1; renamed clone lines 3.7% -> 8.7 |
| 9 Docs and hygiene | 5 | 9.0 | doc code refs resolving 97.5% -> 8.7; TODO/FIXME 0 -> 10.0; dead-code allows 2 -> 9.3; harness/README.md changed on both sides of 24% of merges -> 8.0 |
| 10 Build/asset/parallel-work factors | 3 | 3.5 | largest core crate (chore_core; chore_core 38877, chore_map 31153) 38877 code lines in one compilation unit -> 2.8; core include_bytes! into game/assets 17 -> 4.3 |

Beyond the floor (sub-scores at 0, which the overall score no longer follows): mutual component pairs 42 (0 from 25); Sim methods 365 in 29 files (0 from 250); external writes to Sim fields 905 from 70 files (0 from 800); core functions >100 lines 60 (0 from 60)

## Module graph (generated by modgraph.py)

Components (top-level modules): 57; component edges: 363; density 0.11
File modules: 222; file edges: 1150

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| math | 204 | 35 | 0 | 0.0 | 16 |  |
| roads | 7708 | 26 | 5 | 0.16 | 77 | math, tex, plan, grid, terrain |
| sim | 11566 | 26 | 30 | 0.54 | 58 | prejudice, ragdoll, animals, gang, world, docks, garden, dev, coats, look, scramblers, signals, feature, grid, fight, bus, jobs, strays, crowd, meshgen, footing, record, stealth, math, town, roads, fx, gesture, ride, driven |
| feature | 214 | 19 | 24 | 0.56 | 8 | prejudice, farmyard, animals, gang, js, garden, dev, story, scramblers, signals, radio, eggs, fight, jobs, strays, clocks, json, record, busker, stealth, sim, ride, driven, render |
| grid | 25 | 19 | 0 | 0.0 | 5 |  |
| world | 1046 | 19 | 7 | 0.27 | 18 | math, plan, meshgen, roads, grid, coats, terrain |
| footing | 473 | 18 | 3 | 0.14 | 8 | world, roads, town |
| js | 376 | 12 | 0 | 0.0 | 57 |  |
| look | 425 | 10 | 1 | 0.09 | 9 | tex |
| meshgen | 1730 | 10 | 5 | 0.33 | 28 | math, tex, gfx, look, models |
| town | 20885 | 10 | 11 | 0.52 | 50 | tex, math, signfont, world, roads, plan, meshgen, docks, grid, coats, gfx |
| gfx | 615 | 9 | 3 | 0.25 | 13 | math, meshgen, tex |
| coats | 236 | 8 | 0 | 0.0 | 10 |  |
| gesture | 1457 | 8 | 8 | 0.5 | 43 | math, varder, meshgen, sim, footing, gfx, face, models |
| tex | 7160 | 7 | 3 | 0.3 | 38 | meshgen, coats, math |
| boxing | 1221 | 6 | 3 | 0.33 | 10 | look, math, ragdoll |
| crowd | 1036 | 6 | 13 | 0.68 | 7 | math, town, plan, roads, world, garden, gesture, grid, sim, bus, footing, look, sun |
| sun | 31 | 6 | 0 | 0.0 | 2 |  |
| animals | 1124 | 5 | 8 | 0.62 | 6 | math, town, world, roads, grid, sim, coats, jobs |
| jobs | 3347 | 5 | 8 | 0.62 | 13 | feature, math, world, roads, grid, sim, footing, look |
| json | 109 | 5 | 0 | 0.0 | 3 |  |
| plan | 538 | 5 | 1 | 0.17 | 10 | grid |
| ragdoll | 742 | 5 | 4 | 0.44 | 9 | world, footing, math, models |
| record | 476 | 5 | 3 | 0.38 | 5 | feature, sim, json |
| bus | 166 | 4 | 3 | 0.43 | 5 | sim, roads, grid |
| docks | 529 | 4 | 4 | 0.5 | 33 | world, roads, sun, math |
| fight | 2639 | 4 | 11 | 0.73 | 7 | feature, math, crowd, ragdoll, world, roads, grid, sim, footing, boxing, record |
| gang | 1198 | 4 | 10 | 0.71 | 7 | feature, math, crowd, world, roads, grid, sim, footing, boxing, record |
| garden | 414 | 4 | 9 | 0.69 | 14 | feature, math, crowd, town, roads, js, gesture, sim, footing |
| models | 376 | 4 | 2 | 0.33 | 26 | meshgen, math |
| render | 9804 | 4 | 36 | 0.9 | 10 | prejudice, ragdoll, act, animals, world, docks, daytime, gang, garden, coats, beasts, look, models, signals, varder, eggs, grid, fight, jobs, sun, strays, clocks, signfont, crowd, meshgen, footing, boxing, math, tex, town, roads, fx, gesture, sim, gfx, face |
| story | 10986 | 4 | 17 | 0.81 | 6 | feature, math, act, json, world, js, varder, roads, gesture, bus, sim, footing, boxing, jobs, record, face, look |
| face | 687 | 3 | 3 | 0.5 | 11 | meshgen, gfx, math |
| fx | 822 | 3 | 5 | 0.62 | 5 | math, world, sim, footing, gfx |
| prejudice | 719 | 3 | 7 | 0.7 | 6 | feature, math, roads, grid, sim, footing, story |
| scramblers | 861 | 3 | 10 | 0.77 | 4 | feature, math, world, roads, js, grid, sim, footing, boxing, look |
| signals | 58 | 3 | 4 | 0.57 | 11 | feature, roads, sim, js |
| strays | 1496 | 3 | 8 | 0.73 | 5 | feature, math, animals, world, roads, grid, sim, sun |
| varder | 139 | 3 | 3 | 0.5 | 25 | world, roads, math |
| act | 80 | 2 | 1 | 0.33 | 5 | math |
| busker | 133 | 2 | 7 | 0.78 | 2 | feature, crowd, roads, js, gesture, grid, sim |
| clocks | 252 | 2 | 7 | 0.78 | 5 | feature, math, town, world, js, sim, busker |
| daytime | 135 | 2 | 1 | 0.33 | 4 | sun |
| dev | 84 | 2 | 3 | 0.6 | 2 | feature, js, sim |
| driven | 300 | 2 | 4 | 0.67 | 2 | sim, roads, footing, gesture |
| eggs | 685 | 2 | 9 | 0.82 | 4 | feature, math, town, js, roads, grid, sim, look, render |
| ride | 514 | 2 | 4 | 0.67 | 2 | sim, footing, math, ragdoll |
| signfont | 366 | 2 | 0 | 0.0 | 5 |  |
| stealth | 1640 | 2 | 10 | 0.83 | 6 | feature, math, animals, gang, world, docks, roads, sim, footing, boxing |
| terrain | 126 | 2 | 3 | 0.6 | 4 | plan, math, grid |
| beasts | 1038 | 1 | 7 | 0.88 | 26 | tex, math, meshgen, coats, footing, gfx, render |
| farmyard | 445 | 1 | 7 | 0.88 | 1 | feature, math, town, roads, js, grid, sim |
| radio | 53 | 1 | 5 | 0.83 | 1 | feature, json, roads, js, story |
| weather | 110 | 1 | 2 | 0.67 | 1 | gfx, math |
| (map) | 26 | 0 | 0 | 0.0 | 0 |  |
| (root) | 58 | 0 | 0 | 0.0 | 0 |  |
| app | 1469 | 0 | 21 | 1.0 | 0 | daytime, world, js, coats, story, look, weather, scramblers, feature, fight, bus, sun, json, footing, town, roads, fx, gesture, sim, gfx, render |

### Cycles

Component-level strongly connected components (size>1): 2
- size 5: gfx, look, meshgen, models, tex
- size 28: animals, beasts, bus, busker, clocks, crowd, dev, driven, eggs, farmyard, feature, fight, fx, gang, garden, gesture, jobs, prejudice, radio, record, render, ride, scramblers, signals, sim, stealth, story, strays

Mutual (two-way) component pairs: 42 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| animals | sim | 5 | Driver, Phase, Sim, Step, horse_stride | 3 | Course, Horse, Sheep |
| beasts | render | 6 | H, Surfs, mesh_node, parts_surfaces, pivot, set | 26 | DogMood, DogWhole, HorseAnim, HorseGfx, HorsePoints, Rig, RigSurf, SheepAnim |
| bus | sim | 6 | Ai, Car, CarKind, Driver, Sim, leave | 4 | BUS_WAIT, bus_next, bus_stop_at, stops |
| busker | feature | 3 | Cx, Feature, StoryView | 1 | Busker |
| clocks | feature | 3 | Cx, Feature, StoryView | 1 | Clocks |
| crowd | garden | 9 | BENCH_OFF, RANGE, SCREEN, TABLES, drinker_look, gesture_for, has_screen, on | 1 | Act |
| crowd | sim | 7 | FolkId, HKind, Human, Look, Sim, folk_look, gear_at | 4 | Act, Crowd, Spot, busk_case |
| dev | feature | 3 | Cx, Feature, StoryView | 1 | Dev |
| dev | sim | 1 | Sim | 1 | DevHold |
| driven | sim | 6 | Ai, Driver, Look, Phase, Sim, Step | 1 | Driven |
| eggs | feature | 3 | Cx, Feature, StoryView | 1 | Eggs |
| eggs | render | 1 | Render | 3 | Drawn, Show, key |
| farmyard | feature | 3 | Cx, Feature, StoryView | 1 | Farmyard |
| feature | fight | 3 | Fists, PROMPTS, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | gang | 2 | Mallone, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | garden | 1 | Garden | 3 | Cx, Feature, StoryView |
| feature | jobs | 2 | STEPS, Work | 4 | Cx, Feature, Page, StoryView |
| feature | prejudice | 3 | PROMPTS, Prej, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | radio | 1 | Radio | 2 | Cx, Feature |
| feature | record | 1 | Record | 3 | Cx, Feature, StoryView |
| feature | scramblers | 2 | STEPS, Scramblers | 3 | Cx, Feature, StoryView |
| feature | signals | 1 | Lights | 3 | Cx, Feature, StoryView |
| feature | sim | 8 | Carrying, Input, Moveset, Phase, Prompt, STEPS, Sim, Step | 5 | Cx, Feature, PROMPTS, STEPS, StoryView |
| feature | stealth | 3 | PROMPTS, STEPS, Warehouse | 4 | Cx, Feature, Page, StoryView |
| feature | story | 2 | Director, Scenes | 3 | Cx, Feature, StoryView |
| feature | strays | 1 | StrayDogs | 3 | Cx, Feature, StoryView |
| fight | sim | 11 | Driver, Fx, HKind, Human, Input, Look, Phase, Prompt | 1 | Boxing |
| fx | sim | 3 | Car, CarKind, Fx | 3 | FUSE, WRECK_GONE, WRECK_SMOULDER |
| gang | sim | 11 | Ai, CAR_COLORS, CarKind, Driver, Fx, HKind, Look, Phase | 1 | Gang |
| garden | sim | 3 | Human, Look, Sim | 1 | State |
| gesture | sim | 1 | Sim | 2 | Acting, Perform |
| gfx | meshgen | 1 | MeshData | 3 | Light, Mesh, WaterKind |
| jobs | sim | 16 | CAR_COLORS, Car, CarKind, Driver, Fx, HKind, Input, Phase | 4 | Jobs, KIT_FEED, KIT_HARNESS, KIT_WHEEL |
| meshgen | models | 1 | rest_joints | 3 | Geo, Parts, pal_uv |
| meshgen | tex | 11 | S, Src, T_BUS, T_MOTO, T_PICKUP, T_QUAD, T_TRACTOR, T_TRAILER | 1 | MODEL_TEX |
| prejudice | sim | 10 | Ai, CarKind, Driver, Fx, HKind, Look, Phase, Prompt | 1 | Prejudice |
| record | sim | 1 | Sim | 2 | Harm, RunRecord |
| ride | sim | 11 | Board, CarKind, Driver, Fx, Phase, Sim, Step, TRAP_TROT | 1 | Rides |
| scramblers | sim | 8 | CarKind, Driver, Fx, HKind, Phase, Sim, Step, THROW | 1 | Scram |
| signals | sim | 2 | Driver, Sim | 2 | Aspect, arm_aspect |
| sim | stealth | 3 | CROUCH_V, NoiseKind, Stealth | 11 | CarKind, Driver, Fx, HKind, Input, Move, Phase, Prompt |
| sim | strays | 2 | Strays, on_carriageway | 6 | Ai, CAR_COLORS, CarKind, Driver, Fx, Sim |

File-level SCCs (size>1): 5
- size 15: gfx, look, meshgen, models, tex, tex::allot, tex::decals, tex::dial, tex::fronts, tex::garage, tex::hedge, tex::limestone, tex::softtrees, tex::superstore, tex::works
- size 6: roads, roads::build, roads::hill, roads::layout, roads::patterns, roads::sites
- size 62: town, town::camp, town::clocks, town::dress, town::drystone, town::far, town::farm, town::furniture, town::gatehouse, town::graph, town::graph::lxing, town::hedge, town::layers, town::places, town::places::allot, town::places::busstation, town::places::camp, town::places::cemetery, town::places::chippy, town::places::church, town::places::clocks, town::places::coursing, town::places::enginehouse, town::places::fair, town::places::farm, town::places::field, town::places::folly, town::places::football, town::places::gasworks, town::places::gate, town::places::green, town::places::harbour, town::places::hide, town::places::horses, town::places::kind, town::places::market, town::places::mast, town::places::newbuild, town::places::phonebox, town::places::pier, town::places::postoffice, town::places::power, town::places::prison, town::places::school, town::places::scrapyard, town::places::shops, town::places::spire, town::places::station, town::places::supermarket, town::places::trig, town::places::viaduct, town::places::warehouse, town::quarry, town::rock, town::shopfronts, town::signs, town::sitepave, town::stadium, town::station, town::superstore, town::water, town::works
- size 63: animals, beasts, bus, busker, clocks, crowd, dev, driven, eggs, eggs::genie, eggs::mushroom, eggs::yardman, farmyard, feature, fight, fx, gang, garden, gesture, gesture::varder, jobs, prejudice, radio, record, render, render::clocks, render::doors, render::eggs, render::far, render::fightgfx, render::folk, render::motos, render::moves, render::people, render::signals, render::stealthgfx, render::strays, render::telly, render::vardergfx, ride, scramblers, signals, sim, sim::carry, sim::graph, sim::moto, sim::moves, sim::parking, sim::people, sim::pickup, sim::pops, sim::quad, sim::rescue, sim::rngs, sim::tractor, sim::trailer, stealth, story, story::data, story::director, story::director::bed, story::director::days, strays
- size 3: app, app::perf, app::photo

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| roads | 1029 | 100 | 2 | 0.02 |
| town | 1936 | 82 | 20 | 0.2 |
| math | 204 | 76 | 0 | 0.0 |
| sim | 1751 | 61 | 30 | 0.33 |
| town::places | 334 | 45 | 41 | 0.48 |
| roads::layout | 1144 | 44 | 7 | 0.14 |
| footing | 473 | 41 | 5 | 0.11 |
| meshgen | 1730 | 40 | 5 | 0.11 |
| world | 1046 | 34 | 10 | 0.23 |
| grid | 25 | 31 | 0 | 0.0 |
| tex | 2608 | 28 | 12 | 0.3 |
| gfx | 525 | 27 | 3 | 0.1 |
| render | 1701 | 23 | 38 | 0.62 |
| feature | 214 | 22 | 26 | 0.54 |
| gesture | 1152 | 20 | 8 | 0.29 |
| town::graph | 477 | 20 | 15 | 0.43 |
| look | 425 | 17 | 1 | 0.06 |
| roads::ground | 2019 | 16 | 4 | 0.2 |
| town::far | 397 | 14 | 12 | 0.46 |
| js | 376 | 13 | 0 | 0.0 |
| jobs | 1615 | 12 | 10 | 0.45 |
| story::director | 1481 | 12 | 13 | 0.52 |
| coats | 236 | 11 | 0 | 0.0 |
| docks | 529 | 10 | 4 | 0.29 |
| face | 687 | 10 | 3 | 0.23 |
| record | 476 | 9 | 3 | 0.25 |
| roads::signals | 441 | 8 | 2 | 0.2 |
| roads::sites | 155 | 8 | 1 | 0.11 |
| boxing | 1221 | 7 | 3 | 0.3 |
| crowd | 1036 | 7 | 15 | 0.68 |
| bus | 166 | 6 | 5 | 0.45 |
| models | 376 | 6 | 2 | 0.25 |
| roads::spots | 196 | 6 | 2 | 0.25 |
| sun | 31 | 6 | 0 | 0.0 |
| town::softclocks | 317 | 6 | 3 | 0.33 |
| animals | 1124 | 5 | 8 | 0.62 |
| fight | 2639 | 5 | 11 | 0.69 |
| json | 109 | 5 | 0 | 0.0 |
| plan | 538 | 5 | 1 | 0.17 |
| roads::hill | 370 | 5 | 3 | 0.38 |
| sim::moves | 1489 | 5 | 7 | 0.58 |
| story::data | 1772 | 5 | 3 | 0.38 |
| strays | 1496 | 5 | 9 | 0.64 |
| terrain | 126 | 5 | 3 | 0.38 |
| varder | 139 | 5 | 3 | 0.38 |
| fx | 822 | 4 | 5 | 0.56 |
| gang | 1198 | 4 | 12 | 0.75 |
| garden | 414 | 4 | 10 | 0.71 |
| ragdoll::fall | 486 | 4 | 2 | 0.33 |
| sim::tractor | 116 | 4 | 1 | 0.2 |
| stealth | 1640 | 4 | 11 | 0.73 |
| story | 539 | 4 | 6 | 0.6 |
| town::farm | 1679 | 4 | 6 | 0.6 |
| app | 635 | 3 | 21 | 0.88 |
| eggs | 168 | 3 | 7 | 0.7 |
| prejudice | 719 | 3 | 7 | 0.7 |
| ragdoll | 256 | 3 | 4 | 0.57 |
| scramblers | 861 | 3 | 11 | 0.79 |
| signals | 58 | 3 | 5 | 0.62 |
| sim::moto | 384 | 3 | 5 | 0.62 |
| sim::quad | 126 | 3 | 1 | 0.25 |
| sim::trailer | 111 | 3 | 2 | 0.4 |
| tex::hedge | 564 | 3 | 1 | 0.25 |
| town::furniture | 542 | 3 | 4 | 0.57 |
| town::hedge | 856 | 3 | 6 | 0.67 |
| town::shopfronts | 211 | 3 | 4 | 0.57 |
| town::signs | 399 | 3 | 9 | 0.75 |
| act | 80 | 2 | 1 | 0.33 |
| beasts | 1038 | 2 | 7 | 0.78 |
| busker | 133 | 2 | 7 | 0.78 |
| clocks | 252 | 2 | 7 | 0.78 |
| daytime | 135 | 2 | 1 | 0.33 |
| dev | 84 | 2 | 3 | 0.6 |
| driven | 300 | 2 | 4 | 0.67 |
| eggs::mushroom | 137 | 2 | 4 | 0.67 |
| render::animq | 215 | 2 | 2 | 0.5 |
| render::eggs | 406 | 2 | 10 | 0.83 |
| render::folk | 311 | 2 | 7 | 0.78 |
| render::motos | 543 | 2 | 6 | 0.75 |
| ride | 514 | 2 | 4 | 0.67 |
| roads::build | 770 | 2 | 1 | 0.33 |
| roads::bus | 136 | 2 | 2 | 0.5 |
| roads::named | 111 | 2 | 1 | 0.33 |
| signfont | 366 | 2 | 0 | 0.0 |
| sim::graph | 645 | 2 | 8 | 0.8 |
| sim::parking | 625 | 2 | 10 | 0.83 |
| sim::pickup | 39 | 2 | 1 | 0.33 |
| tex::allot | 551 | 2 | 1 | 0.33 |
| tex::fronts | 1100 | 2 | 2 | 0.5 |
| tex::garage | 482 | 2 | 2 | 0.5 |
| town::dress | 141 | 2 | 7 | 0.78 |
| town::mushrooms | 67 | 2 | 8 | 0.8 |
| town::quarry | 451 | 2 | 7 | 0.78 |
| town::sitepave | 341 | 2 | 4 | 0.67 |
| town::station | 438 | 2 | 6 | 0.75 |
| town::water | 93 | 2 | 2 | 0.5 |
| town::works | 572 | 2 | 3 | 0.6 |
| app::perf | 43 | 1 | 1 | 0.5 |
| app::photo | 127 | 1 | 2 | 0.67 |
| eggs::genie | 218 | 1 | 5 | 0.83 |
| eggs::yardman | 162 | 1 | 6 | 0.86 |
| farmyard | 445 | 1 | 10 | 0.91 |
| gesture::varder | 305 | 1 | 2 | 0.67 |
| radio | 53 | 1 | 5 | 0.83 |
| render::blend | 1137 | 1 | 2 | 0.67 |
| render::cars | 769 | 1 | 7 | 0.88 |
| render::clocks | 158 | 1 | 5 | 0.83 |
| render::doors | 76 | 1 | 3 | 0.75 |
| render::far | 592 | 1 | 4 | 0.8 |
| render::fightgfx | 201 | 1 | 7 | 0.88 |
| render::moves | 259 | 1 | 6 | 0.86 |
| render::people | 1990 | 1 | 15 | 0.94 |
| render::signals | 160 | 1 | 4 | 0.8 |
| render::stealthgfx | 96 | 1 | 3 | 0.75 |
| render::strays | 89 | 1 | 5 | 0.83 |
| render::telly | 212 | 1 | 5 | 0.83 |
| render::vardergfx | 321 | 1 | 3 | 0.75 |
| roads::patterns | 859 | 1 | 5 | 0.83 |
| sim::carry | 1031 | 1 | 5 | 0.83 |
| sim::people | 1257 | 1 | 7 | 0.88 |
| sim::pops | 365 | 1 | 2 | 0.67 |
| sim::rescue | 68 | 1 | 2 | 0.67 |
| sim::rngs | 85 | 1 | 2 | 0.67 |
| story::check | 1117 | 1 | 5 | 0.83 |
| story::director::act | 571 | 1 | 8 | 0.89 |
| story::director::bed | 487 | 1 | 6 | 0.86 |
| story::director::cut | 628 | 1 | 7 | 0.88 |
| story::director::days | 649 | 1 | 2 | 0.67 |
| story::gen | 688 | 1 | 3 | 0.75 |
| story::mouth | 290 | 1 | 1 | 0.5 |
| tex::decals | 505 | 1 | 2 | 0.67 |
| tex::dial | 194 | 1 | 2 | 0.67 |
| tex::limestone | 239 | 1 | 2 | 0.67 |
| tex::softtrees | 167 | 1 | 2 | 0.67 |
| tex::superstore | 529 | 1 | 2 | 0.67 |
| tex::works | 221 | 1 | 1 | 0.5 |
| town::camp | 405 | 1 | 5 | 0.83 |
| town::clocks | 330 | 1 | 5 | 0.83 |
| town::drystone | 186 | 1 | 2 | 0.67 |
| town::gatehouse | 384 | 1 | 3 | 0.75 |
| town::graph::lxing | 295 | 1 | 3 | 0.75 |
| town::layers | 212 | 1 | 3 | 0.75 |
| town::places::allot | 899 | 1 | 7 | 0.88 |
| town::places::busstation | 106 | 1 | 5 | 0.83 |
| town::places::camp | 13 | 1 | 4 | 0.8 |
| town::places::cemetery | 59 | 1 | 3 | 0.75 |
| town::places::chippy | 12 | 1 | 3 | 0.75 |
| town::places::church | 97 | 1 | 4 | 0.8 |
| town::places::clocks | 16 | 1 | 5 | 0.83 |
| town::places::coursing | 23 | 1 | 6 | 0.86 |
| town::places::enginehouse | 71 | 1 | 3 | 0.75 |
| town::places::fair | 89 | 1 | 6 | 0.86 |
| town::places::farm | 27 | 1 | 5 | 0.83 |
| town::places::field | 65 | 1 | 3 | 0.75 |
| town::places::folly | 103 | 1 | 5 | 0.83 |
| town::places::football | 18 | 1 | 4 | 0.8 |
| town::places::gasworks | 19 | 1 | 6 | 0.86 |
| town::places::gate | 47 | 1 | 5 | 0.83 |
| town::places::green | 12 | 1 | 3 | 0.75 |
| town::places::harbour | 18 | 1 | 4 | 0.8 |
| town::places::hide | 29 | 1 | 6 | 0.86 |
| town::places::horses | 14 | 1 | 3 | 0.75 |
| town::places::kind | 117 | 1 | 5 | 0.83 |
| town::places::market | 103 | 1 | 5 | 0.83 |
| town::places::mast | 59 | 1 | 3 | 0.75 |
| town::places::newbuild | 35 | 1 | 5 | 0.83 |
| town::places::phonebox | 33 | 1 | 6 | 0.86 |
| town::places::pier | 581 | 1 | 7 | 0.88 |
| town::places::postoffice | 20 | 1 | 3 | 0.75 |
| town::places::power | 30 | 1 | 6 | 0.86 |
| town::places::prison | 20 | 1 | 5 | 0.83 |
| town::places::school | 102 | 1 | 4 | 0.8 |
| town::places::scrapyard | 253 | 1 | 5 | 0.83 |
| town::places::shops | 46 | 1 | 5 | 0.83 |
| town::places::spire | 405 | 1 | 9 | 0.9 |
| town::places::station | 33 | 1 | 5 | 0.83 |
| town::places::supermarket | 11 | 1 | 4 | 0.8 |
| town::places::trig | 66 | 1 | 4 | 0.8 |
| town::places::viaduct | 39 | 1 | 7 | 0.88 |
| town::places::warehouse | 16 | 1 | 3 | 0.75 |
| town::pubs | 404 | 1 | 5 | 0.83 |
| town::rock | 612 | 1 | 7 | 0.88 |
| town::stadium | 773 | 1 | 7 | 0.88 |
| town::superstore | 351 | 1 | 3 | 0.75 |
| weather | 110 | 1 | 2 | 0.67 |
| (lib) | 58 | 0 | 0 | 0.0 |
| (map) | 26 | 0 | 0 | 0.0 |
| app::commands | 664 | 0 | 12 | 1.0 |
| gfx::mirror | 90 | 0 | 2 | 1.0 |
| jobs::catalog | 1032 | 0 | 3 | 1.0 |
| jobs::run | 700 | 0 | 3 | 1.0 |
| render::farmgfx | 157 | 0 | 5 | 1.0 |
| render::lights | 43 | 0 | 1 | 1.0 |
| render::traps | 368 | 0 | 6 | 1.0 |
| roads::picture | 478 | 0 | 6 | 1.0 |
| sim::camera | 177 | 0 | 3 | 1.0 |
| sim::cars | 1284 | 0 | 13 | 1.0 |
| sim::hazards | 726 | 0 | 5 | 1.0 |
| sim::moto::mount | 434 | 0 | 1 | 1.0 |
| sim::police | 329 | 0 | 2 | 1.0 |
| sim::traffic_tests | 324 | 0 | 4 | 1.0 |
| sim::way | 200 | 0 | 2 | 1.0 |
| story::director::camera | 515 | 0 | 5 | 1.0 |
| story::director::dip | 195 | 0 | 1 | 1.0 |
| story::director::jump | 542 | 0 | 6 | 1.0 |
| story::director::sight | 615 | 0 | 7 | 1.0 |
| story::director::stage | 897 | 0 | 8 | 1.0 |
| town::docks | 585 | 0 | 4 | 1.0 |
| town::graph::areas | 105 | 0 | 3 | 1.0 |
| town::graph::bridges | 167 | 0 | 1 | 1.0 |
| town::graph::edges | 741 | 0 | 3 | 1.0 |
| town::graph::fields | 494 | 0 | 3 | 1.0 |
| town::graph::nodes | 352 | 0 | 1 | 1.0 |
| town::graph::paths | 140 | 0 | 1 | 1.0 |
| town::graph::plots | 229 | 0 | 2 | 1.0 |
| town::graph::rails | 112 | 0 | 2 | 1.0 |
| town::graph::shore | 185 | 0 | 4 | 1.0 |
| town::graph::sites | 74 | 0 | 1 | 1.0 |
| town::graph::terrain | 514 | 0 | 4 | 1.0 |
| town::graph::viaducts | 142 | 0 | 2 | 1.0 |
| town::places::kit | 118 | 0 | 6 | 1.0 |
| town::places::pub | 18 | 0 | 5 | 1.0 |

### Clients -> chore_core

- **webgpu**: `(root)` (1: nalgebra); `app` (1: App); `fx` (1: WIND_DIR); `gfx` (10: Changes, Light, LightKind, Mat, Node, Scene, Skin, Sprite, SpriteKind, WaterKind); `js` (2: loading, ready); `math` (1: V3); `meshgen` (6: MODEL_FILES, MeshData, car_json_files, palette_rgba, provide_car_json, provide_model); `sun` (2: DEFAULT_HOUR, sun_at); `tex` (17: T_BURNT, T_COUNT, T_HEDGEROW, T_PLAYER, T_TREES, T_WATER, cuts, find, generate, generated_rough, is_car, mean_colour...)

### Client files -> core modules

- webgpu/src/character.rs: tex(1)
- webgpu/src/fire.rs: fx(1), gfx(2)
- webgpu/src/grass.rs: gfx(1), meshgen(1), tex(1)
- webgpu/src/lib.rs: app(1), gfx(2), js(2), meshgen(4), tex(3)
- webgpu/src/lights.rs: gfx(2)
- webgpu/src/mats.rs: gfx(2), meshgen(1), tex(13)
- webgpu/src/mirror.rs: (root)(1), gfx(5), math(1), meshgen(1), tex(1)
- webgpu/src/sky.rs: sun(2), tex(2)
- webgpu/src/surfaces.rs: gfx(1), tex(4)
- webgpu/src/water.rs: gfx(1)

## API surface (generated by surface.py)

Top-level items: 366 pub, 781 private/pub(crate) (32% pub). Methods/assoc: 1040 pub, 3262 private (24% pub).
pub items (incl. methods) never named in any other file: 130.
Struct fields in core: 2995; pub: 418 in 86 structs with pub fields (14%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| js | 19 | 0 | 1 | 78 | 4 | 0 |
| roads | 18 | 2 | 1 | 63 | 10 | 3 |
| meshgen | 16 | 3 | 27 | 53 | 23 | 8 |
| tex | 19 | 50 | 8 | 35 | 121 | 7 |
| roads::ground | 8 | 1 | 14 | 39 | 52 | 4 |
| gesture | 8 | 9 | 7 | 37 | 23 | 2 |
| story::data | 24 | 9 | 3 | 20 | 33 | 2 |
| world | 15 | 1 | 1 | 29 | 20 | 6 |
| docks | 9 | 9 | 1 | 33 | 8 | 0 |
| gfx | 14 | 0 | 0 | 22 | 3 | 2 |
| look | 7 | 0 | 1 | 28 | 8 | 5 |
| coats | 14 | 0 | 0 | 17 | 5 | 12 |
| varder | 13 | 0 | 2 | 17 | 1 | 0 |
| plan | 8 | 0 | 1 | 19 | 10 | 3 |
| models | 6 | 0 | 2 | 20 | 2 | 0 |
| roads::signals | 8 | 3 | 6 | 18 | 18 | 0 |
| face | 4 | 0 | 14 | 20 | 10 | 1 |
| sim::cars | 4 | 1 | 4 | 20 | 23 | 0 |
| story::director | 3 | 2 | 6 | 20 | 34 | 0 |
| math | 3 | 0 | 0 | 20 | 0 | 0 |
| boxing | 5 | 3 | 2 | 17 | 17 | 1 |
| roads::layout | 10 | 1 | 1 | 10 | 27 | 0 |
| fight | 3 | 3 | 2 | 16 | 70 | 6 |
| ragdoll::fall | 3 | 0 | 1 | 15 | 12 | 1 |
| jobs | 4 | 8 | 2 | 12 | 51 | 5 |
| sim::moves | 2 | 12 | 3 | 14 | 36 | 1 |
| gang | 2 | 2 | 3 | 13 | 41 | 3 |
| stealth | 5 | 8 | 0 | 10 | 61 | 4 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| jobs::catalog | 6 | 3 | 1 | 8 | 44 | 0 |
| sim::people | 6 | 1 | 0 | 8 | 28 | 0 |
| roads::build | 2 | 0 | 3 | 12 | 13 | 0 |
| record | 4 | 1 | 0 | 9 | 17 | 4 |
| scramblers | 6 | 3 | 3 | 7 | 26 | 7 |
| footing | 6 | 0 | 9 | 7 | 21 | 0 |
| roads::hill | 3 | 0 | 0 | 10 | 7 | 1 |
| animals | 4 | 2 | 3 | 8 | 23 | 0 |
| fx | 2 | 0 | 5 | 10 | 26 | 0 |
| strays | 7 | 1 | 7 | 5 | 60 | 5 |
| prejudice | 3 | 2 | 2 | 7 | 22 | 4 |
| sim::trailer | 2 | 0 | 1 | 8 | 2 | 0 |
| story::gen | 0 | 0 | 0 | 10 | 9 | 8 |
| crowd | 5 | 3 | 2 | 4 | 17 | 1 |
| daytime | 1 | 0 | 0 | 8 | 1 | 3 |
| ragdoll | 2 | 7 | 2 | 7 | 3 | 0 |
| sim::moto | 0 | 1 | 6 | 9 | 6 | 5 |
| story::mouth | 0 | 0 | 2 | 9 | 10 | 0 |
| town::pubs | 3 | 0 | 0 | 6 | 13 | 0 |
| sim | 3 | 1 | 0 | 5 | 19 | 0 |
| sim::carry | 2 | 2 | 1 | 6 | 42 | 2 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| town::softclocks | 3 | 1 | 1 | 5 | 13 | 0 |
| act | 0 | 0 | 0 | 7 | 0 | 2 |
| app | 1 | 0 | 0 | 6 | 13 | 1 |
| story::check | 2 | 0 | 1 | 5 | 33 | 4 |
| roads::picture | 1 | 0 | 1 | 6 | 7 | 0 |
| signfont | 1 | 0 | 6 | 6 | 13 | 0 |
| town::far | 2 | 0 | 1 | 5 | 8 | 0 |
| sim::tractor | 1 | 0 | 1 | 5 | 5 | 0 |
| town | 2 | 1 | 5 | 4 | 121 | 2 |
| driven | 1 | 0 | 0 | 4 | 5 | 0 |
| jobs::run | 0 | 1 | 0 | 5 | 15 | 0 |
| sim::hazards | 3 | 3 | 1 | 2 | 14 | 0 |
| sim::quad | 1 | 0 | 2 | 4 | 4 | 0 |
| weather | 1 | 0 | 2 | 4 | 1 | 0 |
| grid | 0 | 0 | 0 | 5 | 0 | 0 |
| roads::bus | 2 | 0 | 2 | 3 | 3 | 2 |
| town::graph::fields | 1 | 1 | 0 | 4 | 19 | 0 |
| town::signs | 0 | 0 | 4 | 5 | 10 | 0 |
| bus | 0 | 0 | 0 | 4 | 3 | 0 |
| ride | 2 | 0 | 0 | 2 | 17 | 0 |
| sim::pickup | 2 | 0 | 0 | 2 | 1 | 0 |
| gfx::mirror | 2 | 0 | 0 | 2 | 0 | 1 |
| roads::named | 1 | 0 | 0 | 3 | 1 | 0 |
| town::places::pier | 0 | 1 | 3 | 4 | 26 | 0 |
| render | 1 | 2 | 1 | 2 | 34 | 0 |
| sim::moto::mount | 1 | 0 | 0 | 2 | 16 | 0 |
| sim::police | 2 | 1 | 0 | 1 | 6 | 0 |
| story::director::cut | 0 | 2 | 0 | 3 | 15 | 0 |
| story::director::jump | 0 | 1 | 0 | 3 | 11 | 0 |
| terrain | 0 | 0 | 0 | 3 | 6 | 0 |
| town::farm | 2 | 2 | 10 | 1 | 59 | 0 |
| town::graph::edges | 0 | 1 | 0 | 3 | 34 | 1 |
| eggs | 2 | 1 | 0 | 0 | 10 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 8 | 0 |
| render::stealthgfx | 0 | 1 | 0 | 2 | 2 | 0 |
| sun | 0 | 0 | 0 | 2 | 2 | 0 |
| town::furniture | 1 | 0 | 5 | 1 | 21 | 0 |
| town::graph | 0 | 2 | 4 | 2 | 15 | 0 |
| app::commands | 0 | 0 | 0 | 1 | 18 | 0 |
| beasts | 0 | 12 | 13 | 1 | 30 | 0 |
| sim::camera | 1 | 0 | 1 | 0 | 4 | 0 |
| sim::parking | 0 | 4 | 2 | 1 | 33 | 1 |
| sim::rescue | 1 | 0 | 0 | 0 | 2 | 0 |
| sim::way | 0 | 0 | 0 | 1 | 3 | 0 |
| story | 0 | 1 | 0 | 1 | 14 | 0 |
| story::director::camera | 0 | 1 | 0 | 1 | 22 | 0 |
| story::director::stage | 0 | 2 | 0 | 1 | 23 | 0 |
| roads::sites | 0 | 3 | 1 | 1 | 7 | 0 |
| tex::dial | 0 | 0 | 3 | 1 | 7 | 0 |
| town::graph::sites | 0 | 0 | 1 | 1 | 5 | 0 |
| town::graph::terrain | 0 | 1 | 1 | 1 | 16 | 0 |
| town::mushrooms | 0 | 0 | 0 | 1 | 2 | 0 |
| town::places::market | 0 | 0 | 0 | 1 | 5 | 0 |
| town::station | 0 | 0 | 2 | 1 | 13 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| app::perf | 0 | 1 | 1 | 0 | 4 | 0 |
| app::photo | 0 | 1 | 1 | 0 | 1 | 0 |
| busker | 0 | 1 | 0 | 0 | 11 | 0 |
| clocks | 0 | 1 | 0 | 0 | 16 | 0 |
| dev | 0 | 2 | 0 | 0 | 6 | 0 |
| eggs::genie | 0 | 2 | 0 | 0 | 14 | 0 |
| eggs::mushroom | 0 | 2 | 0 | 0 | 12 | 0 |
| eggs::yardman | 0 | 2 | 2 | 0 | 6 | 0 |
| farmyard | 0 | 1 | 4 | 0 | 29 | 0 |
| feature | 0 | 4 | 0 | 0 | 27 | 0 |
| garden | 0 | 4 | 1 | 0 | 23 | 0 |
| gesture::varder | 0 | 1 | 7 | 0 | 12 | 0 |
| json | 0 | 1 | 0 | 0 | 8 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| radio | 0 | 1 | 0 | 0 | 4 | 0 |
| render::animq | 0 | 0 | 2 | 0 | 8 | 0 |
| render::blend | 0 | 12 | 4 | 0 | 55 | 0 |
| render::cars | 0 | 5 | 1 | 0 | 17 | 0 |
| render::clocks | 0 | 1 | 1 | 0 | 11 | 0 |
| render::doors | 0 | 1 | 1 | 0 | 6 | 0 |
| render::eggs | 0 | 1 | 5 | 0 | 19 | 0 |
| render::far | 0 | 3 | 0 | 0 | 33 | 0 |
| render::farmgfx | 0 | 0 | 1 | 0 | 9 | 0 |
| render::folk | 0 | 3 | 5 | 0 | 15 | 0 |
| render::lights | 0 | 0 | 0 | 0 | 4 | 0 |
| render::motos | 0 | 4 | 3 | 0 | 18 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| render::people | 0 | 10 | 7 | 0 | 69 | 0 |
| render::signals | 0 | 1 | 1 | 0 | 6 | 0 |
| render::strays | 0 | 1 | 1 | 0 | 5 | 0 |
| render::telly | 0 | 1 | 2 | 0 | 9 | 0 |
| render::traps | 0 | 3 | 2 | 0 | 10 | 0 |
| render::vardergfx | 0 | 1 | 6 | 0 | 8 | 0 |
| signals | 0 | 1 | 0 | 0 | 6 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 21 | 0 |
| sim::pops | 0 | 1 | 1 | 0 | 7 | 0 |
| sim::rngs | 0 | 1 | 0 | 0 | 3 | 0 |
| sim::traffic_tests | 0 | 3 | 2 | 0 | 6 | 0 |
| story::director::act | 0 | 1 | 0 | 0 | 14 | 0 |
| story::director::bed | 0 | 2 | 5 | 0 | 20 | 0 |
| story::director::days | 0 | 4 | 3 | 0 | 31 | 0 |
| story::director::dip | 0 | 1 | 2 | 0 | 11 | 0 |
| story::director::sight | 0 | 2 | 0 | 0 | 27 | 0 |
| (map) | 0 | 0 | 0 | 0 | 0 | 0 |
| tex::allot | 0 | 21 | 3 | 0 | 27 | 0 |
| tex::decals | 0 | 3 | 6 | 0 | 20 | 0 |
| tex::fronts | 0 | 0 | 1 | 0 | 41 | 0 |
| tex::garage | 0 | 2 | 3 | 0 | 23 | 0 |
| tex::hedge | 0 | 18 | 5 | 0 | 24 | 0 |
| tex::limestone | 0 | 0 | 0 | 0 | 6 | 0 |
| tex::softtrees | 0 | 0 | 4 | 0 | 6 | 0 |
| tex::superstore | 0 | 6 | 2 | 0 | 14 | 0 |
| tex::works | 0 | 0 | 0 | 0 | 5 | 0 |
| town::camp | 0 | 0 | 0 | 0 | 17 | 0 |
| town::clocks | 0 | 0 | 1 | 0 | 18 | 0 |
| town::docks | 0 | 0 | 10 | 0 | 18 | 0 |
| town::dress | 0 | 0 | 0 | 0 | 5 | 0 |
| town::drystone | 0 | 0 | 4 | 0 | 5 | 0 |
| town::gatehouse | 0 | 0 | 12 | 0 | 18 | 0 |
| town::graph::areas | 0 | 0 | 0 | 0 | 1 | 0 |
| town::graph::bridges | 0 | 0 | 0 | 0 | 2 | 0 |
| town::graph::lxing | 0 | 0 | 7 | 0 | 9 | 0 |
| town::graph::nodes | 0 | 0 | 0 | 0 | 4 | 0 |
| town::graph::paths | 0 | 0 | 0 | 0 | 9 | 0 |
| town::graph::plots | 0 | 2 | 0 | 0 | 10 | 0 |
| town::graph::rails | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::shore | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::viaducts | 0 | 1 | 0 | 0 | 3 | 0 |
| town::hedge | 0 | 2 | 3 | 0 | 29 | 0 |
| town::layers | 0 | 7 | 1 | 0 | 10 | 0 |
| town::places | 0 | 0 | 0 | 0 | 19 | 0 |
| town::places::allot | 0 | 5 | 2 | 0 | 46 | 0 |
| town::places::busstation | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::camp | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::cemetery | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::chippy | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::church | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::clocks | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::coursing | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::enginehouse | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::fair | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::farm | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::field | 0 | 0 | 0 | 0 | 5 | 0 |
| town::places::folly | 0 | 0 | 0 | 0 | 10 | 0 |
| town::places::football | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::gasworks | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::gate | 0 | 0 | 0 | 0 | 5 | 0 |
| town::places::green | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::harbour | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::hide | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::horses | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::kind | 0 | 2 | 1 | 0 | 4 | 0 |
| town::places::kit | 0 | 4 | 0 | 0 | 9 | 0 |
| town::places::mast | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::newbuild | 0 | 0 | 0 | 0 | 6 | 0 |
| town::places::phonebox | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::postoffice | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::power | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::prison | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::pub | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::school | 0 | 0 | 0 | 0 | 3 | 0 |
| town::places::scrapyard | 0 | 2 | 1 | 0 | 9 | 0 |
| town::places::shops | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::spire | 0 | 0 | 10 | 0 | 24 | 0 |
| town::places::station | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::supermarket | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::trig | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::viaduct | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::warehouse | 0 | 0 | 0 | 0 | 2 | 0 |
| town::quarry | 0 | 0 | 0 | 0 | 19 | 0 |
| town::rock | 0 | 3 | 0 | 0 | 26 | 0 |
| town::shopfronts | 0 | 0 | 0 | 0 | 11 | 0 |
| town::sitepave | 0 | 1 | 0 | 0 | 19 | 0 |
| town::stadium | 0 | 0 | 8 | 0 | 31 | 0 |
| town::superstore | 0 | 0 | 11 | 0 | 15 | 0 |
| town::works | 0 | 0 | 5 | 0 | 22 | 0 |

### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)

| struct | fields | pub fields | ambiguous names | ext. refs | ext. writes | files reading | files writing |
|---|---|---|---|---|---|---|---|
| roads::Net | 13 | 5 | 3 | 239 | 1 | 38 | 1 |
| roads::Edge | 14 | 12 | 10 | 132 | 1 | 22 | 1 |
| world::Cell | 12 | 12 | 7 | 118 | 105 | 43 | 39 |
| meshgen::Geo | 4 | 4 | 3 | 76 | 67 | 17 | 17 |
| roads::layout::Layout | 10 | 4 | 1 | 60 | 0 | 25 | 0 |
| meshgen::Vertex | 4 | 4 | 1 | 42 | 20 | 11 | 7 |
| meshgen::Model | 4 | 3 | 2 | 33 | 0 | 13 | 0 |
| world::Collider | 6 | 6 | 2 | 28 | 0 | 4 | 0 |
| roads::Plot | 11 | 9 | 8 | 26 | 0 | 9 | 0 |
| town::far::FarCell | 6 | 6 | 2 | 22 | 18 | 11 | 10 |
| roads::signals::Approach | 8 | 7 | 2 | 16 | 0 | 3 | 0 |
| meshgen::CarInfo | 14 | 14 | 7 | 15 | 0 | 4 | 0 |
| tex::TexOut | 8 | 8 | 4 | 14 | 4 | 6 | 4 |
| gfx::Scene | 7 | 3 | 1 | 13 | 9 | 7 | 5 |
| world::HorseSpot | 9 | 9 | 7 | 13 | 0 | 3 | 0 |
| roads::hill::Crag | 8 | 8 | 0 | 12 | 0 | 2 | 0 |
| roads::layout::District | 6 | 3 | 2 | 12 | 0 | 11 | 0 |
| world::Obb | 8 | 8 | 4 | 10 | 0 | 1 | 0 |
| tex::SurfaceTraits | 7 | 7 | 4 | 9 | 1 | 3 | 1 |
| meshgen::Parts | 12 | 12 | 10 | 8 | 4 | 4 | 3 |
| town::softclocks::Layout | 7 | 6 | 3 | 8 | 0 | 3 | 0 |
| gfx::Changes | 4 | 4 | 1 | 6 | 0 | 1 | 0 |
| roads::hill::Hill | 12 | 7 | 4 | 6 | 0 | 2 | 0 |
| world::SheepSpot | 7 | 7 | 5 | 6 | 0 | 1 | 0 |
| app::App | 25 | 9 | 5 | 4 | 3 | 2 | 2 |
| varder::Show | 4 | 4 | 3 | 4 | 0 | 2 | 0 |
| meshgen::Influence | 2 | 2 | 0 | 4 | 0 | 2 | 0 |
| world::World | 5 | 4 | 2 | 4 | 2 | 3 | 2 |
| record::Page | 4 | 4 | 1 | 3 | 0 | 1 | 0 |
| record::RunRecord | 18 | 16 | 9 | 3 | 3 | 2 | 2 |

Total external field refs (unique names): 962; external writes: 240
- `app::App` most-touched fields: time_scale (2 refs/1 w/2 files), gfx (2 refs/2 w/2 files), keys (0 refs/0 w/0 files), pressed (0 refs/0 w/0 files)
- `world::World` most-touched fields: new_geo (3 refs/1 w/2 files), fresh (1 refs/1 w/1 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- coats (12): CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, coloured, FACE, LEG, describe
- story::gen (8): TAKE_EXT, take_file, voice_script, actor_scripts, manifest, scenario, outputs, status_lines
- meshgen (8): Influence, cuboid_rep, Hwm, parse_hwm, parse_hwm_file, CarInfo, synthetic_hwm3, shipped_skinned
- scramblers (7): RECS, Dump, DUMPS, Lad, LADS, Rec, recs
- tex (7): SurfaceTraits, T_HORSE, T_SHEEP, TEXTURES, photo_png, sun_dir, fingerprint
- fight (6): Venue, watchers, fight_json, boxing_snapshot, box_command, v3z
- world (6): MAX_I, LANE, TileSource, solids_at, solids_near, solid_at
- jobs (5): reset_progress, job_approach, grant, jobs_json, jobs_snapshot
- sim::moto (5): LEAN_MAX, WHEELIE_MAX, STAND_LEAN, LOCK_MAX, SOFT_MOTO
- strays (5): COAT_BRINDLE, COAT_GREY, Haunt, haunts, Pack
- look (5): FOLK_BIT, Person, TOWN, BOBBIES, ARMED
- prejudice (4): Search, prej_json, prej_snapshot, prej_command
- record (4): MIN_PAGES, hurt_total, killed_total, demo
- stealth (4): Aware, stealth_json, stealth_snapshot, stealth_command
- story::check (4): Needed, errors_in, take_timing, take_lengths
- roads::ground (4): BeckSpan, beck_span_half, beck_depth, FAR_SQUARE
- daytime (3): MINUTES_PER_HOUR, SPEEDS, hours_per_sec
- gang (3): gang_json, gang_snapshot, gang_command
- plan (3): takes_block, Landmark, cells_outside
- roads (3): chaikin, junction_rim_where, FAR_ROAD
- act (2): KNOT_Y, REST_END
- gesture (2): STRUM_BPM, TAB_LEN
- sim::carry (2): gear_overlap, gear_gap
- story::data (2): Cue, PropDef
- gfx (2): is_live, live_nodes
- roads::bus (2): STOPS, Stop
- town (2): park_trees, hedge_trees
- app (1): MPH
- boxing (1): REACT
- crowd (1): busking
- face (1): TALK_JAW
- ragdoll::fall (1): kneel
- sim::moves (1): moves_snapshot
- sim::parking (1): TIRED_COLORS
- gfx::mirror (1): Mirrored
- roads::hill (1): smax
- town::graph::edges (1): lamp_columns

## Public surface check (generated by pubcheck.py)

Top-level items `pub`: 366 of 1147 (32%; target 55%). `pub` items named nowhere outside their file: 130 (target 40). A target is missed.

`pub` top-level items no client names (324): they are `pub` only for other core modules, or as the type of a `pub` field or result a client reaches.

- core/src/story/data.rs (22): Issue, Look, Word, Cue, Frame, Pose, PropDef, Cond, Effect, Verb, StageDef, Line, Opt, DItem, CamMove, Shot, Ev, Cut, Need, Start, Story, Seg
- core/src/js.rs (19): AXIS_STRAFE, K_S, K_A, K_D, K_SHIFT, K_SPACE, K_FIRE, K_USE, K_1, K_2, K_3, K_4, K_CANCEL, K_ROLL_R, K_ROLL_F, K_LOCK, K_SLIP, K_SHOVE, K_HOLSTER
- map/src/tex.rs (16): SurfaceTraits, Src, TexDef, T_CART, T_FOLK_PROP, T_HARE, T_HORSE, T_HOUND, T_MOTO, T_PICKUP, T_QUAD, T_SHEEP, T_TRACTOR, T_TRAILER, T_VARDO, TEXTURES
- map/src/meshgen.rs (15): Vertex, TriangleDefinition, Influence, Geo, Model, Bone, Hwm, PropModel, person_tex, prop_tex, CarInfo, Parts, Slider, synthetic_hwm3, shipped_skinned
- map/src/world.rs (15): BEACH0, MAX_X, LANE, nearest_node, CellKind, Collider, Obb, PropKind, PropSpawn, HorseSpot, SheepSpot, CourseSpot, Keep, Cell, World
- core/src/varder.rs (13): BACK, FOOT_DOWN, HINGE_Y, LEAF_W, LEAF_T, LEAF_BOTTOM, LEAF_TOP, KNOB_Z, PANE_W, PANE_Z, WINDOW_SIZE, Show, Home
- map/src/coats.rs (13): BAY, SKEWBALD, GREY, CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, COATS, Marks
- map/src/roads.rs (12): mul, dist, unit, bbox, Class, NodeKind, Edge, Hit, Surface, Plot, Net, FAR_ROAD
- map/src/docks.rs (9): HALF_Z, STORE_DOOR, Spot, SPOT_REACH, DOG_YARD, ESCAPE_ROAD, Room, world, Lighting
- map/src/roads/layout.rs (9): Pattern, District, Area, Rise, Place, Rail, Layout, Land, PlotKind
- core/src/gesture.rs (8): SETDOWN_LET, BALE_BELOW, Perform, Body, Tab, HandRig, pose_hand, Puppets
- core/src/strays.rs (7): COAT_TERRIER, COAT_GREY, Haunt, Act, Stray, Pack, Strays
- map/src/look.rs (7): Look, CastId, FolkId, Person, CLUB_SHIRT, AWAY_SHIRT, ARMED
- map/src/plan.rs (7): District, J0, W, H, Use, Landmark, Plan
- map/src/roads/ground.rs (7): Deck, BECK_PARAPET, BECK_PARAPET_H, BeckSpan, PARAPET_H, Flow, Body
- map/src/roads/signals.rs (7): Aspect, LX_RED_X, LX_AMBER_Y, Crossing, Approach, Phase, Closings
- core/src/jobs/catalog.rs (6): JobKind, Mode, Act, Stage, Job, Board
- core/src/scramblers.rs (6): Dump, Lad, Say, Rec, Mode, Scram
- core/src/sim/people.rs (6): BoardStage, Board, BoardView, HKind, Human, Player
- map/src/models.rs (6): KNEE, SHOULDER_Y, SHOULDER_X, ELBOW, tab_geo, lighter_geo
- core/src/boxing.rs (5): Move, Hit, Style, Fighter, BoxPose
- core/src/crowd.rs (5): Act, Kit, Spot, Crowd, Stay
- core/src/animals.rs (4): Horse, Sheep, CoursePhase, Course
- core/src/face.rs (4): Shape, Viseme, Rig, Want
- core/src/jobs.rs (4): RiderState, LoadView, Row, Jobs
- core/src/record.rs (4): Harm, MIN_PAGES, Page, RunRecord
- core/src/sim/cars.rs (4): CarKind, Driver, Ai, Car
- core/src/fight.rs (3): Venue, Bout, Boxing
- core/src/prejudice.rs (3): Search, Shop, Prejudice
- core/src/ragdoll/fall.rs (3): FallKind, Body, Fall
- core/src/sim.rs (3): Input, Fx, Sim
- core/src/sim/hazards.rs (3): PickKind, Pickup, Prop
- core/src/stealth.rs (3): Aware, NoiseKind, Stealth
- core/src/story/director.rs (3): State, Out, Director
- map/src/footing.rs (3): Asker, Hint, Footing
- map/src/gfx.rs (3): Surfs, H, Camera
- map/src/roads/hill.rs (3): Crag, Cover, Hill
- map/src/roads/patterns.rs (3): Theme, GridOpt, RingOpt
- map/src/town/pubs.rs (3): BENCH_OFF, SCREEN_W, SCREEN_H
- map/src/town/softclocks.rs (3): Support, Dial, Layout
- core/src/eggs.rs (2): Show, Drawn
- core/src/gang.rs (2): Front, Gang
- core/src/ragdoll.rs (2): CarSnap, Ragdoll
- core/src/ride.rs (2): Ride, Rides
- core/src/sim/carry.rs (2): Capsule, Give
- core/src/sim/moves.rs (2): Move, Moves
- core/src/sim/pickup.rs (2): ACC, SOFT_DRAG
- core/src/sim/trailer.rs (2): STOCK, HITCHED
- core/src/story/check.rs (2): Needed, Report
- map/src/math.rs (2): rot_x, rot_z
- map/src/roads/bus.rs (2): Stop, BusStop
- map/src/town.rs (2): Land, Pasture
- map/src/town/far.rs (2): FarCell, BLOB_LEAF
- map/src/town/farm.rs (2): Kit, KitSpot
- core/src/daytime.rs (1): DayClock
- core/src/driven.rs (1): Driven
- core/src/fx.rs (1): Effects
- core/src/render/fightgfx.rs (1): Extra
- core/src/sim/camera.rs (1): Cam
- core/src/sim/moto/mount.rs (1): Mount
- core/src/sim/police.rs (1): StoryHold
- core/src/sim/quad.rs (1): ACC
- core/src/sim/rescue.rs (1): Rescues
- core/src/sim/tractor.rs (1): ACC
- core/src/weather.rs (1): Cap
- map/src/gfx/mirror.rs (1): Mirrored
- map/src/roads/build.rs (1): Ctx
- map/src/roads/named.rs (1): Spot
- map/src/roads/spots.rs (1): Spot
- map/src/town/furniture.rs (1): SIGNAL_LENS_OUT
- map/src/town/graph/fields.rs (1): GRAZE_HARD

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 365 | 29 | 3 | 8 | 1 | 358 |  |
| App | 14 | 1 | 2 | 5 | 1 | 10 |  |
| Render | 17 | 1 | 6 | 6 | 4 | 9 | mouths, player_blends; apply_fx, sync_effects; far_made, set_far_reach |
| Director | 34 | 1 | 5 | 13 | 1 | 22 |  |
| Gen | 91 | 4 | 2 | 6 | 2 | 85 | sign, sign_face |
| World | 20 | 1 | 2 | 8 | 2 | 12 | solids_at, solids_near |
| Net | 42 | 2 | 2 | 10 | 4 | 28 | door, kerb, out, pave; turn, turn_back; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

fight.rs (45), strays.rs (40), stealth.rs (24), jobs.rs (23), gang.rs (20), jobs/run.rs (19), sim.rs (18), sim/people.rs (18), sim/cars.rs (17), prejudice.rs (14), scramblers.rs (14), sim/moves.rs (14), ride.rs (13), sim/carry.rs (13), sim/hazards.rs (13), animals.rs (12), sim/graph.rs (10), driven.rs (7), sim/parking.rs (6), sim/police.rs (6), crowd.rs (5), bus.rs (3), sim/moto/mount.rs (3), sim/pops.rs (3), garden.rs (1), sim/camera.rs (1), sim/rescue.rs (1), sim/rngs.rs (1), sim/way.rs (1)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| fight.rs | 78 | 11 | 1 | 9 | 86% |  |
| tex.rs | 128 | 42 | 4 | 36 | 55% | baked_entry, cuts, fingerprint / before, id, same / dist, seams, seams_in |
| render/people.rs | 48 | 8 | 2 | 4 | 75% | seat_fade, seat_pose, seat_pose_w |
| roads/ground.rs | 64 | 11 | 1 | 10 | 84% |  |
| town.rs | 99 | 10 | 1 | 9 | 91% |  |
| render.rs | 27 | 9 | 2 | 4 | 52% | model_part_surfs, sync_props, sync_rope |
| sim.rs | 18 | 5 | 1 | 3 | 72% |  |
| meshgen.rs | 64 | 23 | 4 | 18 | 22% | file, hwm_tangents, mend_normals / col, glass, gloss / car_file, car_info, car_models |
| town/farm.rs | 51 | 11 | 1 | 10 | 80% |  |
| story/data.rs | 44 | 23 | 2 | 15 | 23% | name, parse_cast, parse_music |
| jobs.rs | 48 | 11 | 4 | 6 | 58% | close_board, hint_due, lost / board_put, board_spawn, default / banner, clocks, fresh_start |
| stealth.rs | 60 | 10 | 1 | 8 | 83% |  |
| story/director.rs | 51 | 15 | 1 | 14 | 73% |  |
| strays.rs | 57 | 8 | 1 | 7 | 88% |  |
| sim/moves.rs | 33 | 16 | 3 | 12 | 21% | foot_slide, foot_vertical, footing / default, foot, foot_afresh |
| gesture.rs | 30 | 24 | 1 | 21 | 17% |  |
| story/check.rs | 37 | 13 | 1 | 8 | 57% |  |
| sim/cars.rs | 36 | 11 | 2 | 8 | 64% | door_local, passenger_local, seat_local |
| animals.rs | 23 | 5 | 1 | 4 | 83% |  |
| gang.rs | 51 | 7 | 1 | 5 | 86% |  |
| tex/fronts.rs | 38 | 25 | 2 | 23 | 29% | bookies_b, bookies_c, frosted |
| sim/people.rs | 29 | 10 | 2 | 7 | 55% | clear_t, in_t, out_t |
| roads/layout.rs | 32 | 12 | 2 | 9 | 53% | parse, pt, site_half |
| boxing.rs | 25 | 6 | 1 | 4 | 76% |  |
| beasts.rs | 22 | 7 | 1 | 6 | 73% |  |
| crowd.rs | 16 | 3 | 1 | 2 | 88% |  |
| sim/carry.rs | 37 | 7 | 1 | 6 | 84% |  |
| render/blend.rs | 40 | 4 | 1 | 3 | 92% |  |
| jobs/catalog.rs | 48 | 22 | 3 | 17 | 40% | cur, estimate, margin / area_name, job_moor, moor_walk |
| world.rs | 40 | 16 | 3 | 12 | 50% | default, front_range, new / district, district_name, layout_name |
| story/director/stage.rs | 22 | 5 | 1 | 4 | 82% |  |
| town/places/allot.rs | 36 | 19 | 2 | 17 | 42% | brassicas, rhubarb, rod |
| roads.rs | 76 | 11 | 1 | 9 | 86% |  |
| town/hedge.rs | 24 | 9 | 1 | 8 | 67% |  |
| town/stadium.rs | 24 | 9 | 2 | 7 | 54% | ends, on_land, turnstile_block |
| scramblers.rs | 23 | 9 | 1 | 8 | 65% |  |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| fx.rs | 28 | 15 | 1 | 11 | 39% |  |
| town/graph/edges.rs | 34 | 16 | 2 | 13 | 38% | edge_paved, in_town, lamp_columns |
| roads/build.rs | 21 | 9 | 2 | 6 | 43% | junctions, new, seg_grid |
| story/gen.rs | 18 | 10 | 1 | 7 | 39% |  |
| app.rs | 15 | 9 | 1 | 8 | 47% |  |
| jobs/run.rs | 19 | 6 | 1 | 5 | 74% |  |
| sim/graph.rs | 21 | 3 | 1 | 2 | 90% |  |
| face.rs | 18 | 9 | 1 | 6 | 44% |  |
| sim/parking.rs | 27 | 9 | 2 | 6 | 59% | before_lens, kept_clear, seg_d |
| town/places/pier.rs | 19 | 7 | 2 | 5 | 37% | bench, bin, hut |
| prejudice.rs | 24 | 7 | 1 | 6 | 75% |  |
| app/commands.rs | 18 | 11 | 2 | 9 | 33% | goto, goto_place, sign_stand |
| story/director/days.rs | 22 | 7 | 1 | 5 | 68% |  |
| town/docks.rs | 17 | 12 | 1 | 9 | 24% |  |
| story/director/cut.rs | 16 | 5 | 1 | 3 | 69% |  |
| render/far.rs | 20 | 12 | 1 | 9 | 35% |  |
| tex/hedge.rs | 18 | 13 | 1 | 10 | 22% |  |
| story/director/sight.rs | 25 | 4 | 2 | 1 | 68% | clear, leave_behind, left_at |
| town/works.rs | 15 | 5 | 1 | 4 | 73% |  |
| render/motos.rs | 16 | 7 | 2 | 5 | 50% | build_moto, stand_at, stand_rot |
| town/rock.rs | 22 | 5 | 1 | 3 | 77% |  |
| town/furniture.rs | 18 | 5 | 1 | 3 | 72% |  |
| tex/allot.rs | 23 | 22 | 0 | 21 | 9% |  |
| ragdoll/fall.rs | 24 | 4 | 1 | 2 | 83% |  |
| town/graph/fields.rs | 18 | 8 | 1 | 6 | 56% |  |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| tex/garage.rs | 17 | 10 | 1 | 8 | 41% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15640, land, moor |
| town/quarry.rs | 17 | 5 | 1 | 4 | 76% |  |
| gfx.rs | 22 | 11 | 1 | 9 | 50% |  |
| record.rs | 21 | 10 | 1 | 8 | 52% |  |
| farmyard.rs | 23 | 8 | 1 | 6 | 65% |  |
| footing.rs | 15 | 9 | 1 | 8 | 47% |  |
| garden.rs | 17 | 8 | 2 | 5 | 41% | goals_of, telly, wander |
| models.rs | 16 | 13 | 1 | 11 | 19% |  |
| roads/signals.rs | 25 | 10 | 3 | 5 | 36% | close, open, phase#15857 / barrier_back, reach, sin |
| js.rs | 40 | 40 | 0 | 40 | 2% |  |
| look.rs | 23 | 19 | 1 | 18 | 22% |  |
| roads/hill.rs | 16 | 3 | 1 | 2 | 88% |  |
| town/sitepave.rs | 15 | 3 | 1 | 2 | 87% |  |
| town/places.rs | 16 | 9 | 2 | 6 | 31% | gbox_lines, gline, scenery |
| feature.rs | 17 | 12 | 2 | 9 | 18% | director, split, story |
| math.rs | 20 | 13 | 2 | 10 | 25% | hash, keyed, named |

### Who touches `Sim`'s fields (files other than Sim's own; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| fight.rs | 16 | 455 | 118 | boxing:206, player:94, humans:79, fx:23, world:12, rngs:10, cam:7, cars:4 |
| stealth.rs | 10 | 269 | 94 | stealth:125, player:60, fx:22, boxing:15, world:12, time:12, humans:12, cars:5 |
| gang.rs | 17 | 204 | 45 | gang:78, cars:32, player:28, boxing:16, humans:15, world:8, fx:6, rngs:4 |
| scramblers.rs | 10 | 170 | 41 | scram:62, cars:47, player:37, cam:8, world:5, humans:4, story:4, fx:1 |
| jobs.rs | 12 | 155 | 67 | jobs:91, player:29, cars:16, fx:6, cam:4, discovered:3, world:1, pickups:1 |
| prejudice.rs | 11 | 152 | 60 | prej:61, player:27, humans:19, fx:15, boxing:9, cars:7, heat:6, world:5 |
| jobs/run.rs | 12 | 133 | 51 | jobs:36, player:35, cars:30, fx:12, props:6, world:4, pickups:4, humans:2 |
| story/director/stage.rs | 13 | 119 | 42 | player:51, jobs:19, cars:14, boxing:12, humans:9, keep_clear:4, fx:3, world:2 |
| animals.rs | 16 | 112 | 28 | horses:25, player:24, sheep:19, courses:7, world:6, cars:6, cam:6, trap_max:4 |
| app/commands.rs | 9 | 101 | 48 | player:61, cars:13, cam:10, humans:9, sheep:3, courses:2, world:1, heat:1 |
| strays.rs | 13 | 92 | 11 | player:32, strays:26, world:13, cars:6, cam:6, keep_clear:2, humans:1, props:1 |
| app.rs | 23 | 86 | 15 | cam:17, player:14, cars:10, heat:7, heli:6, humans:3, jobs:3, pops:3 |
| ride.rs | 9 | 79 | 30 | player:27, cars:20, ride:20, fx:5, heat:3, world:1, rngs:1, story:1 |
| story/director.rs | 12 | 78 | 35 | player:20, cars:13, jobs:11, fx:10, humans:8, cam:5, world:3, boxing:3 |
| sim/carry.rs | 8 | 64 | 10 | humans:30, player:25, world:4, rngs:1, time:1, cars:1, props:1, crowd:1 |
| story/director/sight.rs | 10 | 61 | 19 | humans:15, player:14, cars:13, closed:4, world:3, props:3, cam:3, jobs:3 |
| sim/moves.rs | 7 | 52 | 9 | player:26, cars:7, world:6, cam:6, fx:4, time:2, boxing:1 |
| crowd.rs | 8 | 48 | 8 | crowd:20, rngs:8, humans:6, world:4, hour:4, time:3, player:2, cars:1 |
| story/director/cut.rs | 8 | 45 | 14 | player:25, humans:7, cars:4, world:3, props:2, record:2, acting:1, driven:1 |
| render/people.rs | 8 | 44 | 0 | player:18, boxing:10, cam:8, cars:4, humans:1, view:1, acting:1, gang:1 |
| sim/graph.rs | 9 | 44 | 5 | rngs:18, cars:6, humans:6, player:4, closed:4, time:3, world:1, closings:1 |
| sim/parking.rs | 5 | 40 | 9 | cars:18, parking:13, player:4, world:3, props:2 |
| farmyard.rs | 7 | 38 | 8 | cars:20, player:7, fx:5, time:2, cam:2, world:1, story:1 |
| story/director/act.rs | 5 | 38 | 15 | player:17, cam:8, fx:8, props:4, world:1 |
| sim/pops.rs | 11 | 37 | 8 | pops:15, cam:6, player:4, time:3, cars:2, view:2, humans:1, props:1 |
| app/photo.rs | 8 | 32 | 22 | cam:20, player:4, cars:2, parking:2, humans:1, sheep:1, courses:1, strays:1 |
| story/director/jump.rs | 8 | 30 | 12 | player:10, jobs:9, cars:3, humans:3, boxing:2, fx:1, gang:1, record:1 |
| gesture.rs | 4 | 27 | 7 | player:12, humans:8, cam:5, acting:2 |
| story/director/bed.rs | 3 | 27 | 7 | cam:14, player:12, prompt:1 |
| driven.rs | 3 | 26 | 12 | cars:10, driven:9, player:7 |
| eggs/genie.rs | 5 | 22 | 5 | player:14, world:3, fx:3, story:1, prompt:1 |
| sim/moto/mount.rs | 5 | 20 | 8 | cars:8, player:6, world:2, fx:2, scram:2 |
| sim/traffic_tests.rs | 4 | 20 | 0 | cars:15, time:2, humans:2, world:1 |
| render.rs | 10 | 19 | 1 | cam:6, world:4, fx:2, player:1, cars:1, rockets:1, pickups:1, props:1 |
| story/director/camera.rs | 5 | 19 | 0 | player:10, cars:4, world:3, humans:1, horses:1 |
| story/director/days.rs | 5 | 14 | 8 | jobs:7, player:2, prompt:2, bark_ask:2, heat:1 |
| garden.rs | 7 | 13 | 1 | time:2, garden:2, player:2, humans:2, cam:2, hour:2, crowd:1 |
| clocks.rs | 5 | 12 | 4 | player:4, finds:3, time:2, fx:2, jobs:1 |
| eggs/yardman.rs | 5 | 12 | 3 | player:4, humans:3, bark_ask:3, world:1, story:1 |
| signals.rs | 4 | 11 | 0 | player:4, time:3, closings:3, cars:1 |
| dev.rs | 3 | 10 | 5 | dev:5, player:4, jobs:1 |
| render/cars.rs | 5 | 10 | 0 | player:3, cars:3, heat:2, cam:1, driven:1 |
| render/stealthgfx.rs | 2 | 10 | 0 | stealth:8, player:2 |
| bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rngs:1 |
| eggs.rs | 4 | 9 | 3 | player:5, prompt:2, story:1, cam:1 |
| eggs/mushroom.rs | 4 | 9 | 4 | player:4, fx:2, finds:2, jobs:1 |
| record.rs | 4 | 7 | 1 | record:4, jobs:1, boxing:1, prej:1 |
| render/eggs.rs | 1 | 7 | 0 | player:7 |
| render/traps.rs | 5 | 7 | 0 | player:2, cam:2, horses:1, sheep:1, courses:1 |
| render/animq.rs | 4 | 6 | 0 | cars:3, player:1, humans:1, cam:1 |
| busker.rs | 3 | 5 | 0 | player:2, cam:2, crowd:1 |
| story/director/dip.rs | 3 | 5 | 1 | player:2, cars:2, jobs:1 |
| render/clocks.rs | 2 | 4 | 0 | time:3, cam:1 |
| render/motos.rs | 3 | 4 | 0 | cars:2, player:1, cam:1 |
| sim/rescue.rs | 3 | 4 | 3 | rescues:2, player:1, cars:1 |
| render/far.rs | 2 | 3 | 0 | player:2, world:1 |
| render/fightgfx.rs | 3 | 3 | 0 | world:1, cam:1, prej:1 |
| render/signals.rs | 3 | 3 | 0 | time:1, cam:1, closings:1 |
| sim/way.rs | 1 | 3 | 0 | world:3 |
| radio.rs | 2 | 2 | 0 | player:1, cars:1 |
| render/doors.rs | 2 | 2 | 0 | player:1, humans:1 |
| render/folk.rs | 2 | 2 | 0 | humans:1, crowd:1 |
| render/lights.rs | 2 | 2 | 0 | cam:1, stealth:1 |
| render/strays.rs | 2 | 2 | 0 | cam:1, strays:1 |
| render/telly.rs | 2 | 2 | 0 | cam:1, hour:1 |
| sim/rngs.rs | 2 | 2 | 2 | rngs:1, strays:1 |
| story.rs | 2 | 2 | 1 | player:1, jobs:1 |
| story/data.rs | 2 | 2 | 2 | props:1, hour:1 |
| app/perf.rs | 1 | 1 | 0 | world:1 |
| render/vardergfx.rs | 1 | 1 | 0 | cam:1 |

Sim fields by number of other files touching them: player:56, cars:39, cam:35, world:34, humans:28, fx:21, jobs:18, time:15, props:14, story:12, boxing:12, heat:11, rngs:9, hour:8, gang:8, crowd:7, record:7, strays:6, prompt:5, horses:5, sheep:5, view:5, acting:5, prej:5, pickups:4, courses:4, closed:4, driven:4, stealth:4, bark_ask:4, closings:3, keep_clear:3, finds:3, parking:3, heli:2, rescues:2, discovered:2, pops:2, scram:2, rockets:1, skid:1, dev:1, kept:1, tiles_each_step:1, district:1, force_trap:1, trap_seen:1, trap_max:1, trap_cam:1, trap_pops:1, garden:1, ride:1

Sim: 62 fields; touched from 70 other files; 3158 external refs, 905 external writes (Sim's own files: sim.rs, sim/camera.rs, sim/cars.rs, sim/hazards.rs, sim/people.rs, sim/police.rs; counting every file but sim.rs as outside: 1084).

## Complexity (generated by complexity.py)

core non-test functions: 3274; LOC median 9, p90 47, p99 128, max 289

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 1813 | 15% |
| 11-25 | 797 | 22% |
| 26-50 | 386 | 23% |
| 51-100 | 218 | 25% |
| 101-200 | 57 | 13% |
| 201-... | 3 | 1% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| town/graph/nodes.rs | node_surface | 6 | 289 | 84 | 7 | 4 | 94 |
| town/graph/edges.rs | edge_surface | 304 | 251 | 106 | 6 | 6 | 103 |
| town/station.rs | station | 141 | 233 | 26 | 4 | 0 | 342 |
| animals.rs | update_animals | 413 | 199 | 73 | 5 | 0 | 81 |
| fight.rs | fighter_update | 1040 | 185 | 102 | 8 | 4 | 64 |
| roads/picture.rs | render | 191 | 183 | 97 | 6 | 10 | 38 |
| render.rs | new | 423 | 178 | 7 | 3 | 0 | 78 |
| render/cars.rs | sync_cars | 575 | 178 | 83 | 5 | 3 | 10 |
| tex/garage.rs | paint_door | 238 | 176 | 37 | 6 | 4 | 164 |
| story/director/stage.rs | enter | 352 | 175 | 67 | 7 | 18 | 9 |
| webgpu/src/lib.rs | load_step | 185 | 167 | 52 | 6 | 4 | 2 |
| roads/ground.rs | new | 386 | 166 | 43 | 4 | 4 | 13 |
| crowd.rs | place_spots | 170 | 163 | 56 | 5 | 15 | 190 |
| jobs/run.rs | job_tick | 216 | 162 | 85 | 4 | 7 | 10 |
| story/director/cut.rs | cut_advance | 105 | 162 | 64 | 6 | 18 | 1 |
| sim/cars.rs | car_physics | 968 | 160 | 80 | 4 | 0 | 56 |
| scramblers.rs | ride_tick | 485 | 159 | 71 | 4 | 5 | 47 |
| fight.rs | box_command | 2009 | 156 | 49 | 5 | 13 | 18 |
| app.rs | frame | 443 | 155 | 44 | 3 | 9 | 5 |
| render/people.rs | sync_player | 1761 | 150 | 59 | 4 | 3 | 20 |
| crowd.rs | stay_update | 687 | 149 | 47 | 5 | 6 | 46 |
| town/hedge.rs | hedge_cards | 443 | 148 | 49 | 4 | 4 | 90 |
| render/blend.rs | settle | 447 | 145 | 37 | 4 | 2 | 8 |
| boxing.rs | pose | 603 | 142 | 26 | 3 | 3 | 137 |
| gesture.rs | body | 523 | 141 | 32 | 2 | 29 | 179 |
| stealth.rs | update_guards | 955 | 140 | 42 | 5 | 0 | 11 |
| sim/hazards.rs | update_props | 504 | 138 | 40 | 6 | 3 | 37 |
| town/farm.rs | house | 613 | 138 | 42 | 5 | 4 | 173 |
| app/commands.rs | command | 182 | 134 | 74 | 4 | 42 | 14 |
| plan.rs | parse | 272 | 134 | 64 | 6 | 9 | 0 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| signfont.rs | glyph_of | 75 |
| app/commands.rs | command | 42 |
| gesture.rs | body | 29 |
| story/data.rs | parse_scene | 25 |
| town/dress.rs | front_light | 25 |
| story/data.rs | parse_effects | 24 |
| story.rs | command | 22 |
| story/data.rs | parse_stage | 22 |
| story/data.rs | name | 20 |
| story/data.rs | parse_event | 20 |
| plan.rs | from_char | 19 |
| stealth.rs | stealth_command | 18 |

Functions nested 7+ braces deep: 11; with > 100 decision points: 2; > 50: 22

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 25958; named `const` items: 1531 (ratio 17:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| tex/fronts.rs | 920 | 1509 | 164 | 3 | 3 | 186 |
| tex.rs | 2004 | 1396 | 70 | 95 | 11 | 188 |
| town/farm.rs | 1271 | 1088 | 86 | 14 | 11 | 243 |
| town.rs | 1549 | 904 | 58 | 29 | 17 | 296 |
| gesture.rs | 782 | 798 | 102 | 43 | 25 | 389 |
| town/stadium.rs | 608 | 662 | 109 | 14 | 10 | 262 |
| town/docks.rs | 486 | 648 | 133 | 11 | 5 | 219 |
| town/places/allot.rs | 749 | 618 | 83 | 13 | 9 | 245 |
| tex/superstore.rs | 408 | 601 | 147 | 13 | 4 | 182 |
| town/works.rs | 464 | 592 | 128 | 12 | 1 | 176 |
| town/camp.rs | 328 | 503 | 153 | 3 | 6 | 224 |
| signfont.rs | 271 | 454 | 168 | 9 | 2 | 166 |
| town/places/pier.rs | 380 | 429 | 113 | 13 | 7 | 262 |
| beasts.rs | 657 | 407 | 62 | 19 | 5 | 250 |
| boxing.rs | 727 | 399 | 55 | 9 | 11 | 230 |
| town/pubs.rs | 306 | 393 | 128 | 8 | 1 | 168 |
| fx.rs | 604 | 391 | 65 | 8 | 13 | 274 |
| town/station.rs | 358 | 385 | 108 | 6 | 4 | 208 |
| tex/allot.rs | 418 | 355 | 85 | 27 | 1 | 180 |
| tex/hedge.rs | 435 | 352 | 81 | 27 | 6 | 176 |
| ragdoll/fall.rs | 291 | 351 | 121 | 2 | 19 | 212 |
| crowd.rs | 675 | 332 | 49 | 10 | 13 | 220 |
| models.rs | 224 | 324 | 145 | 13 | 2 | 180 |
| fight.rs | 1902 | 307 | 16 | 8 | 27 | 530 |
| town/hedge.rs | 674 | 297 | 44 | 3 | 5 | 186 |

Lines over 160 characters: 901 of 74381 code lines (1.2%).
Files over 1000 code lines: 12 (tex.rs 2004, fight.rs 1902, town.rs 1549, render/people.rs 1517, roads/ground.rs 1410, town/farm.rs 1271, strays.rs 1260, stealth.rs 1239, story/director.rs 1212, story/data.rs 1139, meshgen.rs 1081, sim/cars.rs 1044); they hold 22% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::commands`: 64; README command rows: 64; scenario files: 184

- commands not documented in README: none
- README rows that are no command: none
- runner steps that hide a command (it never reaches the game): none
- scenario ops neither harness-native nor a command (a run fails "unknown step"): ['click', 'fire', 'hold', 'key', 'mouse', 'pad', 'release', 'tap', 'wait']
- arms never used by any scenario: ['animq', 'bolt', 'perf', 'prej', 'way']

### Snapshot fields

Keys produced by the 29 snapshot functions: 393 (+79 from the page, main.js). Keys the scenarios assert on: 300. README-documented: 436 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): none
- produced but never asserted anywhere: 172 (air_h, alerted, aq, armor, blend_cause, blend_held, blend_on, blends, blown, boarding, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_guard, box_foe_stamina, box_guard, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, canvas_h, canvas_w, car_mph, clock, clock_min, clocks_d, clocks_gain, clocks_tick, crossing_boom, crossing_dist, crossings_closed_cars, css_h ...)
- produced but not in README: ['g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'hud_overlap', 'opacityProperty', 'radio_caption', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_quiet', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol', 'score_cue', 'score_on', 'score_playing', 'visibilityProperty']
- documented in README but not produced: ['car_ai', 'chore_core', 'fore_l', 'graze_ok', 'jobs_overview', 'nothing_pops_in_near_the_camera_across_the_tiles', 'red_amber', 'root_at', 'shin_l', 'thigh_l', 'upper_l'] (heuristic: only names that look like fields)
- produced by more than one function (later key silently wins in JSON.parse): none

### window.hw bridge (js.rs extern fns vs main.js)

Rust imports 34 functions from `window.hw`; main.js defines 34.
- imported by Rust but not defined in main.js (a wasm-bindgen import that throws at call time): none
- defined in main.js but not imported: none

### Key bits (js.rs K_* and the table js::KEYS, which main.js builds its key map and hwTest.bits from)

- K_* constants: 22; hwTest.bits: 22
- bits in hwTest with no K_* constant (used via numeric literals or not at all): []
- K_* bits not drivable from a scenario: none

### HUD string

`App::hud` writes a JSON object with 21 named fields; main.js reads positional `f[N]` indexes: none.

### Hub files per merge: the shared files a change has to be wired into

| merge | hub files touched (of 9) | told channels | which |
|---|---|---|---|
| 08c6bb0 Merge farm vehicles: tractor, quad, pickup and trailer as real vehicle | 7 | 1 | sim.rs, app.rs, render.rs, js.rs, lib.rs, main.js, README.md |
| 137f744 Merge the dev menu: ?dev=1 then F9 (or L3+R3), jump to any scene or st | 6 | 1 | sim.rs, lib.rs, director.rs, main.js, hw.mjs, README.md |
| d1a2f37 Merge M23: one footing module (footing::at); 21 public height function | 6 | 0 | sim.rs, app.rs, render.rs, lib.rs, director.rs, README.md |
| 350911c Merge scene 02 actions: peer in at the door, examine the cut tether, k | 5 | 1 | sim.rs, render.rs, lib.rs, director.rs, main.js |
| 4d9cbe2 Merge PF5: the ?perf=1 frame-time overlay (hitch causes from the core) | 5 | 0 | app.rs, render.rs, js.rs, main.js, README.md |
| 93a66e1 Merge the running clock: 2 real minutes a game hour, evening at 17:00  | 4 | 3 | app.rs, render.rs, lib.rs, main.js |
| 0cf9068 Merge sleeping at the varder: climb in, doors swing, lamp-lit night be | 4 | 2 | app.rs, render.rs, lib.rs, director.rs |
| 5fb11b9 Merge three eggs: the mushroom and the clock trees, the bag of white d | 4 | 1 | app.rs, render.rs, lib.rs, README.md |
| d6df82e Merge PF11: low/medium/high quality presets (low keeps the grass tufts | 4 | 0 | app.rs, render.rs, main.js, README.md |
| 490afc6 Merge Xbox controller support in the web build: gamepad.js, analogue a | 4 | 0 | app.rs, js.rs, main.js, README.md |
| 40d6f40 Merge the movement quality harness (animq), three baselines, the anima | 3 | 1 | app.rs, render.rs, README.md |
| 463b768 Merge the feel fix: plain walking and running drawn as posed and where | 3 | 1 | app.rs, render.rs, main.js |
| 9e75ac6 Merge smoother transitions: blend facility (easing, springs, masks, in | 3 | 1 | app.rs, render.rs, README.md |
| 5068aed Merge PF7: the far map built in 8x8-cell chunks under a work budget, s | 3 | 1 | render.rs, main.js, README.md |
| 1298562 Merge phones and full screen: fullscreen button (Alt+Enter), landscape | 3 | 0 | main.js, hw.mjs, README.md |
| 20e28df Merge beta readiness: browser check and cannot-run page, version stamp | 3 | 0 | main.js, hw.mjs, README.md |
| 5436749 Merge PF4: one tile a frame, tiles ahead first; the two rings round hi | 2 | 6 | sim.rs, app.rs |
| dd0d7c4 Merge Skelby Pier stood on and rebuilt (ramp, tea rooms, anglers, iron | 2 | 1 | sim.rs, README.md |
| f548b25 Merge the performance report (harness/tasks/performance.md, PF1-PF18)  | 2 | 0 | main.js, README.md |
| 924316c Merge scene 05 fixes: the burning trap unhitched (no horse), story cha | 1 | 0 | sim.rs |
| 34f3259 Merge PF19: GPU buffer churn 716 -> 199 buffers/s, GC pile-up 28 -> <1 | 1 | 0 | README.md |
| b664579 Merge PF8+PF16: ground heights kept per 4 m point; generated textures  | 1 | 0 | README.md |
| ce2854f Merge building site NB1+NB2: Duck Pond Meadow on Whinney Ings, Meadow  | 0 | 6 |  |
| 5fb5977 Merge bike mounts and handling: front vault and side leg-swing mounts, | 0 | 3 |  |
| 28bff7d Merge Jet Street paving: ground lowered so it never shows through a ca | 0 | 2 |  |
| c058840 Merge PF1+PF2: the far map re-centres only once well past its tile; ea | 0 | 1 |  |
| 63bb373 Merge the playthrough bug hunt: findings P64 to P82, the --clock and - | 0 | 0 |  |
| ad132c1 Merge the bypass rail bridge's deck reaching its skew corners; vehicle | 0 | 0 |  |
| ff9c11e Merge the maintainability review of 2026-11-28 (6.7, M21-M32) and the  | 0 | 0 |  |
| e46574a Merge PF3: Bevy's mesh slabs set up front (8 MB first, 32 MB cap); no  | 0 | 0 |  |

Mean: 2.5 hub files per merge, over the last 30 merges into main.


## Tests (generated by tests.py)

core #[test] functions: 553 (25 #[ignore]d: reports/pictures run by hand). 266 (48%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 287 test a module through its own API.
Modules with no tests: 59 holding 11512 of 70030 code lines (16%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| town::places::allot | 749 | 0 | 0 | 0 | 0 | 0.0 |
| town::stadium | 608 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::edges | 576 | 0 | 0 | 0 | 0 | 0.0 |
| app::commands | 545 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::sight | 505 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 486 | 0 | 0 | 0 | 0 | 0.0 |
| town::works | 464 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::fields | 401 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::terrain | 394 | 0 | 0 | 0 | 0 | 0.0 |
| town::quarry | 364 | 0 | 0 | 0 | 0 | 0.0 |
| town::station | 358 | 0 | 0 | 0 | 0 | 0.0 |
| town::camp | 328 | 0 | 0 | 0 | 0 | 0.0 |
| town::pubs | 306 | 0 | 0 | 0 | 0 | 0.0 |
| town::gatehouse | 304 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 301 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::nodes | 290 | 0 | 0 | 0 | 0 | 0.0 |
| town::sitepave | 282 | 0 | 0 | 0 | 0 | 0.0 |
| town::clocks | 278 | 0 | 0 | 0 | 0 | 0.0 |
| town::softclocks | 221 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 206 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::scrapyard | 206 | 0 | 0 | 0 | 0 | 0.0 |
| render::telly | 178 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::plots | 175 | 0 | 0 | 0 | 0 | 0.0 |
| town::layers | 163 | 0 | 0 | 0 | 0 | 0.0 |
| town::drystone | 155 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::shore | 140 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::bridges | 138 | 0 | 0 | 0 | 0 | 0.0 |
| render::signals | 134 | 0 | 0 | 0 | 0 | 0.0 |
| eggs | 118 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::viaducts | 118 | 0 | 0 | 0 | 0 | 0.0 |
| feature | 113 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::paths | 107 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 105 | 0 | 0 | 0 | 0 | 0.0 |
| app::photo | 103 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::school | 91 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::rails | 88 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::busstation | 88 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::areas | 87 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::market | 84 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::church | 83 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 78 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::folly | 77 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::kit | 77 | 0 | 0 | 0 | 0 | 0.0 |
| render::strays | 76 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::fair | 75 | 0 | 0 | 0 | 0 | 0.0 |
| gfx::mirror | 74 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 66 | 0 | 0 | 0 | 0 | 0.0 |
| render::doors | 58 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::enginehouse | 57 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::field | 55 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::cemetery | 50 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::trig | 50 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::mast | 49 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::sites | 48 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 40 | 0 | 0 | 0 | 0 | 0.0 |
| signals | 40 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::shops | 36 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gate | 33 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::viaduct | 33 | 0 | 0 | 0 | 0 | 0.0 |
| app::perf | 25 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::station | 24 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::power | 23 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::phonebox | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::hide | 21 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::farm | 19 | 0 | 0 | 0 | 0 | 0.0 |
| (map) | 18 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::newbuild | 17 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::coursing | 16 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::postoffice | 14 | 0 | 0 | 0 | 0 | 0.0 |
| grid | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::football | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gasworks | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::harbour | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::prison | 12 | 0 | 0 | 0 | 0 | 0.0 |
| sun | 11 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::pub | 11 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::warehouse | 11 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::horses | 10 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::clocks | 9 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::camp | 8 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::green | 8 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::chippy | 7 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::supermarket | 6 | 0 | 0 | 0 | 0 | 0.0 |
| sim | 3764 | 27 | 0 | 26 | 901 | 7.2 |
| render | 3535 | 18 | 0 | 9 | 739 | 5.1 |
| story::director | 2919 | 38 | 0 | 38 | 1534 | 13.0 |
| jobs | 2331 | 21 | 1 | 14 | 516 | 9.0 |
| tex | 2004 | 4 | 1 | 0 | 181 | 2.0 |
| fight | 1902 | 11 | 0 | 9 | 343 | 5.8 |
| town | 1549 | 1 | 0 | 0 | 18 | 0.6 |
| roads::ground | 1410 | 2 | 1 | 1 | 167 | 1.4 |
| town::farm | 1271 | 2 | 0 | 0 | 89 | 1.6 |
| strays | 1260 | 10 | 2 | 10 | 328 | 7.9 |
| stealth | 1239 | 7 | 0 | 3 | 131 | 5.6 |
| story::data | 1139 | 7 | 0 | 0 | 287 | 6.1 |
| meshgen | 1081 | 9 | 0 | 0 | 303 | 8.3 |
| roads::layout | 949 | 4 | 0 | 0 | 85 | 4.2 |
| tex::fronts | 920 | 1 | 0 | 0 | 31 | 1.1 |
| sim::moves | 890 | 12 | 1 | 12 | 350 | 13.5 |
| gang | 837 | 5 | 0 | 4 | 150 | 6.0 |
| story::check | 833 | 3 | 0 | 0 | 146 | 3.6 |
| roads | 801 | 16 | 1 | 5 | 522 | 20.0 |
| gesture | 782 | 3 | 0 | 0 | 74 | 3.8 |
| world | 754 | 3 | 0 | 1 | 63 | 4.0 |
| animals | 730 | 5 | 0 | 5 | 203 | 6.8 |
| boxing | 727 | 7 | 0 | 0 | 232 | 9.6 |
| scramblers | 714 | 6 | 0 | 5 | 163 | 8.4 |
| crowd | 675 | 5 | 0 | 4 | 166 | 7.4 |
| town::hedge | 674 | 2 | 0 | 0 | 41 | 3.0 |
| beasts | 657 | 4 | 0 | 0 | 163 | 6.1 |
| fx | 604 | 2 | 0 | 0 | 68 | 3.3 |
| roads::build | 587 | 3 | 0 | 2 | 75 | 5.1 |
| render::blend | 581 | 13 | 0 | 2 | 288 | 22.4 |
| roads::patterns | 576 | 5 | 0 | 0 | 175 | 8.7 |
| sim::carry | 524 | 6 | 0 | 5 | 286 | 11.5 |
| prejudice | 503 | 4 | 0 | 3 | 109 | 8.0 |
| story::gen | 490 | 4 | 0 | 0 | 73 | 8.2 |
| app | 482 | 23 | 4 | 19 | 1214 | 47.7 |
| sim::parking | 437 | 14 | 3 | 8 | 503 | 32.0 |
| tex::hedge | 435 | 1 | 0 | 0 | 37 | 2.3 |
| face | 430 | 3 | 0 | 0 | 67 | 7.0 |
| sim::graph | 429 | 3 | 0 | 1 | 79 | 7.0 |
| tex::allot | 418 | 2 | 0 | 0 | 43 | 4.8 |
| plan | 410 | 3 | 0 | 0 | 43 | 7.3 |
| town::rock | 410 | 2 | 0 | 1 | 83 | 4.9 |
| tex::superstore | 408 | 1 | 0 | 0 | 32 | 2.5 |
| render::motos | 393 | 2 | 0 | 0 | 34 | 5.1 |
| story::director::jump | 385 | 3 | 0 | 3 | 65 | 7.8 |
| tex::decals | 385 | 2 | 0 | 0 | 38 | 5.2 |
| record | 382 | 8 | 0 | 2 | 178 | 20.9 |
| town::places::pier | 380 | 1 | 0 | 1 | 82 | 2.6 |
| story::director::days | 364 | 3 | 0 | 2 | 121 | 8.2 |
| roads::picture | 360 | 3 | 0 | 1 | 85 | 8.3 |
| tex::garage | 359 | 1 | 0 | 0 | 33 | 2.8 |
| farmyard | 355 | 4 | 0 | 4 | 200 | 11.3 |
| town::graph | 348 | 31 | 4 | 5 | 2211 | 89.1 |
| story::director::act | 327 | 4 | 0 | 4 | 131 | 12.2 |
| town::furniture | 322 | 2 | 1 | 2 | 127 | 6.2 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| roads::signals | 307 | 4 | 0 | 1 | 105 | 13.0 |
| footing | 306 | 6 | 3 | 3 | 467 | 19.6 |
| town::signs | 293 | 1 | 0 | 0 | 28 | 3.4 |
| ragdoll::fall | 291 | 3 | 0 | 0 | 62 | 10.3 |
| story::director::bed | 276 | 3 | 0 | 3 | 106 | 10.9 |
| signfont | 271 | 2 | 0 | 0 | 29 | 7.4 |
| sim::traffic_tests | 270 | 2 | 1 | 1 | 0 | 7.4 |
| town::places | 269 | 7 | 0 | 2 | 391 | 26.0 |
| render::eggs | 267 | 2 | 0 | 1 | 63 | 7.5 |
| look | 265 | 2 | 0 | 0 | 43 | 7.5 |
| gfx | 257 | 4 | 0 | 0 | 97 | 15.6 |
| js | 244 | 2 | 0 | 0 | 55 | 8.2 |
| roads::hill | 243 | 3 | 0 | 2 | 43 | 12.3 |
| town::places::spire | 242 | 2 | 0 | 2 | 68 | 8.3 |
| sim::moto::mount | 233 | 2 | 0 | 2 | 112 | 8.6 |
| garden | 227 | 3 | 0 | 2 | 89 | 13.2 |
| town::superstore | 226 | 1 | 0 | 0 | 39 | 4.4 |
| models | 224 | 3 | 0 | 0 | 62 | 13.4 |
| ragdoll | 216 | 7 | 0 | 0 | 168 | 32.4 |
| render::folk | 208 | 1 | 0 | 1 | 33 | 4.8 |
| ride | 207 | 7 | 0 | 7 | 198 | 33.8 |
| town::graph::lxing | 197 | 1 | 0 | 0 | 38 | 5.1 |
| driven | 173 | 2 | 0 | 2 | 76 | 11.6 |
| tex::limestone | 171 | 1 | 0 | 0 | 22 | 5.8 |
| gesture::varder | 154 | 4 | 0 | 0 | 81 | 26.0 |
| render::vardergfx | 153 | 3 | 0 | 3 | 102 | 19.6 |
| tex::works | 153 | 1 | 0 | 0 | 18 | 6.5 |
| render::fightgfx | 150 | 1 | 0 | 0 | 12 | 6.7 |
| story::mouth | 139 | 4 | 0 | 0 | 84 | 28.8 |
| tex::dial | 131 | 1 | 0 | 1 | 25 | 7.6 |
| render::animq | 127 | 1 | 0 | 1 | 40 | 7.9 |
| coats | 127 | 2 | 0 | 0 | 40 | 15.7 |
| story | 123 | 12 | 1 | 2 | 309 | 97.6 |
| sim::moto | 120 | 8 | 1 | 0 | 168 | 66.7 |
| town::shopfronts | 115 | 3 | 0 | 0 | 33 | 26.1 |
| render::clocks | 106 | 1 | 0 | 1 | 18 | 9.4 |
| math | 103 | 2 | 0 | 0 | 59 | 19.4 |
| sim::way | 102 | 2 | 0 | 2 | 61 | 19.6 |
| clocks | 98 | 4 | 0 | 2 | 90 | 40.8 |
| story::director::dip | 98 | 2 | 0 | 0 | 44 | 20.4 |
| eggs::genie | 96 | 3 | 0 | 3 | 63 | 31.2 |
| tex::softtrees | 94 | 1 | 0 | 0 | 39 | 10.6 |
| roads::spots | 90 | 2 | 0 | 1 | 50 | 22.2 |
| sim::pops | 82 | 3 | 0 | 3 | 207 | 36.6 |
| roads::sites | 78 | 1 | 0 | 0 | 22 | 12.8 |
| eggs::yardman | 74 | 2 | 0 | 1 | 53 | 27.0 |
| bus | 73 | 2 | 0 | 1 | 57 | 27.4 |
| render::farmgfx | 71 | 1 | 0 | 0 | 44 | 14.1 |
| json | 66 | 2 | 0 | 0 | 18 | 30.3 |
| weather | 63 | 1 | 0 | 0 | 19 | 15.9 |
| roads::bus | 63 | 1 | 0 | 1 | 37 | 15.9 |
| terrain | 61 | 1 | 0 | 0 | 33 | 16.4 |
| busker | 60 | 1 | 0 | 1 | 37 | 16.7 |
| varder | 60 | 1 | 0 | 0 | 23 | 16.7 |
| eggs::mushroom | 59 | 1 | 0 | 1 | 34 | 16.9 |
| daytime | 54 | 2 | 0 | 0 | 36 | 37.0 |
| town::places::kind | 45 | 1 | 0 | 0 | 23 | 22.2 |
| dev | 42 | 1 | 0 | 1 | 20 | 23.8 |
| sim::rngs | 42 | 1 | 0 | 0 | 18 | 23.8 |
| sim::quad | 41 | 2 | 0 | 0 | 49 | 48.8 |
| roads::named | 41 | 2 | 0 | 0 | 36 | 48.8 |
| act | 38 | 1 | 0 | 0 | 17 | 26.3 |
| sim::tractor | 36 | 2 | 0 | 0 | 44 | 55.6 |
| sim::trailer | 36 | 1 | 0 | 0 | 36 | 27.8 |
| sim::rescue | 30 | 1 | 0 | 1 | 17 | 33.3 |
| radio | 27 | 1 | 0 | 0 | 9 | 37.0 |
| town::mushrooms | 26 | 1 | 0 | 0 | 24 | 38.5 |
| sim::pickup | 6 | 1 | 0 | 0 | 16 | 166.7 |

By component (a submodule may be covered by its parent's tests): no tests at all in feature (113 LOC), (lib) (40 LOC), signals (40 LOC). Test density per component: town 3.7/kLOC, story 10.9/kLOC, sim 12.4/kLOC, render 6.8/kLOC, roads 8.4/kLOC, tex 2.9/kLOC, jobs 9.0/kLOC, fight 5.8/kLOC, strays 7.9/kLOC, stealth 5.6/kLOC, app 19.9/kLOC, meshgen 8.3/kLOC, gesture 7.5/kLOC, gang 6.0/kLOC, world 4.0/kLOC, animals 6.8/kLOC, boxing 9.6/kLOC, scramblers 8.4/kLOC, crowd 7.4/kLOC, beasts 6.1/kLOC, fx 3.3/kLOC, ragdoll 19.7/kLOC, prejudice 8.0/kLOC, face 7.0/kLOC, plan 7.3/kLOC, record 20.9/kLOC, farmyard 11.3/kLOC, eggs 17.3/kLOC, gfx 12.1/kLOC, docks 16.3/kLOC, footing 19.6/kLOC

### Harness scenarios

184 scenarios; 40 assert nothing (pure screenshot/looking); 1913 expect/until checks in all; 2499 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 81 | backyards, border, boundaries, boxing, bus, bypass-bridge, cobs, coursing, days, devmenu ... |
| world/town | 35 | beck, blendswap, border, boxing, bus, clocks, docks, eggs, estate, farm-vehicles ... |
| animals | 35 | border, boundaries, bypass-bridge, cobs, coursing, follow-camera, front, gang, green-horse, green-horses ... |
| story | 35 | clock, days-clock, days, devmenu, eggs, ending-camp, gazette-chaotic, gazette-peaceful, green-horse, job-lost-repeat ... |
| jobs | 27 | boards, days, devmenu, fair-fight, fight-feel, gamepad, hit-reactions, job-boot, job-chippy, job-fair ... |
| fight | 11 | boxing, fair-fight, fight-feel, hit-reactions, small-faults, story-05-crossing-over, story-06-the-horse-fair, story-10-the-warehouse, story-11-the-viaduct, transitions ... |
| fx | 9 | fire, job-lift, job-lost-repeat, moor-ground, parked, quay-edge, small-faults, trap, vehicles |
| gang | 4 | gang, stealth, story-05-crossing-over, story-11-the-road-back |
| bus | 2 | bus, townsfolk |
| sim::moves | 2 | front, moves |
| prejudice | 2 | gazette-chaotic, gazette-peaceful |
| radio | 2 | radio-story, radio |

Screenshot-only scenarios: anim-look, crag, districts, farms, garages, gestures, jet-street, mapfix, newbuild, patrol-alley-slab, patrol-author-junctions, patrol-beck-no-bridge, patrol-bypass-underbridge, patrol-corner-facets, patrol-fields-above, patrol-flat-boxes, patrol-flat-roofs, patrol-harbour-steps, patrol-ings-lane-stub, patrol-junction-step, patrol-mine, patrol-night-roads, patrol-rail-underbridge, patrol-slip-blob, patrol-staithe-steps, patrol-station, patrol-supermarket, patrol-turning-head, patrol-van-floor, patrol-wall-float, patrol-wet-puddles, player, quarry, shopfronts, sitepave, skeleton, supermarket-doors, title-still, walkcycle, water

## Change history (generated by history.py)

Non-merge commits: 619 (history spans 2026-11-21 .. 2026-11-28); merges: 217.
Files per non-merge commit (code+docs, generated excluded): median 4, p75 10, p90 18, max 219.
Areas per commit (core, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 2, p90 5.

### Of 464 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| docs | 135 | 29% |
| scenarios | 119 | 26% |
| tasks | 110 | 24% |
| harness-code | 92 | 20% |
| tools | 85 | 18% |
| other | 72 | 16% |
| page | 47 | 10% |
| story | 46 | 10% |
| webgpu | 41 | 9% |
| blender | 33 | 7% |
| map-data | 18 | 4% |
| baked-assets | 12 | 3% |
| executor | 2 | 0% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/sim.rs | 85 | 8453 | 1750 | 148750 |
| core/src/render.rs | 85 | 7499 | 1700 | 144500 |
| executor-wasm/main.js | 50 | 2335 | 1839 | 91950 |
| core/src/story/director.rs | 53 | 4353 | 1480 | 78440 |
| core/src/fight.rs | 29 | 3159 | 2638 | 76502 |
| core/src/story/director/tests.rs | 38 | 1867 | 1796 | 68248 |
| core/src/app.rs | 95 | 3506 | 634 | 60230 |
| core/src/render/people.rs | 28 | 2595 | 1989 | 55692 |
| core/src/story/data.rs | 31 | 2391 | 1771 | 54901 |
| core/src/jobs.rs | 34 | 6240 | 1614 | 54876 |
| core/src/sim/cars.rs | 30 | 2110 | 1283 | 38490 |
| core/src/app/tests.rs | 64 | 1285 | 600 | 38400 |
| assets/hwm.py | 16 | 2603 | 2343 | 37488 |
| core/src/gang.rs | 31 | 1537 | 1197 | 37107 |
| core/src/sim/people.rs | 29 | 1801 | 1256 | 36424 |
| core/src/sim/moves.rs | 21 | 2193 | 1488 | 31248 |
| assets/person_kit.py | 13 | 2936 | 2334 | 30342 |
| core/src/crowd.rs | 29 | 1607 | 1035 | 30015 |
| core/src/story/director/stage.rs | 32 | 1421 | 896 | 28672 |
| core/src/animals.rs | 25 | 1319 | 1123 | 28075 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/app.rs | core/src/render.rs | 35 | 37% | 41% |
| core/src/app.rs | executor-wasm/main.js | 31 | 33% | 62% |
| core/src/app.rs | core/src/sim.rs | 30 | 32% | 35% |
| core/src/render.rs | core/src/sim.rs | 24 | 28% | 28% |
| core/src/app.rs | core/src/js.rs | 22 | 23% | 88% |
| core/src/app.rs | core/src/app/tests.rs | 22 | 23% | 34% |
| core/src/story/director.rs | core/src/story/director/tests.rs | 21 | 40% | 55% |
| core/src/sim.rs | core/src/story/director.rs | 21 | 25% | 40% |
| core/src/app.rs | harness/hw.mjs | 20 | 21% | 53% |
| core/src/app/tests.rs | core/src/sim.rs | 20 | 31% | 24% |
| core/src/story/director.rs | core/src/story/director/stage.rs | 19 | 36% | 59% |
| core/src/story/director/stage.rs | core/src/story/director/tests.rs | 19 | 59% | 50% |
| core/src/app.rs | core/src/lib.rs | 18 | 19% | 51% |
| core/src/app/tests.rs | core/src/render.rs | 18 | 28% | 21% |
| core/src/js.rs | executor-wasm/main.js | 17 | 68% | 34% |
| core/src/sim.rs | core/src/sim/cars.rs | 17 | 20% | 57% |
| core/src/story/data.rs | core/src/story/director.rs | 17 | 55% | 32% |
| core/src/gang.rs | core/src/sim.rs | 17 | 55% | 20% |
| executor-wasm/main.js | harness/hw.mjs | 17 | 34% | 45% |
| core/src/sim.rs | core/src/sim/people.rs | 16 | 19% | 55% |
| core/src/fight.rs | core/src/gang.rs | 16 | 55% | 52% |
| core/src/lib.rs | core/src/render.rs | 16 | 46% | 19% |
| core/src/lib.rs | core/src/sim.rs | 16 | 46% | 19% |
| core/src/render.rs | executor-wasm/main.js | 16 | 19% | 32% |
| core/src/sim.rs | executor-wasm/main.js | 16 | 19% | 32% |
| webgpu/src/lib.rs | webgpu/src/sky.rs | 15 | 52% | 62% |
| core/src/app.rs | core/src/app/commands.rs | 15 | 16% | 58% |
| core/src/app.rs | core/src/feature.rs | 15 | 16% | 56% |
| core/src/animals.rs | core/src/sim.rs | 14 | 56% | 16% |
| core/src/render.rs | core/src/render/people.rs | 14 | 16% | 50% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (31); core/src/app.rs + harness/hw.mjs (20); core/src/js.rs + executor-wasm/main.js (17); executor-wasm/main.js + harness/hw.mjs (17); core/src/render.rs + executor-wasm/main.js (16); core/src/sim.rs + executor-wasm/main.js (16); core/src/sim.rs + harness/hw.mjs (14); core/src/lib.rs + executor-wasm/main.js (13); core/src/lib.rs + harness/hw.mjs (13); core/src/render.rs + harness/hw.mjs (13); core/src/app/tests.rs + executor-wasm/main.js (13); core/src/app.rs + tools/maint/contracts.py (12); core/src/render.rs + webgpu/src/lib.rs (12); core/src/story/director.rs + executor-wasm/main.js (12); core/src/app/tests.rs + harness/hw.mjs (11)

### Merge-conflict hotspots: files changed on both sides of a merge (217 merges)

| file | merges where both sides changed it |
|---|---|
| harness/README.md | 52 |
| core/src/render.rs | 44 |
| core/src/app/tests.rs | 44 |
| core/src/app.rs | 37 |
| core/src/town/graph.rs | 33 |
| core/src/sim.rs | 30 |
| core/src/town.rs | 30 |
| harness/tasks/visual.md | 28 |
| executor-wasm/main.js | 27 |
| core/src/town/graph/tests.rs | 27 |
| core/src/town/places/tests.rs | 27 |
| core/src/tex.rs | 25 |
| harness/hw.mjs | 21 |
| core/src/story/director.rs | 20 |
| harness/docs/game.md | 19 |
| harness/tasks/playthrough.md | 19 |
| core/src/meshgen.rs | 19 |
| docs/STORY_PIPELINE.md | 18 |
| core/src/sim/cars.rs | 17 |
| core/src/story/director/tests.rs | 16 |
| core/src/lib.rs | 15 |
| harness/TASKS.md | 15 |
| core/src/town/places.rs | 14 |
| core/src/sim/people.rs | 13 |
| core/src/render/people.rs | 13 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 1832 of 92522 lines (2.0%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 216 | 1943 | 11% |
| assets/player.py | 196 | 802 | 24% |
| assets/hwm.py | 189 | 2074 | 9% |
| assets/carkit.py | 104 | 1227 | 8% |
| core/src/story/director/tests.rs | 76 | 1320 | 6% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| core/src/story/gen.rs | 59 | 381 | 15% |
| map/src/town/graph/tests.rs | 45 | 1394 | 3% |
| map/src/world.rs | 37 | 582 | 6% |
| assets/moto.py | 35 | 286 | 12% |
| webgpu/src/fire.rs | 32 | 268 | 12% |
| map/src/tex/allot.rs | 32 | 331 | 10% |
| map/src/tex/hedge.rs | 32 | 354 | 9% |
| core/src/jobs/catalog.rs | 28 | 726 | 4% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (99); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (40); assets/farm_parts.py ~ assets/moto.py (16); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (12); assets/horse.py ~ assets/shapes.py (10); assets/quad.py ~ assets/tractor.py (8); core/src/gang.rs ~ core/src/sim/police.rs (8); assets/blendswap.py ~ assets/hwm.py (5); core/src/app/tests.rs ~ core/src/app/tests/told.rs (5); assets/horse.py ~ assets/sheep.py (4); assets/shapes.py ~ assets/sheep.py (4); map/src/footing.rs ~ map/src/footing/tests.rs (4); assets/cart.py ~ assets/horse.py (3); assets/cart.py ~ assets/vardo.py (3)

### renamed: 3422 of 92522 lines (3.7%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| core/src/story/director/tests.rs | 215 | 1320 | 16% |
| assets/person_kit.py | 210 | 1943 | 11% |
| assets/player.py | 198 | 802 | 25% |
| assets/hwm.py | 151 | 2074 | 7% |
| map/src/tex.rs | 87 | 1634 | 5% |
| core/src/story/data.rs | 84 | 895 | 9% |
| assets/horse.py | 78 | 360 | 22% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| assets/carkit.py | 74 | 1227 | 6% |
| map/src/town/graph/tests.rs | 73 | 1394 | 5% |
| core/src/jobs/catalog.rs | 72 | 726 | 10% |
| assets/people.py | 66 | 1686 | 4% |
| map/src/tex/allot.rs | 62 | 331 | 19% |
| map/src/meshgen.rs | 61 | 777 | 8% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (85); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (29); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (27); assets/farm_parts.py ~ assets/moto.py (16); assets/horse.py ~ assets/shapes.py (13); assets/moto.py ~ assets/quad.py (13); assets/quad.py ~ assets/tractor.py (8); assets/horse.py ~ assets/sheep.py (7); assets/shapes.py ~ assets/sheep.py (7); assets/moto.py ~ assets/tractor.py (7); core/src/gang.rs ~ core/src/prejudice.rs (7); core/src/gang.rs ~ core/src/sim/police.rs (6); core/src/sim/moves.rs ~ map/src/tex.rs (6); assets/blendswap.py ~ assets/carkit.py (5)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 24 | 24 | 9 | 9 |  |
| map/MAP.md | 18 | 17 | 103 | 103 | harness/out/roads/town.png |
| harness/README.md | 87 | 79 | 33 | 32 | executor-wasm/pkg-webgpu/, executor-wasm/pkg-webgpu/, harness/out/gpu/drive/garth-120-air.json, harness/out/, assets/out/, assets/out/player_q_sheet.png, meshgen::embedded_png, story/*.rs, docs/pad.md |
| docs/STORY_PIPELINE.md | 54 | 49 | 20 | 20 | harness/out/story/check.txt, executor-wasm/pkg*, harness/out/story/build.json, harness/out/story/status.md, story/scenes/NN-name.txt |
| README.md | 30 | 30 | 0 | 0 |  |
| assets/CARS.md | 18 | 18 | 12 | 12 |  |
| assets/PEOPLE.md | 26 | 24 | 13 | 13 | assets/out/person_tex_compare.png, assets/out/ |
| harness/docs/animals.md | 15 | 15 | 14 | 14 |  |
| harness/docs/animq.md | 8 | 8 | 0 | 0 |  |
| harness/docs/blend.md | 3 | 3 | 0 | 0 |  |
| harness/docs/dev.md | 10 | 10 | 2 | 2 |  |
| harness/docs/eggs.md | 6 | 6 | 2 | 2 |  |
| harness/docs/farm.md | 10 | 10 | 3 | 2 | town::farm_kit |
| harness/docs/fight.md | 5 | 5 | 4 | 4 |  |
| harness/docs/game.md | 41 | 41 | 24 | 24 |  |
| harness/docs/gang.md | 4 | 4 | 1 | 1 |  |
| harness/docs/jobs.md | 4 | 4 | 3 | 3 |  |
| harness/docs/mobile.md | 2 | 2 | 0 | 0 |  |
| harness/docs/moto.md | 8 | 8 | 8 | 8 |  |
| harness/docs/moves.md | 6 | 6 | 1 | 1 |  |
| harness/docs/pad.md | 4 | 4 | 3 | 3 |  |
| harness/docs/patrol.md | 3 | 3 | 0 | 0 |  |
| harness/docs/playthrough.md | 6 | 6 | 0 | 0 |  |
| harness/docs/prejudice.md | 4 | 4 | 1 | 1 |  |
| harness/docs/record.md | 5 | 5 | 1 | 1 |  |
| harness/docs/stealth.md | 6 | 6 | 4 | 4 |  |
| harness/docs/story.md | 18 | 18 | 0 | 0 |  |
| docs/story/actions.md | 14 | 13 | 16 | 16 | story/director/bed.rs |
| docs/story/cuts.md | 1 | 1 | 0 | 0 |  |
| docs/story/days.md | 6 | 6 | 1 | 1 |  |
| docs/story/narrators.md | 3 | 3 | 2 | 2 |  |
| docs/story/performance.md | 4 | 4 | 0 | 0 |  |
| docs/story/runtime.md | 6 | 6 | 6 | 6 |  |
| docs/story/sight.md | 3 | 3 | 0 | 0 |  |

Overall: 445/462 path refs and 284/286 symbol refs resolve (97.5%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 371 code files (149938 lines): 0. `#[allow(dead_code|unused)]`: 2 (core/src/render.rs 1, map/src/footing.rs 1).
"<NAME> HOOK" comments marking where a feature is wired into shared files: 178 in 34 files (render/people.rs 24, sim.rs 16, fight.rs 12, app.rs 11, sim/people.rs 10, render.rs 9, sim/cars.rs 9, animals.rs 7, gang.rs 6, story/director/stage.rs 6).

### include_bytes!/include_str! (compile-time coupling to data files)

74 includes; by top directory of the target: {'harness/': 3, 'core/': 4, 'executor-wasm/': 3, 'map/': 14, 'story/': 31, 'voice/': 2, 'game/': 17}. Files including: {'core/src/app/tests.rs': 5, 'core/src/js.rs': 4, 'core/src/prejudice.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 29, 'core/src/story/mouth.rs': 4, 'map/src/meshgen.rs': 14, 'map/src/plan.rs': 10, 'map/src/roads.rs': 1, 'map/src/roads/hill.rs': 1, 'map/src/roads/tests.rs': 1, 'webgpu/src/character.rs': 1, 'webgpu/src/grade.rs': 2}

### cfg switches

test: 157, feature="embed-models": 6, target_arch="wasm32": 3
