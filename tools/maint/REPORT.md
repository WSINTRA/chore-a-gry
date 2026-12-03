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
| 1 Module dependency structure | 15 | 4.9 | largest component cycle 29/59 -> 6.4; mutual component pairs 43 -> 0.0; component graph density 0.11 -> 8.4; core modules used per client [9] -> 5.5 |
| 2 Cohesion | 12 | 4.7 | code in files >1000 lines 22% -> 8.0; Sim methods 377 in 30 files -> 0.0; largest file 2019 code lines -> 6.2 |
| 3 API surface and encapsulation | 15 | 6.8 | pub share of all struct fields 14% -> 10.0; external writes to Sim fields 935 from 74 files -> 0.0; top-level items pub 30% -> 10.0; string contracts: 2 mismatches, schema-checked: yes -> 9.0 |
| 4 Change coupling (history) | 15 | 8.3 | hub files per merge 2.1/9 (the last 30 merges) -> 9.8; core commits also touching harness code / page 21% -> 6.4; busiest file in 15% of commits -> 7.9; top code merge hotspot in 19% of merges -> 8.7; median files per commit 4 -> 8.9 |
| 5 Client contract | 10 | 9.1 | core commits touching WebGPU client 8% -> 9.0; core items imported by the client and tools 41 -> 8.4; contract tests (gfx, app::tests::mirror) 7 -> 10.0 |
| 6 Complexity | 8 | 5.6 | p90 function length 49 -> 7.3; core functions >100 lines 60 -> 0.0; core functions >50 decision points 11 -> 8.3; literals per named const 16:1 -> 6.7 |
| 7 Tests as a safety net | 12 | 7.6 | code in modules without tests 20% -> 8.4; end-to-end share of unit tests 51% -> 6.6; tests per kLOC 8.0 -> 5.3; harness checks 2037, deterministic stepping: yes -> 10.0 |
| 8 Duplication | 5 | 8.8 | exact clone lines 2.1% -> 9.0; renamed clone lines 3.9% -> 8.5 |
| 9 Docs and hygiene | 5 | 9.1 | doc code refs resolving 97.8% -> 8.9; TODO/FIXME 0 -> 10.0; dead-code allows 2 -> 9.3; harness/README.md changed on both sides of 23% of merges -> 8.1 |
| 10 Build/asset/parallel-work factors | 3 | 3.1 | largest core crate (chore_core; chore_core 40898, chore_map 36939) 40898 code lines in one compilation unit -> 2.3; core include_bytes! into game/assets 18 -> 4.0 |

Beyond the floor (sub-scores at 0, which the overall score no longer follows): mutual component pairs 43 (0 from 25); Sim methods 377 in 30 files (0 from 250); external writes to Sim fields 935 from 74 files (0 from 800); core functions >100 lines 60 (0 from 60)

## Module graph (generated by modgraph.py)

Components (top-level modules): 60; component edges: 392; density 0.11
File modules: 237; file edges: 1240

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| math | 204 | 36 | 0 | 0.0 | 16 |  |
| sim | 12783 | 28 | 30 | 0.52 | 66 | world, fight, docks, ride, gang, grid, jobs, scramblers, ragdoll, strays, signals, compare, coats, roads, record, town, fx, crowd, stealth, garden, math, gesture, driven, footing, prejudice, bus, feature, look, animals, meshgen |
| roads | 8114 | 26 | 5 | 0.16 | 76 | math, tex, plan, terrain, grid |
| feature | 218 | 21 | 25 | 0.54 | 8 | fight, story, radio, ride, gang, render, jobs, scramblers, strays, json, signals, eggs, record, stealth, site, farmyard, garden, plant, busker, js, driven, prejudice, clocks, animals, sim |
| grid | 25 | 21 | 0 | 0.0 | 5 |  |
| world | 1075 | 20 | 7 | 0.26 | 18 | math, plan, meshgen, terrain, grid, coats, roads |
| footing | 539 | 19 | 3 | 0.14 | 8 | world, roads, town |
| js | 376 | 14 | 0 | 0.0 | 57 |  |
| town | 26957 | 14 | 11 | 0.44 | 54 | math, world, signfont, tex, docks, plan, gfx, meshgen, grid, coats, roads |
| look | 425 | 11 | 1 | 0.08 | 9 | tex |
| meshgen | 1760 | 10 | 5 | 0.33 | 28 | math, tex, look, gfx, models |
| gfx | 615 | 9 | 3 | 0.25 | 13 | tex, meshgen, math |
| coats | 236 | 8 | 0 | 0.0 | 10 |  |
| gesture | 1466 | 8 | 8 | 0.5 | 43 | math, varder, footing, gfx, meshgen, face, sim, models |
| crowd | 1057 | 7 | 13 | 0.65 | 7 | math, world, gesture, town, footing, bus, garden, plan, look, sun, sim, grid, roads |
| tex | 7792 | 7 | 4 | 0.36 | 62 | math, signfont, meshgen, coats |
| animals | 1201 | 6 | 8 | 0.57 | 6 | math, world, town, sim, coats, grid, jobs, roads |
| boxing | 1221 | 6 | 3 | 0.33 | 10 | math, ragdoll, look |
| sun | 31 | 6 | 0 | 0.0 | 2 |  |
| jobs | 3648 | 5 | 10 | 0.67 | 13 | math, world, town, footing, feature, look, plant, sim, grid, roads |
| json | 109 | 5 | 0 | 0.0 | 3 |  |
| plan | 538 | 5 | 1 | 0.17 | 10 | grid |
| ragdoll | 742 | 5 | 4 | 0.44 | 9 | footing, world, models, math |
| record | 476 | 5 | 3 | 0.38 | 5 | json, feature, sim |
| render | 10484 | 5 | 38 | 0.88 | 10 | world, signfont, fight, docks, daytime, gfx, gang, grid, jobs, varder, beasts, ragdoll, strays, act, signals, compare, eggs, sun, face, coats, roads, fx, town, site, crowd, boxing, garden, math, gesture, tex, footing, prejudice, clocks, look, animals, meshgen, sim, models |
| bus | 166 | 4 | 3 | 0.43 | 5 | grid, roads, sim |
| compare | 75 | 4 | 0 | 0.0 | 4 |  |
| docks | 529 | 4 | 4 | 0.5 | 33 | math, world, roads, sun |
| fight | 2694 | 4 | 11 | 0.73 | 7 | math, world, crowd, ragdoll, footing, boxing, feature, sim, grid, roads, record |
| gang | 1203 | 4 | 10 | 0.71 | 7 | math, world, crowd, footing, boxing, feature, sim, grid, roads, record |
| garden | 414 | 4 | 9 | 0.69 | 14 | math, gesture, town, crowd, footing, feature, sim, roads, js |
| models | 408 | 4 | 2 | 0.33 | 28 | meshgen, math |
| story | 11331 | 4 | 17 | 0.81 | 6 | math, world, gesture, varder, footing, boxing, feature, act, bus, roads, look, json, face, jobs, sim, record, js |
| face | 692 | 3 | 3 | 0.5 | 11 | gfx, meshgen, math |
| fx | 822 | 3 | 5 | 0.62 | 5 | math, world, footing, gfx, sim |
| prejudice | 719 | 3 | 7 | 0.7 | 6 | math, footing, feature, story, sim, grid, roads |
| scramblers | 910 | 3 | 12 | 0.8 | 4 | math, world, town, site, footing, boxing, roads, feature, look, grid, sim, js |
| signals | 58 | 3 | 4 | 0.57 | 11 | feature, roads, js, sim |
| signfont | 366 | 3 | 0 | 0.0 | 5 |  |
| site | 494 | 3 | 13 | 0.81 | 3 | math, world, town, crowd, stealth, footing, feature, look, animals, render, grid, sim, js |
| stealth | 1646 | 3 | 10 | 0.77 | 7 | math, world, docks, footing, boxing, feature, animals, gang, sim, roads |
| strays | 1496 | 3 | 8 | 0.73 | 5 | math, world, feature, animals, sun, sim, grid, roads |
| varder | 139 | 3 | 3 | 0.5 | 25 | math, world, roads |
| act | 80 | 2 | 1 | 0.33 | 5 | math |
| busker | 133 | 2 | 7 | 0.78 | 2 | gesture, crowd, feature, sim, grid, roads, js |
| clocks | 252 | 2 | 7 | 0.78 | 5 | math, world, town, feature, sim, busker, js |
| daytime | 135 | 2 | 1 | 0.33 | 4 | sun |
| driven | 303 | 2 | 4 | 0.67 | 2 | footing, gesture, roads, sim |
| eggs | 860 | 2 | 9 | 0.82 | 4 | math, town, roads, feature, look, render, grid, sim, js |
| plant | 219 | 2 | 5 | 0.71 | 2 | town, feature, grid, sim, js |
| ride | 511 | 2 | 4 | 0.67 | 2 | footing, sim, math, ragdoll |
| terrain | 126 | 2 | 3 | 0.6 | 4 | grid, math, plan |
| beasts | 1583 | 1 | 8 | 0.89 | 28 | math, tex, footing, gfx, meshgen, compare, render, coats |
| dev | 139 | 1 | 3 | 0.75 | 1 | feature, sim, js |
| farmyard | 485 | 1 | 7 | 0.88 | 1 | math, town, feature, sim, grid, roads, js |
| radio | 53 | 1 | 5 | 0.83 | 1 | feature, story, json, roads, js |
| weather | 110 | 1 | 2 | 0.67 | 1 | gfx, math |
| (map) | 26 | 0 | 0 | 0.0 | 0 |  |
| (root) | 63 | 0 | 0 | 0.0 | 0 |  |
| app | 1541 | 0 | 23 | 1.0 | 0 | world, fight, daytime, story, gfx, render, scramblers, weather, json, compare, sun, coats, roads, town, fx, dev, js, gesture, footing, feature, bus, look, sim |

### Cycles

Component-level strongly connected components (size>1): 2
- size 5: gfx, look, meshgen, models, tex
- size 29: animals, beasts, bus, busker, clocks, crowd, driven, eggs, farmyard, feature, fight, fx, gang, garden, gesture, jobs, plant, prejudice, radio, record, render, ride, scramblers, signals, sim, site, stealth, story, strays

Mutual (two-way) component pairs: 43 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| animals | sim | 6 | Car, Driver, Phase, Sim, Step, horse_stride | 3 | Course, Horse, Sheep |
| beasts | render | 6 | H, Surfs, mesh_node, parts_surfaces, pivot, set | 28 | DOG_SOLES, DogMood, DogWhole, HORSE_SOLES, HorseAnim, HorseGfx, HorsePoints, Rig |
| bus | sim | 6 | Ai, Car, CarKind, Driver, Sim, leave | 4 | BUS_WAIT, bus_next, bus_stop_at, stops |
| busker | feature | 3 | Cx, Feature, StoryView | 1 | Busker |
| clocks | feature | 3 | Cx, Feature, StoryView | 1 | Clocks |
| crowd | garden | 9 | BENCH_OFF, RANGE, SCREEN, TABLES, drinker_look, gesture_for, has_screen, on | 1 | Act |
| crowd | sim | 7 | FolkId, HKind, Human, Look, Sim, folk_look, gear_at | 4 | Act, Crowd, Spot, busk_case |
| driven | sim | 6 | Ai, Driver, Look, Phase, Sim, Step | 1 | Driven |
| eggs | feature | 3 | Cx, Feature, StoryView | 1 | Eggs |
| eggs | render | 1 | Render | 3 | Drawn, Show, key |
| farmyard | feature | 3 | Cx, Feature, StoryView | 1 | Farmyard |
| feature | fight | 3 | Fists, PROMPTS, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | gang | 2 | Mallone, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | garden | 1 | Garden | 3 | Cx, Feature, StoryView |
| feature | jobs | 2 | STEPS, Work | 4 | Cx, Feature, Page, StoryView |
| feature | plant | 1 | Plant | 3 | Cx, Feature, StoryView |
| feature | prejudice | 3 | PROMPTS, Prej, STEPS | 4 | Cx, Feature, Page, StoryView |
| feature | radio | 1 | Radio | 2 | Cx, Feature |
| feature | record | 1 | Record | 3 | Cx, Feature, StoryView |
| feature | scramblers | 2 | STEPS, Scramblers | 3 | Cx, Feature, StoryView |
| feature | signals | 1 | Lights | 3 | Cx, Feature, StoryView |
| feature | sim | 8 | Carrying, Input, Moveset, Phase, Prompt, STEPS, Sim, Step | 5 | Cx, Feature, PROMPTS, STEPS, StoryView |
| feature | site | 1 | Site | 3 | Cx, Feature, StoryView |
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
| meshgen | tex | 12 | S, Src, T_BUS, T_MOTO, T_PICKUP, T_QUAD, T_TRACTOR, T_TRAILER | 1 | MODEL_TEX |
| prejudice | sim | 10 | Ai, CarKind, Driver, Fx, HKind, Look, Phase, Prompt | 1 | Prejudice |
| record | sim | 1 | Sim | 2 | Harm, RunRecord |
| render | site | 1 | DogView | 1 | Render |
| ride | sim | 13 | Board, CarKind, Driver, Fx, How, Mount, Phase, Sim | 1 | Rides |
| scramblers | sim | 8 | CarKind, Driver, Fx, HKind, Phase, Sim, Step, THROW | 1 | Scram |
| signals | sim | 2 | Driver, Sim | 2 | Aspect, arm_aspect |
| sim | stealth | 3 | CROUCH_V, NoiseKind, Stealth | 11 | CarKind, Driver, Fx, HKind, Input, Move, Phase, Prompt |
| sim | strays | 2 | Strays, on_carriageway | 6 | Ai, CAR_COLORS, CarKind, Driver, Fx, Sim |

File-level SCCs (size>1): 6
- size 6: roads, roads::build, roads::hill, roads::layout, roads::patterns, roads::sites
- size 2: roads::ground, roads::ground::meet
- size 16: gfx, look, meshgen, models, tex, tex::allot, tex::decals, tex::dial, tex::fronts, tex::garage, tex::hedge, tex::limestone, tex::newbuild, tex::softtrees, tex::superstore, tex::works
- size 68: town, town::camp, town::clocks, town::dress, town::drystone, town::far, town::farm, town::furniture, town::gatehouse, town::graph, town::graph::edges, town::graph::lxing, town::graph::nodes, town::hedge, town::layers, town::newbuild, town::newbuild::house, town::newbuild::yard, town::places, town::places::allot, town::places::busstation, town::places::camp, town::places::cemetery, town::places::chippy, town::places::church, town::places::clocks, town::places::coursing, town::places::enginehouse, town::places::fair, town::places::farm, town::places::field, town::places::folly, town::places::football, town::places::gasworks, town::places::gate, town::places::green, town::places::harbour, town::places::hide, town::places::horses, town::places::kind, town::places::market, town::places::mast, town::places::newbuild, town::places::phonebox, town::places::pier, town::places::postoffice, town::places::power, town::places::prison, town::places::school, town::places::scrapyard, town::places::shops, town::places::spire, town::places::station, town::places::supermarket, town::places::trig, town::places::viaduct, town::places::warehouse, town::plant, town::quarry, town::rock, town::shopfronts, town::signs, town::sitepave, town::stadium, town::station, town::superstore, town::water, town::works
- size 68: animals, beasts, bus, busker, clocks, crowd, driven, eggs, eggs::genie, eggs::mushroom, eggs::yardman, farmyard, feature, fight, fx, gang, garden, gesture, gesture::varder, jobs, jobs::labour, plant, prejudice, radio, record, render, render::clocks, render::doors, render::eggs, render::far, render::fightgfx, render::folk, render::motos, render::moves, render::people, render::signals, render::sitegfx, render::stealthgfx, render::strays, render::telly, render::vardergfx, ride, scramblers, signals, sim, sim::carry, sim::dumper, sim::graph, sim::moto, sim::moves, sim::parking, sim::people, sim::pickup, sim::pops, sim::quad, sim::rescue, sim::rngs, sim::tractor, sim::trailer, site, stealth, story, story::data, story::director, story::director::bed, story::director::camera, story::director::days, strays
- size 3: app, app::perf, app::photo

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| roads | 1036 | 103 | 2 | 0.02 |
| town | 1942 | 90 | 20 | 0.18 |
| math | 204 | 78 | 0 | 0.0 |
| sim | 1790 | 67 | 29 | 0.3 |
| roads::layout | 1198 | 45 | 7 | 0.13 |
| town::places | 529 | 45 | 41 | 0.48 |
| footing | 539 | 44 | 5 | 0.1 |
| meshgen | 1760 | 41 | 5 | 0.11 |
| world | 1075 | 36 | 10 | 0.22 |
| grid | 25 | 33 | 0 | 0.0 |
| tex | 2634 | 32 | 13 | 0.29 |
| gfx | 525 | 29 | 3 | 0.09 |
| render | 1733 | 25 | 40 | 0.62 |
| feature | 218 | 24 | 27 | 0.53 |
| gesture | 1161 | 20 | 8 | 0.29 |
| town::graph | 512 | 20 | 17 | 0.46 |
| look | 425 | 18 | 1 | 0.05 |
| roads::ground | 2038 | 17 | 5 | 0.23 |
| town::far | 405 | 16 | 13 | 0.45 |
| js | 376 | 15 | 0 | 0.0 |
| jobs | 1627 | 13 | 11 | 0.46 |
| story::director | 1494 | 12 | 14 | 0.54 |
| coats | 236 | 11 | 0 | 0.0 |
| docks | 529 | 10 | 4 | 0.29 |
| face | 692 | 10 | 3 | 0.23 |
| record | 476 | 9 | 3 | 0.25 |
| boxing | 1221 | 8 | 3 | 0.27 |
| crowd | 1057 | 8 | 15 | 0.65 |
| roads::signals | 441 | 8 | 2 | 0.2 |
| roads::sites | 155 | 8 | 1 | 0.11 |
| sim::moves | 1721 | 7 | 8 | 0.53 |
| animals | 1201 | 6 | 8 | 0.57 |
| bus | 166 | 6 | 5 | 0.45 |
| compare | 75 | 6 | 0 | 0.0 |
| models | 408 | 6 | 2 | 0.25 |
| roads::spots | 196 | 6 | 2 | 0.25 |
| sun | 31 | 6 | 0 | 0.0 |
| town::newbuild | 629 | 6 | 4 | 0.4 |
| town::softclocks | 317 | 6 | 3 | 0.33 |
| fight | 2694 | 5 | 11 | 0.69 |
| json | 109 | 5 | 0 | 0.0 |
| plan | 538 | 5 | 1 | 0.17 |
| roads::hill | 370 | 5 | 3 | 0.38 |
| sim::dumper | 157 | 5 | 1 | 0.17 |
| stealth | 1646 | 5 | 11 | 0.69 |
| story::data | 1772 | 5 | 3 | 0.38 |
| strays | 1496 | 5 | 9 | 0.64 |
| terrain | 126 | 5 | 3 | 0.38 |
| varder | 139 | 5 | 3 | 0.38 |
| fx | 822 | 4 | 5 | 0.56 |
| gang | 1203 | 4 | 12 | 0.75 |
| garden | 414 | 4 | 10 | 0.71 |
| ragdoll::fall | 486 | 4 | 2 | 0.33 |
| sim::tractor | 116 | 4 | 1 | 0.2 |
| story | 545 | 4 | 6 | 0.6 |
| town::farm | 1679 | 4 | 6 | 0.6 |
| app | 679 | 3 | 23 | 0.88 |
| beasts | 1244 | 3 | 9 | 0.75 |
| eggs | 168 | 3 | 7 | 0.7 |
| prejudice | 719 | 3 | 7 | 0.7 |
| ragdoll | 256 | 3 | 4 | 0.57 |
| scramblers | 910 | 3 | 13 | 0.81 |
| signals | 58 | 3 | 5 | 0.62 |
| signfont | 366 | 3 | 0 | 0.0 |
| sim::moto | 511 | 3 | 6 | 0.67 |
| sim::quad | 126 | 3 | 1 | 0.25 |
| sim::trailer | 127 | 3 | 3 | 0.5 |
| site | 494 | 3 | 13 | 0.81 |
| tex::hedge | 564 | 3 | 1 | 0.25 |
| tex::newbuild | 606 | 3 | 2 | 0.4 |
| town::furniture | 547 | 3 | 4 | 0.57 |
| town::hedge | 856 | 3 | 6 | 0.67 |
| town::shopfronts | 211 | 3 | 4 | 0.57 |
| town::signs | 399 | 3 | 9 | 0.75 |
| act | 80 | 2 | 1 | 0.33 |
| busker | 133 | 2 | 7 | 0.78 |
| clocks | 252 | 2 | 7 | 0.78 |
| daytime | 135 | 2 | 1 | 0.33 |
| driven | 303 | 2 | 4 | 0.67 |
| eggs::mushroom | 137 | 2 | 4 | 0.67 |
| jobs::labour | 236 | 2 | 4 | 0.67 |
| plant | 219 | 2 | 6 | 0.75 |
| render::animq | 387 | 2 | 3 | 0.6 |
| render::blend | 1194 | 2 | 2 | 0.5 |
| render::eggs | 444 | 2 | 12 | 0.86 |
| render::folk | 311 | 2 | 7 | 0.78 |
| render::motos | 603 | 2 | 6 | 0.75 |
| ride | 511 | 2 | 4 | 0.67 |
| roads::build | 785 | 2 | 1 | 0.33 |
| roads::bus | 136 | 2 | 2 | 0.5 |
| roads::named | 111 | 2 | 1 | 0.33 |
| sim::graph | 645 | 2 | 8 | 0.8 |
| sim::parking | 635 | 2 | 10 | 0.83 |
| sim::pickup | 39 | 2 | 1 | 0.33 |
| tex::allot | 551 | 2 | 1 | 0.33 |
| tex::fronts | 1100 | 2 | 2 | 0.5 |
| tex::garage | 482 | 2 | 2 | 0.5 |
| town::dress | 141 | 2 | 7 | 0.78 |
| town::mushrooms | 67 | 2 | 8 | 0.8 |
| town::newbuild::house | 994 | 2 | 6 | 0.75 |
| town::quarry | 451 | 2 | 7 | 0.78 |
| town::sitepave | 341 | 2 | 4 | 0.67 |
| town::station | 500 | 2 | 6 | 0.75 |
| town::water | 96 | 2 | 2 | 0.5 |
| town::works | 572 | 2 | 3 | 0.6 |
| app::perf | 43 | 1 | 1 | 0.5 |
| app::photo | 128 | 1 | 2 | 0.67 |
| beasts::hooves | 339 | 1 | 2 | 0.67 |
| dev | 139 | 1 | 3 | 0.75 |
| eggs::genie | 393 | 1 | 5 | 0.83 |
| eggs::yardman | 162 | 1 | 6 | 0.86 |
| farmyard | 485 | 1 | 11 | 0.92 |
| gesture::varder | 305 | 1 | 2 | 0.67 |
| radio | 53 | 1 | 5 | 0.83 |
| render::cars | 829 | 1 | 7 | 0.88 |
| render::clocks | 158 | 1 | 5 | 0.83 |
| render::doors | 76 | 1 | 3 | 0.75 |
| render::far | 592 | 1 | 4 | 0.8 |
| render::fightgfx | 201 | 1 | 7 | 0.88 |
| render::moves | 272 | 1 | 7 | 0.88 |
| render::people | 2118 | 1 | 16 | 0.94 |
| render::signals | 160 | 1 | 4 | 0.8 |
| render::sitegfx | 30 | 1 | 2 | 0.67 |
| render::stealthgfx | 101 | 1 | 3 | 0.75 |
| render::strays | 96 | 1 | 5 | 0.83 |
| render::telly | 212 | 1 | 5 | 0.83 |
| render::vardergfx | 321 | 1 | 3 | 0.75 |
| roads::ground::meet | 257 | 1 | 1 | 0.5 |
| roads::patterns | 875 | 1 | 5 | 0.83 |
| sim::carry | 1036 | 1 | 5 | 0.83 |
| sim::people | 1354 | 1 | 7 | 0.88 |
| sim::pops | 365 | 1 | 2 | 0.67 |
| sim::rescue | 68 | 1 | 2 | 0.67 |
| sim::rngs | 85 | 1 | 2 | 0.67 |
| story::check | 1117 | 1 | 5 | 0.83 |
| story::director::act | 619 | 1 | 8 | 0.89 |
| story::director::bed | 487 | 1 | 6 | 0.86 |
| story::director::camera | 564 | 1 | 6 | 0.86 |
| story::director::cut | 637 | 1 | 7 | 0.88 |
| story::director::days | 882 | 1 | 2 | 0.67 |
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
| town::graph::edges | 805 | 1 | 4 | 0.8 |
| town::graph::lxing | 295 | 1 | 3 | 0.75 |
| town::graph::nodes | 448 | 1 | 1 | 0.5 |
| town::layers | 212 | 1 | 3 | 0.75 |
| town::newbuild::yard | 750 | 1 | 7 | 0.88 |
| town::places::allot | 1545 | 1 | 7 | 0.88 |
| town::places::busstation | 159 | 1 | 5 | 0.83 |
| town::places::camp | 27 | 1 | 4 | 0.8 |
| town::places::cemetery | 120 | 1 | 4 | 0.8 |
| town::places::chippy | 17 | 1 | 3 | 0.75 |
| town::places::church | 129 | 1 | 4 | 0.8 |
| town::places::clocks | 20 | 1 | 5 | 0.83 |
| town::places::coursing | 41 | 1 | 6 | 0.86 |
| town::places::enginehouse | 116 | 1 | 3 | 0.75 |
| town::places::fair | 183 | 1 | 6 | 0.86 |
| town::places::farm | 30 | 1 | 5 | 0.83 |
| town::places::field | 178 | 1 | 3 | 0.75 |
| town::places::folly | 187 | 1 | 5 | 0.83 |
| town::places::football | 18 | 1 | 4 | 0.8 |
| town::places::gasworks | 24 | 1 | 6 | 0.86 |
| town::places::gate | 71 | 1 | 5 | 0.83 |
| town::places::green | 16 | 1 | 3 | 0.75 |
| town::places::harbour | 26 | 1 | 4 | 0.8 |
| town::places::hide | 40 | 1 | 6 | 0.86 |
| town::places::horses | 18 | 1 | 3 | 0.75 |
| town::places::kind | 162 | 1 | 5 | 0.83 |
| town::places::market | 180 | 1 | 5 | 0.83 |
| town::places::mast | 99 | 1 | 3 | 0.75 |
| town::places::newbuild | 49 | 1 | 5 | 0.83 |
| town::places::phonebox | 51 | 1 | 6 | 0.86 |
| town::places::pier | 981 | 1 | 7 | 0.88 |
| town::places::postoffice | 25 | 1 | 3 | 0.75 |
| town::places::power | 46 | 1 | 6 | 0.86 |
| town::places::prison | 37 | 1 | 5 | 0.83 |
| town::places::school | 161 | 1 | 4 | 0.8 |
| town::places::scrapyard | 410 | 1 | 5 | 0.83 |
| town::places::shops | 85 | 1 | 5 | 0.83 |
| town::places::spire | 694 | 1 | 9 | 0.9 |
| town::places::station | 33 | 1 | 5 | 0.83 |
| town::places::supermarket | 15 | 1 | 4 | 0.8 |
| town::places::trig | 122 | 1 | 4 | 0.8 |
| town::places::viaduct | 58 | 1 | 7 | 0.88 |
| town::places::warehouse | 24 | 1 | 3 | 0.75 |
| town::plant | 191 | 1 | 3 | 0.75 |
| town::pubs | 404 | 1 | 5 | 0.83 |
| town::rock | 612 | 1 | 7 | 0.88 |
| town::stadium | 773 | 1 | 7 | 0.88 |
| town::superstore | 351 | 1 | 3 | 0.75 |
| weather | 110 | 1 | 2 | 0.67 |
| (lib) | 63 | 0 | 0 | 0.0 |
| (map) | 26 | 0 | 0 | 0.0 |
| app::commands | 691 | 0 | 13 | 1.0 |
| gfx::mirror | 90 | 0 | 2 | 1.0 |
| jobs::catalog | 1047 | 0 | 4 | 1.0 |
| jobs::run | 738 | 0 | 3 | 1.0 |
| render::farmgfx | 171 | 0 | 6 | 1.0 |
| render::lights | 43 | 0 | 1 | 1.0 |
| render::traps | 432 | 0 | 7 | 1.0 |
| roads::picture | 516 | 0 | 6 | 1.0 |
| sim::camera | 466 | 0 | 5 | 1.0 |
| sim::cars | 1347 | 0 | 14 | 1.0 |
| sim::hazards | 726 | 0 | 5 | 1.0 |
| sim::lip_tests | 172 | 0 | 3 | 1.0 |
| sim::moto::mount | 434 | 0 | 1 | 1.0 |
| sim::police | 339 | 0 | 2 | 1.0 |
| sim::traffic_tests | 324 | 0 | 4 | 1.0 |
| sim::way | 200 | 0 | 2 | 1.0 |
| story::director::dip | 195 | 0 | 1 | 1.0 |
| story::director::jump | 542 | 0 | 6 | 1.0 |
| story::director::sight | 586 | 0 | 6 | 1.0 |
| story::director::stage | 913 | 0 | 8 | 1.0 |
| town::docks | 585 | 0 | 4 | 1.0 |
| town::graph::areas | 107 | 0 | 4 | 1.0 |
| town::graph::bridges | 433 | 0 | 2 | 1.0 |
| town::graph::fields | 494 | 0 | 3 | 1.0 |
| town::graph::paths | 140 | 0 | 1 | 1.0 |
| town::graph::plots | 229 | 0 | 2 | 1.0 |
| town::graph::rails | 112 | 0 | 2 | 1.0 |
| town::graph::shore | 185 | 0 | 4 | 1.0 |
| town::graph::sites | 74 | 0 | 1 | 1.0 |
| town::graph::terrain | 516 | 0 | 4 | 1.0 |
| town::graph::viaducts | 149 | 0 | 2 | 1.0 |
| town::newbuild::spots | 208 | 0 | 1 | 1.0 |
| town::places::kit | 165 | 0 | 6 | 1.0 |
| town::places::pub | 29 | 0 | 5 | 1.0 |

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

Top-level items: 373 pub, 884 private/pub(crate) (30% pub). Methods/assoc: 1072 pub, 3647 private (23% pub).
pub items (incl. methods) never named in any other file: 133.
Struct fields in core: 3179; pub: 432 in 89 structs with pub fields (14%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| js | 19 | 0 | 1 | 78 | 4 | 0 |
| roads | 18 | 2 | 1 | 63 | 11 | 3 |
| meshgen | 16 | 3 | 29 | 53 | 24 | 8 |
| tex | 19 | 50 | 8 | 35 | 122 | 7 |
| roads::ground | 8 | 1 | 14 | 39 | 55 | 5 |
| gesture | 8 | 9 | 7 | 37 | 23 | 2 |
| world | 15 | 1 | 1 | 30 | 21 | 6 |
| story::data | 24 | 9 | 3 | 20 | 33 | 2 |
| docks | 9 | 9 | 1 | 33 | 8 | 0 |
| gfx | 14 | 0 | 0 | 22 | 3 | 2 |
| look | 7 | 0 | 1 | 28 | 8 | 5 |
| coats | 14 | 0 | 0 | 17 | 5 | 12 |
| varder | 13 | 0 | 2 | 17 | 1 | 0 |
| models | 6 | 0 | 2 | 22 | 2 | 0 |
| plan | 8 | 0 | 1 | 19 | 10 | 3 |
| roads::signals | 8 | 3 | 6 | 18 | 18 | 0 |
| face | 4 | 0 | 14 | 20 | 10 | 1 |
| sim::cars | 4 | 1 | 4 | 20 | 29 | 0 |
| story::director | 3 | 2 | 6 | 20 | 34 | 0 |
| math | 3 | 0 | 0 | 20 | 0 | 0 |
| boxing | 5 | 3 | 2 | 17 | 17 | 1 |
| sim::people | 8 | 1 | 0 | 12 | 30 | 0 |
| roads::layout | 10 | 1 | 1 | 10 | 28 | 0 |
| fight | 3 | 3 | 2 | 16 | 75 | 6 |
| ragdoll::fall | 3 | 0 | 1 | 15 | 12 | 1 |
| sim::moves | 2 | 12 | 4 | 16 | 39 | 1 |
| jobs | 4 | 8 | 2 | 12 | 51 | 5 |
| gang | 2 | 2 | 3 | 13 | 41 | 3 |
| stealth | 5 | 8 | 0 | 10 | 61 | 4 |
| footing | 6 | 0 | 9 | 9 | 25 | 0 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| jobs::catalog | 6 | 3 | 1 | 8 | 44 | 0 |
| roads::build | 2 | 0 | 3 | 12 | 15 | 0 |
| record | 4 | 1 | 0 | 9 | 17 | 4 |
| scramblers | 6 | 3 | 3 | 7 | 30 | 7 |
| sim::trailer | 2 | 0 | 1 | 11 | 2 | 0 |
| roads::hill | 3 | 0 | 0 | 10 | 7 | 1 |
| animals | 4 | 2 | 3 | 8 | 28 | 0 |
| fx | 2 | 0 | 5 | 10 | 26 | 0 |
| strays | 7 | 1 | 7 | 5 | 60 | 5 |
| town::newbuild::spots | 1 | 0 | 0 | 10 | 10 | 0 |
| prejudice | 3 | 2 | 2 | 7 | 22 | 4 |
| sim::moto | 0 | 1 | 6 | 10 | 7 | 5 |
| story::gen | 0 | 0 | 0 | 10 | 9 | 8 |
| crowd | 5 | 3 | 2 | 4 | 22 | 1 |
| daytime | 1 | 0 | 0 | 8 | 1 | 3 |
| ragdoll | 2 | 7 | 2 | 7 | 3 | 0 |
| sim::dumper | 2 | 0 | 1 | 7 | 6 | 2 |
| story::mouth | 0 | 0 | 2 | 9 | 10 | 0 |
| town::pubs | 3 | 0 | 0 | 6 | 13 | 0 |
| sim | 3 | 1 | 0 | 5 | 19 | 0 |
| sim::carry | 2 | 2 | 1 | 6 | 42 | 2 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| town::softclocks | 3 | 1 | 1 | 5 | 13 | 0 |
| act | 0 | 0 | 0 | 7 | 0 | 2 |
| app | 1 | 0 | 0 | 6 | 16 | 1 |
| story::check | 2 | 0 | 1 | 5 | 33 | 4 |
| roads::picture | 1 | 0 | 2 | 6 | 11 | 0 |
| signfont | 1 | 0 | 6 | 6 | 13 | 0 |
| town::far | 2 | 0 | 1 | 5 | 8 | 0 |
| sim::tractor | 1 | 0 | 1 | 5 | 5 | 0 |
| town | 2 | 1 | 5 | 4 | 121 | 2 |
| driven | 1 | 0 | 0 | 4 | 5 | 0 |
| jobs::run | 0 | 1 | 0 | 5 | 19 | 0 |
| sim::hazards | 3 | 3 | 1 | 2 | 14 | 0 |
| sim::quad | 1 | 0 | 2 | 4 | 4 | 0 |
| weather | 1 | 0 | 2 | 4 | 1 | 0 |
| grid | 0 | 0 | 0 | 5 | 0 | 0 |
| roads::bus | 2 | 0 | 2 | 3 | 3 | 2 |
| town::graph::fields | 1 | 1 | 0 | 4 | 19 | 0 |
| town::signs | 0 | 0 | 4 | 5 | 10 | 0 |
| bus | 0 | 0 | 0 | 4 | 3 | 0 |
| sim::pickup | 2 | 0 | 0 | 2 | 1 | 0 |
| gfx::mirror | 2 | 0 | 0 | 2 | 0 | 1 |
| roads::named | 1 | 0 | 0 | 3 | 1 | 0 |
| town::places::pier | 0 | 1 | 3 | 4 | 26 | 0 |
| render | 1 | 2 | 1 | 2 | 36 | 0 |
| ride | 2 | 0 | 0 | 1 | 16 | 0 |
| sim::moto::mount | 1 | 0 | 0 | 2 | 16 | 0 |
| sim::police | 2 | 1 | 0 | 1 | 6 | 0 |
| story::director::cut | 0 | 2 | 0 | 3 | 16 | 0 |
| story::director::jump | 0 | 1 | 0 | 3 | 11 | 0 |
| terrain | 0 | 0 | 0 | 3 | 6 | 0 |
| town::farm | 2 | 2 | 10 | 1 | 59 | 0 |
| town::graph::edges | 0 | 1 | 1 | 3 | 39 | 1 |
| eggs | 2 | 1 | 0 | 0 | 10 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 8 | 0 |
| render::stealthgfx | 0 | 1 | 0 | 2 | 3 | 0 |
| sun | 0 | 0 | 0 | 2 | 2 | 0 |
| town::furniture | 1 | 0 | 5 | 1 | 21 | 0 |
| town::graph | 0 | 1 | 4 | 2 | 14 | 0 |
| town::plant | 1 | 0 | 1 | 1 | 11 | 0 |
| app::commands | 0 | 0 | 0 | 1 | 18 | 0 |
| beasts | 0 | 13 | 13 | 1 | 33 | 0 |
| sim::camera | 1 | 1 | 8 | 0 | 12 | 0 |
| sim::parking | 0 | 4 | 2 | 1 | 32 | 1 |
| sim::rescue | 1 | 0 | 0 | 0 | 2 | 0 |
| sim::way | 0 | 0 | 0 | 1 | 3 | 0 |
| site | 1 | 1 | 6 | 0 | 33 | 0 |
| story | 0 | 1 | 0 | 1 | 14 | 0 |
| story::director::camera | 0 | 2 | 0 | 1 | 26 | 0 |
| story::director::stage | 0 | 2 | 0 | 1 | 26 | 0 |
| roads::sites | 0 | 3 | 1 | 1 | 7 | 0 |
| tex::dial | 0 | 0 | 3 | 1 | 7 | 0 |
| town::graph::sites | 0 | 0 | 1 | 1 | 5 | 0 |
| town::graph::terrain | 0 | 1 | 1 | 1 | 16 | 0 |
| town::mushrooms | 0 | 0 | 0 | 1 | 2 | 0 |
| town::places::market | 0 | 0 | 0 | 1 | 5 | 0 |
| town::station | 0 | 0 | 2 | 1 | 25 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| app::perf | 0 | 1 | 1 | 0 | 4 | 0 |
| app::photo | 0 | 1 | 1 | 0 | 1 | 0 |
| beasts::hooves | 0 | 4 | 6 | 0 | 10 | 0 |
| busker | 0 | 1 | 0 | 0 | 11 | 0 |
| clocks | 0 | 1 | 0 | 0 | 16 | 0 |
| compare | 0 | 1 | 1 | 0 | 5 | 0 |
| dev | 0 | 1 | 0 | 0 | 8 | 0 |
| eggs::genie | 0 | 2 | 0 | 0 | 16 | 0 |
| eggs::mushroom | 0 | 2 | 0 | 0 | 12 | 0 |
| eggs::yardman | 0 | 2 | 2 | 0 | 6 | 0 |
| farmyard | 0 | 1 | 4 | 0 | 29 | 0 |
| feature | 0 | 4 | 0 | 0 | 27 | 0 |
| garden | 0 | 4 | 1 | 0 | 23 | 0 |
| gesture::varder | 0 | 1 | 7 | 0 | 12 | 0 |
| jobs::labour | 0 | 0 | 0 | 0 | 7 | 0 |
| json | 0 | 1 | 0 | 0 | 8 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| plant | 0 | 1 | 1 | 0 | 15 | 0 |
| radio | 0 | 1 | 0 | 0 | 4 | 0 |
| render::animq | 0 | 0 | 2 | 0 | 9 | 0 |
| render::blend | 0 | 12 | 4 | 0 | 55 | 0 |
| render::cars | 0 | 5 | 2 | 0 | 24 | 0 |
| render::clocks | 0 | 1 | 1 | 0 | 11 | 0 |
| render::doors | 0 | 1 | 1 | 0 | 6 | 0 |
| render::eggs | 0 | 1 | 5 | 0 | 21 | 0 |
| render::far | 0 | 3 | 0 | 0 | 33 | 0 |
| render::farmgfx | 0 | 0 | 1 | 0 | 10 | 0 |
| render::folk | 0 | 3 | 5 | 0 | 15 | 0 |
| render::lights | 0 | 0 | 0 | 0 | 4 | 0 |
| render::motos | 0 | 4 | 4 | 0 | 20 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| render::people | 0 | 11 | 10 | 0 | 73 | 0 |
| render::signals | 0 | 1 | 1 | 0 | 6 | 0 |
| render::sitegfx | 0 | 1 | 0 | 0 | 1 | 0 |
| render::strays | 0 | 1 | 1 | 0 | 6 | 0 |
| render::telly | 0 | 1 | 2 | 0 | 9 | 0 |
| render::traps | 0 | 3 | 2 | 0 | 10 | 0 |
| render::vardergfx | 0 | 1 | 6 | 0 | 8 | 0 |
| signals | 0 | 1 | 0 | 0 | 6 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 21 | 0 |
| sim::lip_tests | 0 | 0 | 1 | 0 | 3 | 0 |
| sim::pops | 0 | 1 | 1 | 0 | 7 | 0 |
| sim::rngs | 0 | 1 | 0 | 0 | 3 | 0 |
| sim::traffic_tests | 0 | 3 | 2 | 0 | 6 | 0 |
| story::director::act | 0 | 1 | 1 | 0 | 18 | 0 |
| story::director::bed | 0 | 2 | 5 | 0 | 20 | 0 |
| story::director::days | 0 | 4 | 3 | 0 | 34 | 0 |
| story::director::dip | 0 | 1 | 2 | 0 | 11 | 0 |
| story::director::sight | 0 | 2 | 0 | 0 | 26 | 0 |
| (map) | 0 | 0 | 0 | 0 | 0 | 0 |
| roads::ground::meet | 0 | 0 | 0 | 0 | 10 | 0 |
| tex::allot | 0 | 21 | 3 | 0 | 27 | 0 |
| tex::decals | 0 | 3 | 6 | 0 | 20 | 0 |
| tex::fronts | 0 | 0 | 1 | 0 | 41 | 0 |
| tex::garage | 0 | 2 | 3 | 0 | 23 | 0 |
| tex::hedge | 0 | 18 | 5 | 0 | 24 | 0 |
| tex::limestone | 0 | 0 | 0 | 0 | 6 | 0 |
| tex::newbuild | 0 | 19 | 4 | 0 | 29 | 0 |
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
| town::graph::bridges | 0 | 0 | 2 | 0 | 4 | 0 |
| town::graph::lxing | 0 | 0 | 7 | 0 | 9 | 0 |
| town::graph::nodes | 0 | 0 | 1 | 0 | 14 | 0 |
| town::graph::paths | 0 | 0 | 0 | 0 | 9 | 0 |
| town::graph::plots | 0 | 2 | 0 | 0 | 10 | 0 |
| town::graph::rails | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::shore | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::viaducts | 0 | 1 | 0 | 0 | 3 | 0 |
| town::hedge | 0 | 2 | 3 | 0 | 29 | 0 |
| town::layers | 0 | 7 | 1 | 0 | 10 | 0 |
| town::newbuild | 0 | 10 | 2 | 0 | 37 | 0 |
| town::newbuild::house | 0 | 3 | 12 | 0 | 46 | 0 |
| town::newbuild::yard | 0 | 0 | 5 | 0 | 29 | 0 |
| town::places | 0 | 0 | 0 | 0 | 19 | 0 |
| town::places::allot | 0 | 5 | 2 | 0 | 46 | 0 |
| town::places::busstation | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::camp | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::cemetery | 0 | 0 | 0 | 0 | 4 | 0 |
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
| roads::Net | 13 | 5 | 4 | 237 | 0 | 43 | 0 |
| roads::Edge | 14 | 12 | 10 | 154 | 1 | 25 | 1 |
| world::Cell | 12 | 12 | 7 | 130 | 115 | 45 | 42 |
| meshgen::Geo | 4 | 4 | 3 | 76 | 67 | 17 | 17 |
| roads::layout::Layout | 10 | 4 | 1 | 69 | 0 | 28 | 0 |
| meshgen::Vertex | 4 | 4 | 1 | 43 | 20 | 12 | 7 |
| meshgen::Model | 4 | 3 | 2 | 35 | 0 | 14 | 0 |
| world::Collider | 6 | 6 | 2 | 34 | 0 | 4 | 0 |
| roads::Plot | 11 | 9 | 8 | 26 | 0 | 9 | 0 |
| world::Obb | 8 | 8 | 4 | 26 | 0 | 1 | 0 |
| town::far::FarCell | 6 | 6 | 2 | 25 | 21 | 13 | 12 |
| roads::signals::Approach | 8 | 7 | 2 | 16 | 0 | 3 | 0 |
| tex::TexOut | 8 | 8 | 4 | 16 | 6 | 7 | 5 |
| meshgen::CarInfo | 14 | 14 | 7 | 15 | 0 | 4 | 0 |
| world::HorseSpot | 9 | 9 | 7 | 14 | 0 | 3 | 0 |
| gfx::Scene | 7 | 3 | 1 | 13 | 9 | 7 | 5 |
| roads::hill::Crag | 8 | 8 | 0 | 12 | 0 | 2 | 0 |
| roads::layout::District | 6 | 3 | 2 | 12 | 0 | 11 | 0 |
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

Total external field refs (unique names): 1035; external writes: 254
- `app::App` most-touched fields: time_scale (2 refs/1 w/2 files), gfx (2 refs/2 w/2 files), keys (0 refs/0 w/0 files), pressed (0 refs/0 w/0 files)
- `world::World` most-touched fields: new_geo (3 refs/1 w/2 files), fresh (1 refs/1 w/1 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- coats (12): CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, coloured, FACE, LEG, describe
- story::gen (8): TAKE_EXT, take_file, voice_script, actor_scripts, manifest, scenario, outputs, status_lines
- meshgen (8): Influence, cuboid_rep, Hwm, parse_hwm, parse_hwm_file, CarInfo, synthetic_hwm3, shipped_skinned
- scramblers (7): RECS, Dump, DUMPS, Lad, LADS, Rec, recs
- tex (7): SurfaceTraits, T_HORSE, T_SHEEP, TEXTURES, photo_png, sun_dir, fingerprint
- fight (6): Venue, watchers, fight_json, boxing_snapshot, box_command, v3z
- world (6): MAX_I, LANE, HEADROOM, TileSource, solids_at, solid_at
- jobs (5): reset_progress, job_approach, grant, jobs_json, jobs_snapshot
- sim::moto (5): LEAN_MAX, WHEELIE_MAX, STAND_LEAN, LOCK_MAX, SOFT_MOTO
- strays (5): COAT_BRINDLE, COAT_GREY, Haunt, haunts, Pack
- look (5): FOLK_BIT, Person, TOWN, BOBBIES, ARMED
- roads::ground (5): BeckSpan, beck_span_half, beck_depth, span_y, FAR_SQUARE
- prejudice (4): Search, prej_json, prej_snapshot, prej_command
- record (4): MIN_PAGES, hurt_total, killed_total, demo
- stealth (4): Aware, stealth_json, stealth_snapshot, stealth_command
- story::check (4): Needed, errors_in, take_timing, take_lengths
- daytime (3): MINUTES_PER_HOUR, SPEEDS, hours_per_sec
- gang (3): gang_json, gang_snapshot, gang_command
- plan (3): takes_block, Landmark, cells_outside
- roads (3): chaikin, junction_rim_where, FAR_ROAD
- act (2): KNOT_Y, REST_END
- gesture (2): STRUM_BPM, TAB_LEN
- sim::carry (2): gear_overlap, gear_gap
- sim::dumper (2): TIP_UP, TIP_DOWN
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

Top-level items `pub`: 373 of 1257 (30%; target 55%). `pub` items named nowhere outside their file: 133 (target 40). A target is missed.

`pub` top-level items no client names (330): they are `pub` only for other core modules, or as the type of a `pub` field or result a client reaches.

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
- core/src/sim/people.rs (8): BoardStage, Board, How, Mount, BoardView, HKind, Human, Player
- core/src/strays.rs (7): COAT_TERRIER, COAT_GREY, Haunt, Act, Stray, Pack, Strays
- map/src/look.rs (7): Look, CastId, FolkId, Person, CLUB_SHIRT, AWAY_SHIRT, ARMED
- map/src/plan.rs (7): District, J0, W, H, Use, Landmark, Plan
- map/src/roads/ground.rs (7): Deck, BECK_PARAPET, BECK_PARAPET_H, BeckSpan, PARAPET_H, Flow, Body
- map/src/roads/signals.rs (7): Aspect, LX_RED_X, LX_AMBER_Y, Crossing, Approach, Phase, Closings
- core/src/scramblers.rs (6): Dump, Lad, Say, Rec, Mode, Scram
- map/src/models.rs (6): KNEE, SHOULDER_Y, SHOULDER_X, ELBOW, tab_geo, lighter_geo
- core/src/boxing.rs (5): Move, Hit, Style, Fighter, BoxPose
- core/src/crowd.rs (5): Act, Kit, Spot, Crowd, Stay
- core/src/jobs/catalog.rs (5): JobKind, Mode, Act, Stage, Board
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
- core/src/sim/dumper.rs (2): ACC, TIP_DOWN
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
- core/src/sim/moto/mount.rs (1): Way
- core/src/sim/police.rs (1): StoryHold
- core/src/sim/quad.rs (1): ACC
- core/src/sim/rescue.rs (1): Rescues
- core/src/sim/tractor.rs (1): ACC
- core/src/site.rs (1): DogView
- core/src/weather.rs (1): Cap
- map/src/gfx/mirror.rs (1): Mirrored
- map/src/roads/build.rs (1): Ctx
- map/src/roads/named.rs (1): Spot
- map/src/roads/spots.rs (1): Spot
- map/src/town/furniture.rs (1): SIGNAL_LENS_OUT
- map/src/town/graph/fields.rs (1): GRAZE_HARD
- map/src/town/newbuild/spots.rs (1): SiteSpot
- map/src/town/plant.rs (1): DumperSpot

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 377 | 30 | 3 | 8 | 1 | 370 |  |
| App | 17 | 1 | 2 | 5 | 1 | 13 |  |
| Render | 17 | 1 | 6 | 6 | 4 | 9 | mouths, player_blends; apply_fx, sync_effects; far_made, set_far_reach |
| Director | 34 | 1 | 5 | 13 | 1 | 22 |  |
| Gen | 91 | 4 | 2 | 6 | 2 | 85 | sign, sign_face |
| World | 20 | 1 | 2 | 8 | 2 | 12 | solids_at, solids_near |
| Net | 42 | 2 | 2 | 10 | 4 | 28 | door, kerb, out, pave; turn, turn_back; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

fight.rs (49), strays.rs (40), stealth.rs (24), jobs.rs (23), gang.rs (20), jobs/run.rs (19), sim/people.rs (19), sim.rs (18), sim/cars.rs (17), animals.rs (16), sim/moves.rs (16), prejudice.rs (14), scramblers.rs (14), sim/carry.rs (13), sim/hazards.rs (13), ride.rs (11), sim/graph.rs (10), driven.rs (7), sim/parking.rs (6), sim/police.rs (6), crowd.rs (5), bus.rs (3), sim/moto/mount.rs (3), sim/pops.rs (3), jobs/labour.rs (2), sim/camera.rs (2), garden.rs (1), sim/rescue.rs (1), sim/rngs.rs (1), sim/way.rs (1)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| fight.rs | 83 | 11 | 1 | 9 | 87% |  |
| tex.rs | 129 | 43 | 4 | 37 | 54% | baked_entry, cuts, fingerprint / before, id, same / dist, seams, seams_in |
| render/people.rs | 49 | 8 | 2 | 4 | 76% | seat_fade, seat_pose, seat_pose_w |
| roads/ground.rs | 67 | 9 | 1 | 8 | 88% |  |
| town.rs | 99 | 10 | 1 | 9 | 91% |  |
| render.rs | 29 | 9 | 2 | 4 | 55% | model_part_surfs, sync_props, sync_rope |
| sim.rs | 18 | 5 | 1 | 3 | 72% |  |
| meshgen.rs | 64 | 23 | 4 | 18 | 22% | file, hwm_tangents, mend_normals / col, glass, gloss / car_file, car_info, car_models |
| town/farm.rs | 51 | 11 | 1 | 10 | 80% |  |
| story/data.rs | 44 | 23 | 2 | 15 | 23% | name, parse_cast, parse_music |
| sim/moves.rs | 36 | 19 | 4 | 14 | 19% | default, foot, foot_afresh / foot_vertical, footing, land / foot_slide, keep_out_of_cars, over_car |
| jobs.rs | 48 | 11 | 4 | 6 | 58% | close_board, hint_due, lost / board_put, board_spawn, default / banner, clocks, fresh_start |
| stealth.rs | 60 | 10 | 1 | 8 | 83% |  |
| story/director.rs | 51 | 15 | 1 | 14 | 73% |  |
| beasts.rs | 23 | 6 | 1 | 5 | 78% |  |
| strays.rs | 57 | 8 | 1 | 7 | 88% |  |
| gesture.rs | 30 | 24 | 1 | 21 | 17% |  |
| sim/cars.rs | 42 | 12 | 2 | 9 | 67% | door_local, passenger_local, seat_local |
| animals.rs | 28 | 7 | 1 | 6 | 79% |  |
| sim/people.rs | 35 | 8 | 2 | 6 | 74% | drives, seated, steers |
| story/check.rs | 37 | 13 | 1 | 8 | 57% |  |
| gang.rs | 51 | 7 | 1 | 5 | 86% |  |
| tex/fronts.rs | 38 | 25 | 2 | 23 | 29% | bookies_b, bookies_c, frosted |
| roads/layout.rs | 33 | 12 | 2 | 8 | 52% | parse, pt, site_half |
| town/places/allot.rs | 36 | 19 | 2 | 17 | 42% | brassicas, rhubarb, rod |
| boxing.rs | 25 | 6 | 1 | 4 | 76% |  |
| crowd.rs | 20 | 9 | 2 | 7 | 45% | ground_spots, out, pub_spots |
| render/blend.rs | 40 | 4 | 1 | 3 | 92% |  |
| sim/carry.rs | 37 | 7 | 1 | 6 | 84% |  |
| town/newbuild/house.rs | 39 | 17 | 4 | 13 | 33% | far, garden, lit / bay_x, gx1, ladder_x / footings, materials, wall_strips |
| world.rs | 41 | 16 | 3 | 12 | 51% | default, front_range, new / district, district_name, layout_name |
| jobs/catalog.rs | 49 | 22 | 4 | 17 | 39% | cur, estimate, margin / area_name, job_moor, moor_walk / board_kinds, boards, boards_in |
| story/director/stage.rs | 25 | 9 | 1 | 8 | 68% |  |
| story/director/days.rs | 25 | 12 | 2 | 9 | 36% | day_hint, day_text, days_snapshot |
| roads.rs | 77 | 11 | 1 | 9 | 86% |  |
| scramblers.rs | 26 | 14 | 2 | 12 | 42% | dist_to, moto_snapshot, snapshot |
| town/newbuild/yard.rs | 24 | 7 | 1 | 6 | 75% |  |
| town/hedge.rs | 24 | 9 | 1 | 8 | 67% |  |
| render/cars.rs | 20 | 8 | 2 | 5 | 35% | brick_stacks, build_car, car_surf |
| town/stadium.rs | 24 | 9 | 2 | 7 | 54% | ends, on_land, turnstile_block |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| town/graph/edges.rs | 39 | 18 | 4 | 14 | 26% | end_sec, knot_in, knot_sec / end_kerb, end_pave, head_kerb / bus_stops, give_way_lines, stripe |
| fx.rs | 28 | 15 | 1 | 11 | 39% |  |
| roads/build.rs | 21 | 9 | 2 | 6 | 43% | junctions, new, seg_grid |
| town/places/pier.rs | 19 | 7 | 2 | 5 | 37% | bench, bin, hut |
| app.rs | 18 | 9 | 1 | 8 | 56% |  |
| jobs/run.rs | 23 | 10 | 1 | 9 | 61% |  |
| story/gen.rs | 18 | 10 | 1 | 7 | 39% |  |
| sim/graph.rs | 21 | 3 | 1 | 2 | 90% |  |
| sim/parking.rs | 26 | 9 | 2 | 6 | 58% | before_lens, kept_clear, seg_d |
| app/commands.rs | 18 | 11 | 2 | 9 | 33% | goto, goto_place, sign_stand |
| face.rs | 18 | 9 | 1 | 6 | 44% |  |
| render/motos.rs | 18 | 7 | 3 | 4 | 44% | build_moto, stand_at, stand_rot / down_lift, moto_frame, moto_points |
| story/director/act.rs | 15 | 2 | 1 | 1 | 93% |  |
| prejudice.rs | 24 | 7 | 1 | 6 | 75% |  |
| story/director/cut.rs | 17 | 4 | 1 | 3 | 82% |  |
| town/docks.rs | 17 | 12 | 1 | 9 | 24% |  |
| render/far.rs | 20 | 12 | 1 | 9 | 35% |  |
| tex/hedge.rs | 18 | 13 | 1 | 10 | 22% |  |
| town/newbuild.rs | 23 | 6 | 1 | 5 | 78% |  |
| town/works.rs | 15 | 5 | 1 | 4 | 73% |  |
| story/director/camera.rs | 16 | 11 | 2 | 9 | 25% | back_begin, back_tick, hand_back |
| tex/newbuild.rs | 19 | 13 | 1 | 12 | 37% |  |
| story/director/sight.rs | 24 | 4 | 2 | 2 | 71% | clear, leave_behind, left_at |
| town/rock.rs | 22 | 5 | 1 | 3 | 77% |  |
| town/furniture.rs | 18 | 5 | 1 | 3 | 72% |  |
| tex/allot.rs | 23 | 22 | 0 | 21 | 9% |  |
| town/station.rs | 19 | 9 | 1 | 8 | 58% |  |
| footing.rs | 17 | 11 | 2 | 9 | 29% | new, normal, road |
| ragdoll/fall.rs | 24 | 4 | 1 | 2 | 83% |  |
| town/graph/fields.rs | 18 | 8 | 1 | 6 | 56% |  |
| site.rs | 25 | 13 | 2 | 10 | 36% | fittings, made, made_at |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| tex/garage.rs | 17 | 10 | 1 | 8 | 41% |  |
| farmyard.rs | 23 | 8 | 1 | 6 | 65% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15640, land, moor |
| town/quarry.rs | 17 | 5 | 1 | 4 | 76% |  |
| roads/picture.rs | 16 | 7 | 1 | 6 | 62% |  |
| gfx.rs | 22 | 11 | 1 | 9 | 50% |  |
| record.rs | 21 | 10 | 1 | 8 | 52% |  |
| models.rs | 18 | 15 | 1 | 13 | 17% |  |
| garden.rs | 17 | 8 | 2 | 5 | 41% | goals_of, telly, wander |
| town/places.rs | 16 | 9 | 2 | 6 | 31% | gbox_lines, gline, scenery |
| roads/signals.rs | 25 | 10 | 3 | 5 | 36% | close, open, phase#15857 / barrier_back, reach, sin |
| js.rs | 40 | 40 | 0 | 40 | 2% |  |
| look.rs | 23 | 19 | 1 | 18 | 22% |  |
| roads/hill.rs | 16 | 3 | 1 | 2 | 88% |  |
| town/sitepave.rs | 15 | 3 | 1 | 2 | 87% |  |
| feature.rs | 17 | 12 | 2 | 9 | 18% | director, split, story |
| math.rs | 20 | 13 | 2 | 10 | 25% | hash, keyed, named |

### Who touches `Sim`'s fields (files other than Sim's own; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| fight.rs | 16 | 456 | 118 | boxing:207, player:96, humans:79, fx:23, world:12, rngs:8, cam:7, cars:4 |
| stealth.rs | 10 | 269 | 94 | stealth:125, player:60, fx:22, boxing:15, world:12, time:12, humans:12, cars:5 |
| gang.rs | 17 | 204 | 45 | gang:78, cars:32, player:28, boxing:16, humans:15, world:8, fx:6, rngs:4 |
| scramblers.rs | 10 | 178 | 41 | scram:61, cars:51, player:41, cam:8, world:5, humans:4, story:4, hour:2 |
| jobs.rs | 12 | 155 | 67 | jobs:91, player:29, cars:16, fx:6, cam:4, discovered:3, world:1, pickups:1 |
| prejudice.rs | 11 | 152 | 60 | prej:61, player:27, humans:19, fx:15, boxing:9, cars:7, heat:6, world:5 |
| jobs/run.rs | 12 | 135 | 51 | jobs:36, player:35, cars:30, fx:12, props:6, world:4, pickups:4, heat:3 |
| story/director/stage.rs | 13 | 121 | 41 | player:51, jobs:19, cars:14, boxing:12, humans:9, keep_clear:4, story:3, fx:3 |
| animals.rs | 16 | 114 | 29 | player:26, horses:26, sheep:19, courses:7, cars:6, cam:6, world:5, trap_max:4 |
| app/commands.rs | 9 | 107 | 50 | player:65, cars:13, cam:12, humans:9, sheep:3, courses:2, world:1, heat:1 |
| strays.rs | 13 | 92 | 11 | player:32, strays:26, world:13, cars:6, cam:6, keep_clear:2, humans:1, props:1 |
| app.rs | 23 | 86 | 15 | cam:17, player:14, cars:10, heat:7, heli:6, humans:3, jobs:3, pops:3 |
| story/director.rs | 12 | 78 | 35 | player:20, cars:13, jobs:11, fx:10, humans:8, cam:5, world:3, boxing:3 |
| ride.rs | 9 | 76 | 30 | player:25, cars:20, ride:19, fx:5, heat:3, world:1, rngs:1, story:1 |
| sim/carry.rs | 8 | 64 | 10 | humans:30, player:25, world:4, rngs:1, time:1, cars:1, props:1, crowd:1 |
| sim/moves.rs | 7 | 57 | 9 | player:26, world:9, cars:9, cam:6, fx:4, time:2, boxing:1 |
| story/director/sight.rs | 9 | 52 | 18 | humans:15, cars:13, player:10, closed:4, props:3, jobs:3, boxing:2, world:1 |
| farmyard.rs | 7 | 49 | 9 | cars:28, player:7, fx:6, world:3, time:2, cam:2, story:1 |
| crowd.rs | 8 | 48 | 8 | crowd:20, rngs:8, humans:6, world:4, hour:4, time:3, player:2, cars:1 |
| render/people.rs | 8 | 45 | 0 | player:19, boxing:10, cam:8, cars:4, humans:1, view:1, acting:1, gang:1 |
| story/director/cut.rs | 8 | 45 | 14 | player:25, humans:7, cars:4, world:3, props:2, record:2, acting:1, driven:1 |
| sim/graph.rs | 9 | 44 | 5 | rngs:18, cars:6, humans:6, player:4, closed:4, time:3, world:1, closings:1 |
| story/director/act.rs | 5 | 42 | 16 | player:18, cam:11, fx:8, props:4, world:1 |
| sim/parking.rs | 5 | 40 | 9 | cars:18, parking:13, player:4, world:3, props:2 |
| site.rs | 10 | 40 | 6 | humans:16, player:8, crowd:4, world:3, time:2, props:2, stealth:2, story:1 |
| sim/pops.rs | 11 | 37 | 8 | pops:15, cam:6, player:4, time:3, cars:2, view:2, humans:1, props:1 |
| app/photo.rs | 8 | 32 | 22 | cam:20, player:4, cars:2, parking:2, humans:1, sheep:1, courses:1, strays:1 |
| story/director/jump.rs | 8 | 30 | 12 | player:10, jobs:9, cars:3, humans:3, boxing:2, fx:1, gang:1, record:1 |
| gesture.rs | 4 | 27 | 7 | player:12, humans:8, cam:5, acting:2 |
| story/director/bed.rs | 3 | 27 | 7 | cam:14, player:12, prompt:1 |
| driven.rs | 3 | 26 | 12 | cars:10, driven:9, player:7 |
| eggs/genie.rs | 6 | 25 | 7 | player:14, fx:4, world:3, heat:2, story:1, prompt:1 |
| story/director/camera.rs | 6 | 22 | 0 | player:11, cars:4, world:3, cam:2, humans:1, horses:1 |
| plant.rs | 6 | 21 | 5 | cars:8, player:7, time:2, fx:2, world:1, cam:1 |
| sim/moto/mount.rs | 5 | 20 | 8 | cars:8, player:6, world:2, fx:2, scram:2 |
| sim/traffic_tests.rs | 4 | 20 | 0 | cars:15, time:2, humans:2, world:1 |
| render.rs | 10 | 19 | 1 | cam:6, world:4, fx:2, player:1, cars:1, rockets:1, pickups:1, props:1 |
| sim/lip_tests.rs | 5 | 17 | 12 | cars:6, player:3, humans:3, props:3, world:2 |
| story/director/days.rs | 5 | 16 | 9 | jobs:9, player:2, prompt:2, bark_ask:2, heat:1 |
| garden.rs | 7 | 13 | 1 | time:2, garden:2, player:2, humans:2, cam:2, hour:2, crowd:1 |
| clocks.rs | 5 | 12 | 4 | player:4, finds:3, time:2, fx:2, jobs:1 |
| eggs/yardman.rs | 5 | 12 | 3 | player:4, humans:3, bark_ask:3, world:1, story:1 |
| signals.rs | 4 | 11 | 0 | player:4, time:3, closings:3, cars:1 |
| render/animq.rs | 5 | 10 | 0 | cars:6, world:1, player:1, humans:1, cam:1 |
| render/eggs.rs | 2 | 10 | 0 | player:8, boxing:2 |
| render/stealthgfx.rs | 2 | 10 | 0 | stealth:8, player:2 |
| bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rngs:1 |
| eggs.rs | 4 | 9 | 3 | player:5, prompt:2, story:1, cam:1 |
| eggs/mushroom.rs | 4 | 9 | 4 | player:4, fx:2, finds:2, jobs:1 |
| dev.rs | 3 | 8 | 6 | player:4, story:3, jobs:1 |
| render/cars.rs | 5 | 8 | 0 | cars:3, heat:2, player:1, cam:1, driven:1 |
| record.rs | 4 | 7 | 1 | record:4, jobs:1, boxing:1, prej:1 |
| render/traps.rs | 5 | 7 | 0 | player:2, cam:2, horses:1, sheep:1, courses:1 |
| busker.rs | 3 | 5 | 0 | player:2, cam:2, crowd:1 |
| story/director/dip.rs | 3 | 5 | 1 | player:2, cars:2, jobs:1 |
| jobs/labour.rs | 2 | 4 | 0 | player:2, cars:2 |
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

Sim fields by number of other files touching them: player:60, cars:42, world:38, cam:37, humans:30, fx:22, jobs:18, time:17, props:16, story:14, boxing:14, heat:12, rngs:9, hour:8, crowd:8, gang:8, record:7, strays:6, prompt:5, horses:5, sheep:5, view:5, acting:5, prej:5, stealth:5, pickups:4, courses:4, closed:4, driven:4, bark_ask:4, closings:3, keep_clear:3, finds:3, parking:3, heli:2, rescues:2, discovered:2, pops:2, scram:2, rockets:1, skid:1, kept:1, tiles_each_step:1, district:1, force_trap:1, trap_seen:1, trap_max:1, trap_cam:1, trap_pops:1, garden:1, ride:1

Sim: 61 fields; touched from 74 other files; 3281 external refs, 935 external writes (Sim's own files: sim.rs, sim/camera.rs, sim/cars.rs, sim/hazards.rs, sim/people.rs, sim/police.rs; counting every file but sim.rs as outside: 1117).

## Complexity (generated by complexity.py)

core non-test functions: 3570; LOC median 9, p90 49, p99 117, max 280

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 1924 | 14% |
| 11-25 | 884 | 22% |
| 26-50 | 426 | 23% |
| 51-100 | 276 | 29% |
| 101-200 | 58 | 11% |
| 201-... | 2 | 1% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| town/places/spire.rs | spire | 209 | 280 | 22 | 4 | 0 | 111 |
| town/places/scrapyard.rs | scrapyard | 198 | 205 | 12 | 4 | 0 | 183 |
| tex/garage.rs | paint_door | 238 | 176 | 37 | 6 | 4 | 164 |
| town/places/fair.rs | fair | 18 | 158 | 12 | 3 | 0 | 125 |
| tex/newbuild.rs | hoarding_atlas | 414 | 155 | 26 | 4 | 16 | 213 |
| crowd.rs | stay_update | 708 | 149 | 47 | 5 | 6 | 46 |
| town/hedge.rs | hedge_cards | 443 | 148 | 49 | 4 | 4 | 90 |
| render/blend.rs | settle | 455 | 147 | 37 | 4 | 2 | 8 |
| boxing.rs | pose | 603 | 142 | 26 | 3 | 3 | 137 |
| gesture.rs | body | 532 | 141 | 32 | 2 | 29 | 179 |
| stealth.rs | update_guards | 955 | 140 | 42 | 5 | 0 | 11 |
| app/commands.rs | command | 183 | 139 | 76 | 4 | 43 | 14 |
| sim/hazards.rs | update_props | 504 | 138 | 40 | 6 | 3 | 37 |
| town/farm.rs | house | 613 | 138 | 42 | 5 | 4 | 173 |
| town/places/school.rs | school | 20 | 137 | 12 | 4 | 0 | 195 |
| plan.rs | parse | 272 | 134 | 64 | 6 | 9 | 0 |
| town/places/allot.rs | plan | 199 | 134 | 38 | 5 | 0 | 39 |
| town/drystone.rs | wall | 42 | 133 | 31 | 3 | 2 | 50 |
| story/gen.rs | scenario | 243 | 131 | 26 | 5 | 13 | 0 |
| render.rs | new | 498 | 130 | 2 | 2 | 0 | 13 |
| town/newbuild/yard.rs | compound | 466 | 130 | 15 | 4 | 0 | 336 |
| render/traps.rs | sync_animals | 242 | 128 | 35 | 4 | 4 | 18 |
| roads/layout.rs | plots | 1012 | 128 | 44 | 5 | 3 | 17 |
| roads/ground/meet.rs | settle | 108 | 126 | 54 | 6 | 2 | 5 |
| sim/camera.rs | update_camera | 121 | 124 | 39 | 3 | 2 | 45 |
| town/gatehouse.rs | masonry | 194 | 124 | 22 | 2 | 0 | 92 |
| town/places/busstation.rs | bus_station | 25 | 123 | 8 | 3 | 0 | 167 |
| story/director.rs | start_at | 446 | 121 | 47 | 4 | 3 | 3 |
| story/director.rs | apply_outside | 716 | 121 | 47 | 8 | 18 | 0 |
| town/newbuild.rs | plan | 267 | 121 | 43 | 5 | 0 | 9 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| signfont.rs | glyph_of | 75 |
| app/commands.rs | command | 43 |
| gesture.rs | body | 29 |
| story/data.rs | parse_scene | 25 |
| town/dress.rs | front_light | 25 |
| story/data.rs | parse_effects | 24 |
| story.rs | command | 22 |
| story/data.rs | parse_stage | 22 |
| story/data.rs | name | 20 |
| story/data.rs | parse_event | 20 |
| render.rs | prop_surfs | 19 |
| plan.rs | from_char | 19 |

Functions nested 7+ braces deep: 9; with > 100 decision points: 0; > 50: 11

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 28096; named `const` items: 1712 (ratio 16:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| tex/fronts.rs | 920 | 1509 | 164 | 3 | 3 | 186 |
| tex.rs | 2019 | 1399 | 69 | 95 | 11 | 188 |
| town/farm.rs | 1271 | 1088 | 86 | 14 | 11 | 243 |
| town/newbuild/yard.rs | 624 | 936 | 150 | 10 | 15 | 255 |
| town.rs | 1554 | 904 | 58 | 29 | 17 | 296 |
| gesture.rs | 791 | 798 | 101 | 43 | 24 | 289 |
| town/stadium.rs | 608 | 662 | 109 | 14 | 10 | 262 |
| town/docks.rs | 486 | 648 | 133 | 11 | 5 | 219 |
| town/places/allot.rs | 1395 | 618 | 44 | 13 | 0 | 100 |
| tex/superstore.rs | 408 | 601 | 147 | 13 | 4 | 182 |
| town/works.rs | 464 | 592 | 128 | 12 | 1 | 176 |
| town/newbuild/house.rs | 832 | 570 | 69 | 16 | 9 | 233 |
| town/camp.rs | 328 | 503 | 153 | 3 | 6 | 224 |
| signfont.rs | 271 | 454 | 168 | 9 | 2 | 166 |
| town/places/pier.rs | 759 | 429 | 57 | 13 | 0 | 107 |
| tex/newbuild.rs | 480 | 400 | 83 | 32 | 2 | 178 |
| boxing.rs | 727 | 399 | 55 | 9 | 11 | 230 |
| town/pubs.rs | 306 | 393 | 128 | 8 | 1 | 168 |
| fx.rs | 604 | 391 | 65 | 8 | 13 | 274 |
| beasts.rs | 666 | 385 | 58 | 21 | 10 | 250 |
| town/station.rs | 403 | 383 | 95 | 7 | 4 | 208 |
| models.rs | 247 | 370 | 150 | 13 | 2 | 248 |
| tex/allot.rs | 418 | 355 | 85 | 27 | 1 | 180 |
| tex/hedge.rs | 435 | 352 | 81 | 27 | 6 | 176 |
| ragdoll/fall.rs | 291 | 351 | 121 | 2 | 19 | 212 |

Lines over 160 characters: 903 of 82331 code lines (1.1%).
Files over 1000 code lines: 13 (tex.rs 2019, fight.rs 1935, render/people.rs 1593, town.rs 1554, roads/ground.rs 1416, town/places/allot.rs 1395, town/farm.rs 1271, strays.rs 1260, stealth.rs 1242, story/director.rs 1222, story/data.rs 1139, meshgen.rs 1106, sim/cars.rs 1081); they hold 22% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::commands`: 67; README command rows: 67; scenario files: 190

- commands not documented in README: none
- README rows that are no command: none
- runner steps that hide a command (it never reaches the game): none
- scenario ops neither harness-native nor a command (a run fails "unknown step"): ['click', 'fire', 'hold', 'key', 'mouse', 'pad', 'release', 'tap', 'wait']
- arms never used by any scenario: ['animq', 'bolt', 'perf', 'prej', 'rule', 'way']

### Snapshot fields

Keys produced by the 31 snapshot functions: 409 (+86 from the page, main.js). Keys the scenarios assert on: 320. README-documented: 458 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): ['pad_setup', 'pad_setup_step']
- produced but never asserted anywhere: 176 (air_h, alerted, aq, armor, blend_cause, blend_held, blend_on, blends, blown, boarding, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_guard, box_foe_stamina, box_guard, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, canvas_h, canvas_w, car_mph, clock, clock_min, clocks_d, clocks_gain, clocks_tick, crossing_boom, crossing_dist, crossings_closed_cars, css_h ...)
- produced but not in README: ['g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'hud_overlap', 'opacityProperty', 'radio_caption', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_quiet', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol', 'score_cue', 'score_on', 'score_playing', 'visibilityProperty']
- documented in README but not produced: ['car_ai', 'chore_core', 'fore_l', 'goal_l', 'goal_r', 'goal_w', 'graze_ok', 'held_l', 'held_r', 'jobs_overview', 'nothing_pops_in_near_the_camera_across_the_tiles', 'pad_setup', 'pad_setup_step', 'pad_setup_total', 'red_amber', 'root_at', 'shin_l', 'soft_ground_numbers', 'thigh_l', 'upper_l'] (heuristic: only names that look like fields)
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
| 08c6bb0e Merge farm vehicles: tractor, quad, pickup and trailer as real vehicle | 7 | 1 | sim.rs, app.rs, render.rs, js.rs, lib.rs, main.js, README.md |
| d1a2f37d Merge M23: one footing module (footing::at); 21 public height function | 6 | 0 | sim.rs, app.rs, render.rs, lib.rs, director.rs, README.md |
| cb6d4870 Merge the building site (Duck Pond Meadow, NB3 to NB13) onto the anima | 5 | 7 | sim.rs, render.rs, lib.rs, main.js, README.md |
| 0f062fbe Merge the maintainability quick wins: M30, M24, M29, M27 and the Worki | 5 | 0 | render.rs, lib.rs, director.rs, main.js, README.md |
| 36ab94f8 Merge the animation first batch (AN3, AN4, AN5, AN15, AN16) | 4 | 5 | sim.rs, app.rs, lib.rs, main.js |
| 93a66e19 Merge the running clock: 2 real minutes a game hour, evening at 17:00  | 4 | 3 | app.rs, render.rs, lib.rs, main.js |
| 0cf90688 Merge sleeping at the varder: climb in, doors swing, lamp-lit night be | 4 | 2 | app.rs, render.rs, lib.rs, director.rs |
| 5fb11b9b Merge three eggs: the mushroom and the clock trees, the bag of white d | 4 | 1 | app.rs, render.rs, lib.rs, README.md |
| 40d6f405 Merge the movement quality harness (animq), three baselines, the anima | 3 | 1 | app.rs, render.rs, README.md |
| 463b7685 Merge the feel fix: plain walking and running drawn as posed and where | 3 | 1 | app.rs, render.rs, main.js |
| 9e75ac62 Merge smoother transitions: blend facility (easing, springs, masks, in | 3 | 1 | app.rs, render.rs, README.md |
| 296af02d Merge M26(a) and M25: the knot check, dev out of Sim, one Mount for wh | 3 | 0 | sim.rs, app.rs, director.rs |
| 8e7b5e53 Merge the footing tidy-up: people and cars on the pier's deck, hooves  | 3 | 0 | sim.rs, app.rs, director.rs |
| 1298562e Merge phones and full screen: fullscreen button (Alt+Enter), landscape | 3 | 0 | main.js, hw.mjs, README.md |
| dd0d7c41 Merge Skelby Pier stood on and rebuilt (ramp, tea rooms, anglers, iron | 2 | 1 | sim.rs, README.md |
| 382bc8d5 Merge P64 (the day turns at 05:00 whatever he is doing) and P68 (one c | 1 | 3 | director.rs |
| 6ebd9293 Merge where roads meet: the lesser road gives way, the 13 lips and the | 1 | 2 | sim.rs |
| c066f0b4 Merge genie at the wheel (heat 5), the genie's arms and footsteps, The | 1 | 1 | README.md |
| 31279312 Merge the clock fixes: P82 (the atmosphere's table no longer rebuilt a | 1 | 0 | README.md |
| d8e09769 Merge Android full screen: PLAY's tap asks for it, a Tap-for-full-scre | 1 | 0 | main.js |
| ccb262d0 Merge M21: told goldens that merge (a line a field, channels by subsys | 0 | 43 |  |
| 5fb5977f Merge bike mounts and handling: front vault and side leg-swing mounts, | 0 | 3 |  |
| 28bff7db Merge Jet Street paving: ground lowered so it never shows through a ca | 0 | 2 |  |
| d2320243 Merge the launch trailer's recipe (tools/trailer) | 0 | 0 |  |
| b2182e19 Merge main: the privacy line and the deploy tools | 0 | 0 |  |
| 833eb5ce Merge main: mouth tracks for the last takes | 0 | 0 |  |
| e173e106 Merge main: the last voice lines | 0 | 0 |  |
| 63bb3732 Merge the playthrough bug hunt: findings P64 to P82, the --clock and - | 0 | 0 |  |
| ad132c11 Merge the bypass rail bridge's deck reaching its skew corners; vehicle | 0 | 0 |  |
| ff9c11ea Merge the maintainability review of 2026-11-28 (6.7, M21-M32) and the  | 0 | 0 |  |

Mean: 2.1 hub files per merge, over the last 30 merges into main.


## Tests (generated by tests.py)

core #[test] functions: 621 (32 #[ignore]d: reports/pictures run by hand). 314 (51%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 307 test a module through its own API.
Modules with no tests: 67 holding 15337 of 77837 code lines (20%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| town::places::allot | 1395 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::house | 832 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::yard | 624 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::edges | 617 | 0 | 0 | 0 | 0 | 0.0 |
| town::stadium | 608 | 0 | 0 | 0 | 0 | 0.0 |
| app::commands | 566 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 486 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::sight | 481 | 0 | 0 | 0 | 0 | 0.0 |
| town::works | 464 | 0 | 0 | 0 | 0 | 0.0 |
| town::station | 403 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::fields | 401 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::terrain | 395 | 0 | 0 | 0 | 0 | 0.0 |
| town::quarry | 364 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::scrapyard | 363 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::nodes | 347 | 0 | 0 | 0 | 0 | 0.0 |
| town::camp | 328 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 307 | 0 | 0 | 0 | 0 | 0.0 |
| town::pubs | 306 | 0 | 0 | 0 | 0 | 0.0 |
| town::gatehouse | 304 | 0 | 0 | 0 | 0 | 0.0 |
| town::sitepave | 282 | 0 | 0 | 0 | 0 | 0.0 |
| town::clocks | 278 | 0 | 0 | 0 | 0 | 0.0 |
| beasts::hooves | 227 | 0 | 0 | 0 | 0 | 0.0 |
| town::softclocks | 221 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 216 | 0 | 0 | 0 | 0 | 0.0 |
| roads::ground::meet | 183 | 0 | 0 | 0 | 0 | 0.0 |
| render::telly | 178 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::plots | 175 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::fair | 169 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::field | 168 | 0 | 0 | 0 | 0 | 0.0 |
| town::layers | 163 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::folly | 161 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::market | 161 | 0 | 0 | 0 | 0 | 0.0 |
| town::drystone | 155 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::school | 150 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::busstation | 141 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::shore | 140 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::spots | 135 | 0 | 0 | 0 | 0 | 0.0 |
| render::signals | 134 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::kit | 124 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::viaducts | 121 | 0 | 0 | 0 | 0 | 0.0 |
| eggs | 118 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::church | 115 | 0 | 0 | 0 | 0 | 0.0 |
| feature | 114 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::paths | 107 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::cemetery | 106 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::trig | 106 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 105 | 0 | 0 | 0 | 0 | 0.0 |
| app::photo | 103 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::enginehouse | 102 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::mast | 89 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::areas | 88 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::rails | 88 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 81 | 0 | 0 | 0 | 0 | 0.0 |
| render::strays | 81 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::shops | 75 | 0 | 0 | 0 | 0 | 0.0 |
| gfx::mirror | 74 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 69 | 0 | 0 | 0 | 0 | 0.0 |
| render::doors | 58 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gate | 57 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::viaduct | 52 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::sites | 48 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 43 | 0 | 0 | 0 | 0 | 0.0 |
| signals | 40 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::phonebox | 40 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::power | 39 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::coursing | 34 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::hide | 32 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::newbuild | 29 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::prison | 29 | 0 | 0 | 0 | 0 | 0.0 |
| app::perf | 25 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::station | 24 | 0 | 0 | 0 | 0 | 0.0 |
| render::sitegfx | 23 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::camp | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::farm | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::pub | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::harbour | 21 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::postoffice | 19 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::warehouse | 19 | 0 | 0 | 0 | 0 | 0.0 |
| (map) | 18 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gasworks | 18 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::horses | 14 | 0 | 0 | 0 | 0 | 0.0 |
| grid | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::clocks | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::football | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::chippy | 12 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::green | 12 | 0 | 0 | 0 | 0 | 0.0 |
| sun | 11 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::supermarket | 10 | 0 | 0 | 0 | 0 | 0.0 |
| sim | 4005 | 30 | 0 | 28 | 1001 | 7.5 |
| render | 3668 | 19 | 0 | 10 | 797 | 5.2 |
| story::director | 2972 | 39 | 0 | 39 | 1601 | 13.1 |
| jobs | 2375 | 21 | 1 | 14 | 516 | 8.8 |
| tex | 2019 | 4 | 1 | 0 | 191 | 2.0 |
| fight | 1935 | 11 | 0 | 9 | 343 | 5.7 |
| town | 1554 | 1 | 0 | 0 | 18 | 0.6 |
| roads::ground | 1416 | 2 | 1 | 1 | 167 | 1.4 |
| town::farm | 1271 | 2 | 0 | 0 | 89 | 1.6 |
| strays | 1260 | 10 | 2 | 10 | 332 | 7.9 |
| stealth | 1242 | 7 | 0 | 3 | 131 | 5.6 |
| story::data | 1139 | 7 | 0 | 0 | 287 | 6.1 |
| meshgen | 1106 | 9 | 0 | 0 | 303 | 8.1 |
| roads::layout | 1000 | 4 | 0 | 0 | 85 | 4.0 |
| sim::moves | 971 | 15 | 1 | 15 | 442 | 15.4 |
| tex::fronts | 920 | 1 | 0 | 0 | 31 | 1.1 |
| gang | 842 | 5 | 0 | 4 | 150 | 5.9 |
| story::check | 833 | 3 | 0 | 0 | 146 | 3.6 |
| roads | 804 | 16 | 1 | 5 | 531 | 19.9 |
| gesture | 791 | 3 | 0 | 0 | 74 | 3.8 |
| world | 768 | 3 | 0 | 1 | 63 | 3.9 |
| animals | 761 | 6 | 0 | 6 | 226 | 7.9 |
| town::places::pier | 759 | 1 | 0 | 1 | 103 | 1.3 |
| scramblers | 742 | 6 | 0 | 5 | 171 | 8.1 |
| boxing | 727 | 7 | 0 | 0 | 232 | 9.6 |
| crowd | 682 | 5 | 0 | 4 | 166 | 7.3 |
| town::hedge | 674 | 2 | 0 | 0 | 41 | 3.0 |
| beasts | 666 | 7 | 0 | 3 | 309 | 10.5 |
| fx | 604 | 2 | 0 | 0 | 68 | 3.3 |
| roads::build | 598 | 3 | 0 | 2 | 75 | 5.0 |
| roads::patterns | 592 | 5 | 0 | 0 | 175 | 8.4 |
| render::blend | 586 | 14 | 0 | 2 | 328 | 23.9 |
| sim::carry | 524 | 6 | 0 | 5 | 291 | 11.5 |
| app | 505 | 30 | 5 | 26 | 1587 | 59.4 |
| prejudice | 503 | 4 | 0 | 3 | 109 | 8.0 |
| story::gen | 490 | 4 | 0 | 0 | 73 | 8.2 |
| town::places::spire | 481 | 2 | 0 | 2 | 118 | 4.2 |
| tex::newbuild | 480 | 1 | 0 | 0 | 31 | 2.1 |
| town::places | 464 | 7 | 0 | 2 | 412 | 15.1 |
| sim::parking | 443 | 16 | 3 | 10 | 609 | 36.1 |
| face | 435 | 3 | 0 | 0 | 67 | 6.9 |
| tex::hedge | 435 | 1 | 0 | 0 | 37 | 2.3 |
| sim::graph | 429 | 3 | 0 | 1 | 79 | 7.0 |
| render::motos | 420 | 3 | 0 | 0 | 53 | 7.1 |
| tex::allot | 418 | 2 | 0 | 0 | 43 | 4.8 |
| plan | 410 | 3 | 0 | 0 | 43 | 7.3 |
| town::rock | 410 | 2 | 0 | 1 | 83 | 4.9 |
| tex::superstore | 408 | 1 | 0 | 0 | 32 | 2.5 |
| story::director::days | 395 | 7 | 0 | 6 | 270 | 17.7 |
| town::newbuild | 391 | 3 | 1 | 1 | 78 | 7.7 |
| roads::picture | 386 | 3 | 0 | 1 | 85 | 7.8 |
| story::director::jump | 385 | 3 | 0 | 3 | 65 | 7.8 |
| tex::decals | 385 | 2 | 0 | 0 | 38 | 5.2 |
| farmyard | 383 | 7 | 1 | 5 | 322 | 18.3 |
| record | 382 | 8 | 0 | 2 | 180 | 20.9 |
| site | 377 | 5 | 0 | 3 | 184 | 13.3 |
| town::graph | 368 | 34 | 6 | 6 | 2372 | 92.4 |
| tex::garage | 359 | 1 | 0 | 0 | 33 | 2.8 |
| story::director::act | 356 | 4 | 0 | 4 | 131 | 11.2 |
| footing | 326 | 7 | 4 | 3 | 651 | 21.5 |
| town::furniture | 324 | 2 | 1 | 2 | 127 | 6.2 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| roads::signals | 307 | 4 | 0 | 1 | 105 | 13.0 |
| render::eggs | 297 | 2 | 0 | 1 | 63 | 6.7 |
| town::signs | 293 | 1 | 0 | 0 | 28 | 3.4 |
| ragdoll::fall | 291 | 3 | 0 | 0 | 62 | 10.3 |
| story::director::bed | 276 | 3 | 0 | 3 | 106 | 10.9 |
| signfont | 271 | 2 | 0 | 0 | 29 | 7.4 |
| sim::traffic_tests | 270 | 2 | 1 | 1 | 0 | 7.4 |
| look | 265 | 2 | 0 | 0 | 43 | 7.5 |
| gfx | 257 | 4 | 0 | 0 | 97 | 15.6 |
| models | 247 | 3 | 0 | 0 | 62 | 12.1 |
| js | 244 | 2 | 0 | 0 | 55 | 8.2 |
| roads::hill | 243 | 3 | 0 | 2 | 43 | 12.3 |
| sim::moto::mount | 233 | 2 | 0 | 2 | 112 | 8.6 |
| garden | 227 | 3 | 0 | 2 | 89 | 13.2 |
| town::superstore | 226 | 1 | 0 | 0 | 39 | 4.4 |
| ragdoll | 216 | 7 | 0 | 0 | 168 | 32.4 |
| render::folk | 208 | 1 | 0 | 1 | 33 | 4.8 |
| ride | 201 | 7 | 0 | 7 | 201 | 34.8 |
| town::graph::lxing | 197 | 1 | 0 | 0 | 38 | 5.1 |
| render::animq | 176 | 3 | 0 | 3 | 133 | 17.0 |
| driven | 173 | 2 | 0 | 2 | 78 | 11.6 |
| tex::limestone | 171 | 1 | 0 | 0 | 22 | 5.8 |
| town::graph::bridges | 171 | 2 | 0 | 2 | 179 | 11.7 |
| gesture::varder | 154 | 4 | 0 | 0 | 81 | 26.0 |
| render::vardergfx | 153 | 3 | 0 | 3 | 102 | 19.6 |
| tex::works | 153 | 1 | 0 | 0 | 18 | 6.5 |
| render::fightgfx | 150 | 1 | 0 | 0 | 12 | 6.7 |
| sim::lip_tests | 146 | 1 | 0 | 1 | 0 | 6.8 |
| story::mouth | 139 | 4 | 0 | 0 | 84 | 28.8 |
| tex::dial | 131 | 1 | 0 | 1 | 25 | 7.6 |
| story | 129 | 12 | 1 | 2 | 309 | 93.0 |
| plant | 128 | 1 | 0 | 1 | 36 | 7.8 |
| coats | 127 | 2 | 0 | 0 | 40 | 15.7 |
| sim::moto | 123 | 12 | 2 | 4 | 262 | 97.6 |
| town::shopfronts | 115 | 3 | 0 | 0 | 33 | 26.1 |
| eggs::genie | 109 | 7 | 0 | 7 | 189 | 64.2 |
| render::clocks | 106 | 1 | 0 | 1 | 18 | 9.4 |
| math | 103 | 2 | 0 | 0 | 59 | 19.4 |
| sim::way | 102 | 2 | 0 | 2 | 61 | 19.6 |
| clocks | 98 | 4 | 0 | 2 | 90 | 40.8 |
| story::director::dip | 98 | 2 | 0 | 0 | 44 | 20.4 |
| tex::softtrees | 94 | 1 | 0 | 0 | 39 | 10.6 |
| roads::spots | 90 | 2 | 0 | 1 | 50 | 22.2 |
| sim::pops | 82 | 3 | 0 | 3 | 207 | 36.6 |
| jobs::labour | 78 | 4 | 0 | 3 | 113 | 51.3 |
| roads::sites | 78 | 1 | 0 | 0 | 22 | 12.8 |
| render::farmgfx | 77 | 1 | 0 | 0 | 45 | 13.0 |
| eggs::yardman | 74 | 2 | 0 | 1 | 53 | 27.0 |
| bus | 73 | 2 | 0 | 1 | 57 | 27.4 |
| town::plant | 72 | 2 | 0 | 0 | 56 | 27.8 |
| json | 66 | 2 | 0 | 0 | 18 | 30.3 |
| town::places::kind | 66 | 1 | 0 | 0 | 47 | 15.2 |
| weather | 63 | 1 | 0 | 0 | 19 | 15.9 |
| roads::bus | 63 | 1 | 0 | 1 | 37 | 15.9 |
| terrain | 61 | 1 | 0 | 0 | 33 | 16.4 |
| busker | 60 | 1 | 0 | 1 | 37 | 16.7 |
| varder | 60 | 1 | 0 | 0 | 23 | 16.7 |
| eggs::mushroom | 59 | 1 | 0 | 1 | 34 | 16.9 |
| daytime | 54 | 2 | 0 | 0 | 36 | 37.0 |
| dev | 54 | 2 | 0 | 2 | 48 | 37.0 |
| sim::trailer | 44 | 1 | 0 | 0 | 36 | 22.7 |
| sim::dumper | 42 | 3 | 0 | 0 | 71 | 71.4 |
| sim::rngs | 42 | 1 | 0 | 0 | 18 | 23.8 |
| sim::quad | 41 | 2 | 0 | 0 | 49 | 48.8 |
| roads::named | 41 | 2 | 0 | 0 | 36 | 48.8 |
| act | 38 | 1 | 0 | 0 | 17 | 26.3 |
| sim::tractor | 36 | 2 | 0 | 0 | 44 | 55.6 |
| sim::rescue | 30 | 1 | 0 | 1 | 17 | 33.3 |
| compare | 29 | 1 | 0 | 0 | 16 | 34.5 |
| radio | 27 | 1 | 0 | 0 | 9 | 37.0 |
| town::mushrooms | 26 | 1 | 0 | 0 | 24 | 38.5 |
| sim::pickup | 6 | 1 | 0 | 0 | 16 | 166.7 |

By component (a submodule may be covered by its parent's tests): no tests at all in feature (114 LOC), (lib) (43 LOC), signals (40 LOC). Test density per component: town 3.3/kLOC, story 11.4/kLOC, sim 13.6/kLOC, render 7.3/kLOC, tex 2.8/kLOC, roads 7.9/kLOC, jobs 10.2/kLOC, fight 5.7/kLOC, strays 7.9/kLOC, stealth 5.6/kLOC, app 25.0/kLOC, meshgen 8.1/kLOC, gesture 7.4/kLOC, beasts 7.8/kLOC, gang 5.9/kLOC, world 3.9/kLOC, animals 7.9/kLOC, scramblers 8.1/kLOC, boxing 9.6/kLOC, crowd 7.3/kLOC, fx 3.3/kLOC, ragdoll 19.7/kLOC, prejudice 8.0/kLOC, face 6.9/kLOC, plan 7.3/kLOC, farmyard 18.3/kLOC, record 20.9/kLOC, site 13.3/kLOC, eggs 27.8/kLOC, gfx 12.1/kLOC, footing 21.5/kLOC, docks 16.3/kLOC

### Harness scenarios

190 scenarios; 40 assert nothing (pure screenshot/looking); 2037 expect/until checks in all; 2536 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 84 | backyards, border, boundaries, boxing, bus, bypass-bridge, cobs, coursing, days, devmenu ... |
| world/town | 38 | beck, blendswap, border, boxing, bus, clocks, docks, eggs, estate, farm-vehicles ... |
| story | 36 | clock, days-clock, days-job-night, days, devmenu, eggs, ending-camp, gazette-chaotic, gazette-peaceful, green-horse ... |
| animals | 35 | border, boundaries, bypass-bridge, cobs, coursing, follow-camera, front, gang, green-horse, green-horses ... |
| jobs | 30 | boards, days-job-night, days, devmenu, fair-fight, fight-feel, gamepad-calibrate, gamepad, hit-reactions, job-boot ... |
| fight | 11 | boxing, fair-fight, fight-feel, hit-reactions, small-faults, story-05-crossing-over, story-06-the-horse-fair, story-10-the-warehouse, story-11-the-viaduct, transitions ... |
| fx | 9 | fire, job-lift, job-lost-repeat, moor-ground, parked, quay-edge, small-faults, trap, vehicles |
| gang | 4 | gang, stealth, story-05-crossing-over, story-11-the-road-back |
| bus | 2 | bus, townsfolk |
| sim::moves | 2 | front, moves |
| prejudice | 2 | gazette-chaotic, gazette-peaceful |
| radio | 2 | radio-story, radio |

Screenshot-only scenarios: anim-look, crag, districts, farms, garages, gestures, jet-street, mapfix, newbuild, patrol-alley-slab, patrol-author-junctions, patrol-beck-no-bridge, patrol-bypass-underbridge, patrol-corner-facets, patrol-fields-above, patrol-flat-boxes, patrol-flat-roofs, patrol-harbour-steps, patrol-ings-lane-stub, patrol-junction-step, patrol-mine, patrol-night-roads, patrol-rail-underbridge, patrol-slip-blob, patrol-staithe-steps, patrol-station, patrol-supermarket, patrol-turning-head, patrol-van-floor, patrol-wall-float, patrol-wet-puddles, player, quarry, shopfronts, sitepave, skeleton, supermarket-doors, title-still, walkcycle, water

## Change history (generated by history.py)

Non-merge commits: 693 (history spans 2026-11-21 .. 2026-12-02); merges: 236.
Files per non-merge commit (code+docs, generated excluded): median 4, p75 10, p90 19, max 219.
Areas per commit (core, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 2, p90 5.

### Of 513 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| docs | 152 | 30% |
| tasks | 133 | 26% |
| scenarios | 128 | 25% |
| harness-code | 108 | 21% |
| tools | 89 | 17% |
| other | 73 | 14% |
| page | 53 | 10% |
| story | 47 | 9% |
| webgpu | 43 | 8% |
| blender | 34 | 7% |
| map-data | 20 | 4% |
| baked-assets | 12 | 2% |
| executor | 2 | 0% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/sim.rs | 93 | 8526 | 1789 | 166377 |
| core/src/render.rs | 90 | 7665 | 1732 | 155880 |
| executor-wasm/main.js | 56 | 2398 | 1880 | 105280 |
| core/src/story/director.rs | 57 | 4376 | 1493 | 85101 |
| core/src/fight.rs | 31 | 3622 | 2693 | 83483 |
| core/src/render/people.rs | 39 | 2995 | 2117 | 82563 |
| core/src/story/director/tests.rs | 42 | 1955 | 1876 | 78792 |
| core/src/app.rs | 101 | 3680 | 678 | 68478 |
| core/src/jobs.rs | 36 | 6264 | 1626 | 58536 |
| core/src/story/data.rs | 31 | 2391 | 1771 | 54901 |
| core/src/sim/cars.rs | 37 | 2357 | 1346 | 49802 |
| core/src/sim/moves.rs | 27 | 2439 | 1720 | 46440 |
| core/src/sim/people.rs | 32 | 2022 | 1353 | 43296 |
| core/src/gang.rs | 33 | 1548 | 1202 | 39666 |
| core/src/app/tests.rs | 65 | 1286 | 601 | 39065 |
| assets/hwm.py | 16 | 2603 | 2343 | 37488 |
| core/src/animals.rs | 27 | 1618 | 1200 | 32400 |
| core/src/story/director/stage.rs | 35 | 1629 | 912 | 31920 |
| core/src/crowd.rs | 30 | 1826 | 1056 | 31680 |
| map/src/town.rs | 16 | 101 | 1941 | 31056 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/app.rs | core/src/render.rs | 36 | 36% | 40% |
| core/src/app.rs | core/src/sim.rs | 33 | 33% | 35% |
| core/src/app.rs | executor-wasm/main.js | 32 | 32% | 57% |
| core/src/render.rs | core/src/sim.rs | 24 | 27% | 26% |
| core/src/story/director.rs | core/src/story/director/tests.rs | 23 | 40% | 55% |
| core/src/sim.rs | core/src/story/director.rs | 23 | 25% | 40% |
| core/src/app.rs | core/src/js.rs | 22 | 22% | 88% |
| core/src/sim.rs | core/src/sim/cars.rs | 22 | 24% | 59% |
| core/src/app.rs | core/src/app/tests.rs | 22 | 22% | 34% |
| core/src/story/director.rs | core/src/story/director/stage.rs | 21 | 37% | 60% |
| core/src/story/director/stage.rs | core/src/story/director/tests.rs | 21 | 60% | 50% |
| core/src/app.rs | harness/hw.mjs | 20 | 20% | 53% |
| core/src/app/tests.rs | core/src/sim.rs | 20 | 31% | 22% |
| core/src/sim.rs | core/src/sim/people.rs | 19 | 20% | 59% |
| core/src/gang.rs | core/src/sim.rs | 19 | 58% | 20% |
| core/src/app.rs | core/src/lib.rs | 19 | 19% | 50% |
| core/src/app/tests.rs | core/src/render.rs | 18 | 28% | 20% |
| core/src/js.rs | executor-wasm/main.js | 17 | 68% | 30% |
| core/src/story/data.rs | core/src/story/director.rs | 17 | 55% | 30% |
| core/src/lib.rs | core/src/render.rs | 17 | 45% | 19% |
| core/src/lib.rs | core/src/sim.rs | 17 | 45% | 18% |
| executor-wasm/main.js | harness/hw.mjs | 17 | 30% | 45% |
| core/src/sim.rs | executor-wasm/main.js | 17 | 18% | 30% |
| webgpu/src/lib.rs | webgpu/src/sky.rs | 16 | 52% | 62% |
| core/src/app.rs | core/src/feature.rs | 16 | 16% | 53% |
| core/src/app.rs | core/src/app/commands.rs | 16 | 16% | 53% |
| core/src/fight.rs | core/src/gang.rs | 16 | 52% | 48% |
| core/src/render.rs | core/src/render/people.rs | 16 | 18% | 41% |
| core/src/render.rs | executor-wasm/main.js | 16 | 18% | 29% |
| core/src/app.rs | core/src/story/director.rs | 16 | 16% | 28% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (32); core/src/app.rs + harness/hw.mjs (20); core/src/js.rs + executor-wasm/main.js (17); executor-wasm/main.js + harness/hw.mjs (17); core/src/sim.rs + executor-wasm/main.js (17); core/src/render.rs + executor-wasm/main.js (16); core/src/lib.rs + executor-wasm/main.js (15); core/src/sim.rs + harness/hw.mjs (14); core/src/lib.rs + harness/hw.mjs (13); core/src/render.rs + harness/hw.mjs (13); core/src/app/tests.rs + executor-wasm/main.js (13); core/src/app.rs + tools/maint/contracts.py (12); core/src/render.rs + webgpu/src/lib.rs (12); core/src/story/director.rs + executor-wasm/main.js (12); core/src/app/tests.rs + harness/hw.mjs (11)

### Merge-conflict hotspots: files changed on both sides of a merge (236 merges)

| file | merges where both sides changed it |
|---|---|
| harness/README.md | 55 |
| core/src/render.rs | 45 |
| core/src/app/tests.rs | 45 |
| core/src/app.rs | 39 |
| core/src/sim.rs | 35 |
| core/src/town/graph.rs | 33 |
| executor-wasm/main.js | 31 |
| core/src/town.rs | 30 |
| harness/tasks/visual.md | 28 |
| core/src/town/places/tests.rs | 27 |
| core/src/town/graph/tests.rs | 27 |
| core/src/tex.rs | 25 |
| core/src/story/director.rs | 23 |
| harness/docs/game.md | 22 |
| harness/hw.mjs | 21 |
| core/src/sim/cars.rs | 20 |
| harness/tasks/playthrough.md | 19 |
| core/src/meshgen.rs | 19 |
| core/src/lib.rs | 18 |
| core/src/story/director/tests.rs | 18 |
| docs/STORY_PIPELINE.md | 18 |
| core/src/render/people.rs | 16 |
| harness/TASKS.md | 15 |
| core/src/story/director/stage.rs | 14 |
| core/src/sim/people.rs | 14 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 2127 of 101140 lines (2.1%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 216 | 1943 | 11% |
| assets/player.py | 196 | 802 | 24% |
| assets/hwm.py | 189 | 2074 | 9% |
| assets/carkit.py | 104 | 1234 | 8% |
| core/src/story/director/tests.rs | 90 | 1371 | 7% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| core/src/story/gen.rs | 59 | 381 | 15% |
| map/src/town/graph/tests.rs | 45 | 1394 | 3% |
| map/src/world.rs | 37 | 593 | 6% |
| assets/moto.py | 35 | 286 | 12% |
| webgpu/src/fire.rs | 32 | 268 | 12% |
| map/src/tex/allot.rs | 32 | 331 | 10% |
| map/src/tex/hedge.rs | 32 | 354 | 9% |
| core/src/jobs/catalog.rs | 30 | 735 | 4% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (99); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (40); assets/farm_parts.py ~ assets/moto.py (16); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (12); assets/horse.py ~ assets/shapes.py (10); assets/quad.py ~ assets/tractor.py (8); core/src/gang.rs ~ core/src/sim/police.rs (8); assets/blendswap.py ~ assets/hwm.py (5); core/src/app/tests.rs ~ core/src/app/tests/told.rs (5); assets/horse.py ~ assets/sheep.py (4); assets/shapes.py ~ assets/sheep.py (4); core/src/sim/dumper.rs ~ core/src/sim/tractor.rs (4); map/src/footing.rs ~ map/src/footing/tests.rs (4); map/src/town/places/church.rs ~ map/src/town/places/prison.rs (4)

### renamed: 3987 of 101140 lines (3.9%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| core/src/story/director/tests.rs | 225 | 1371 | 16% |
| assets/person_kit.py | 210 | 1943 | 11% |
| assets/player.py | 198 | 802 | 25% |
| assets/hwm.py | 151 | 2074 | 7% |
| map/src/tex.rs | 87 | 1648 | 5% |
| core/src/story/data.rs | 84 | 895 | 9% |
| assets/horse.py | 78 | 360 | 22% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| assets/carkit.py | 74 | 1234 | 6% |
| map/src/town/graph/tests.rs | 73 | 1394 | 5% |
| core/src/jobs/catalog.rs | 72 | 735 | 10% |
| map/src/tex/newbuild.rs | 69 | 386 | 18% |
| assets/people.py | 66 | 1686 | 4% |
| map/src/meshgen.rs | 63 | 799 | 8% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (85); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (29); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (27); core/src/sim/dumper.rs ~ core/src/sim/tractor.rs (20); assets/farm_parts.py ~ assets/moto.py (16); assets/horse.py ~ assets/shapes.py (13); assets/moto.py ~ assets/quad.py (13); assets/quad.py ~ assets/tractor.py (8); assets/horse.py ~ assets/sheep.py (7); assets/shapes.py ~ assets/sheep.py (7); assets/moto.py ~ assets/tractor.py (7); assets/plant.py ~ assets/tractor.py (7); core/src/gang.rs ~ core/src/prejudice.rs (7); core/src/gang.rs ~ core/src/sim/police.rs (6)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 27 | 26 | 9 | 9 | voice/raw |
| map/MAP.md | 18 | 17 | 134 | 134 | harness/out/roads/town.png |
| harness/README.md | 87 | 82 | 33 | 32 | harness/out/gpu/drive/garth-120-air.json, assets/out/, assets/out/player_q_sheet.png, meshgen::embedded_png, story/*.rs, docs/pad.md |
| docs/STORY_PIPELINE.md | 54 | 50 | 20 | 20 | harness/out/story/check.txt, harness/out/story/build.json, harness/out/story/status.md, story/scenes/NN-name.txt |
| README.md | 30 | 30 | 0 | 0 |  |
| assets/CARS.md | 25 | 25 | 14 | 14 |  |
| assets/PEOPLE.md | 26 | 24 | 13 | 13 | assets/out/person_tex_compare.png, assets/out/ |
| harness/docs/animals.md | 15 | 15 | 14 | 14 |  |
| harness/docs/animq.md | 7 | 7 | 0 | 0 |  |
| harness/docs/blend.md | 7 | 7 | 1 | 1 |  |
| harness/docs/dev.md | 10 | 10 | 2 | 2 |  |
| harness/docs/eggs.md | 6 | 6 | 5 | 5 |  |
| harness/docs/farm.md | 10 | 10 | 6 | 5 | town::farm_kit |
| harness/docs/fight.md | 5 | 5 | 4 | 4 |  |
| harness/docs/game.md | 41 | 41 | 25 | 25 |  |
| harness/docs/gang.md | 4 | 4 | 1 | 1 |  |
| harness/docs/jobs.md | 5 | 5 | 3 | 3 |  |
| harness/docs/mobile.md | 2 | 2 | 0 | 0 |  |
| harness/docs/moto.md | 8 | 8 | 11 | 11 |  |
| harness/docs/moves.md | 6 | 6 | 1 | 1 |  |
| harness/docs/pad.md | 5 | 5 | 3 | 3 |  |
| harness/docs/patrol.md | 3 | 3 | 0 | 0 |  |
| harness/docs/plant.md | 7 | 7 | 2 | 2 |  |
| harness/docs/playthrough.md | 6 | 6 | 0 | 0 |  |
| harness/docs/prejudice.md | 4 | 4 | 1 | 1 |  |
| harness/docs/record.md | 5 | 5 | 1 | 1 |  |
| harness/docs/site.md | 8 | 8 | 2 | 1 | town::site_spots |
| harness/docs/stealth.md | 6 | 6 | 4 | 4 |  |
| harness/docs/story.md | 18 | 18 | 0 | 0 |  |
| docs/story/actions.md | 15 | 13 | 22 | 22 | story/director/bed.rs, story/director/camera.rs |
| docs/story/cuts.md | 1 | 1 | 0 | 0 |  |
| docs/story/days.md | 6 | 6 | 2 | 2 |  |
| docs/story/narrators.md | 3 | 3 | 2 | 2 |  |
| docs/story/performance.md | 4 | 4 | 0 | 0 |  |
| docs/story/runtime.md | 6 | 6 | 6 | 6 |  |
| docs/story/sight.md | 3 | 3 | 0 | 0 |  |

Overall: 478/493 path refs and 338/341 symbol refs resolve (97.8%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 399 code files (165402 lines): 0. `#[allow(dead_code|unused)]`: 2 (core/src/render.rs 1, map/src/footing.rs 1).
"<NAME> HOOK" comments marking where a feature is wired into shared files: 178 in 34 files (render/people.rs 24, sim.rs 16, fight.rs 12, app.rs 11, sim/people.rs 10, render.rs 9, sim/cars.rs 9, animals.rs 7, gang.rs 6, story/director/stage.rs 6).

### include_bytes!/include_str! (compile-time coupling to data files)

75 includes; by top directory of the target: {'harness/': 3, 'core/': 4, 'executor-wasm/': 3, 'map/': 14, 'story/': 31, 'voice/': 2, 'game/': 18}. Files including: {'core/src/app/tests.rs': 5, 'core/src/js.rs': 4, 'core/src/prejudice.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 29, 'core/src/story/mouth.rs': 4, 'map/src/meshgen.rs': 15, 'map/src/plan.rs': 10, 'map/src/roads.rs': 1, 'map/src/roads/hill.rs': 1, 'map/src/roads/tests.rs': 1, 'webgpu/src/character.rs': 1, 'webgpu/src/grade.rs': 2}

### cfg switches

test: 167, feature="embed-models": 6, target_arch="wasm32": 3
