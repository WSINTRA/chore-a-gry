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

**Overall (weighted): 7.6 / 10**

| dimension | weight % | score | inputs -> sub-scores |
|---|---|---|---|
| 1 Module dependency structure | 15 | 8.1 | largest component cycle 5/73 -> 10.0; mutual component pairs 4 -> 8.4; component graph density 0.09 -> 9.5; core modules used per client [10] -> 4.5 |
| 2 Cohesion | 12 | 4.8 | code in files >1000 lines 21% -> 8.1; Sim methods 231 in 34 files -> 0.9; largest file 2234 code lines -> 5.5 |
| 3 API surface and encapsulation | 15 | 8.9 | pub share of all struct fields 13% -> 10.0; external writes to Sim fields 195 from 80 files -> 8.1; top-level items pub 26% -> 10.0; string contracts: 4 mismatches, schema-checked: yes -> 8.0 |
| 4 Change coupling (history) | 15 | 8.1 | hub files per merge 1.8/9 (the last 30 merges) -> 10.0; core commits also touching harness code / page 24% -> 5.8; busiest file in 16% of commits -> 7.6; top code merge hotspot in 16% of merges -> 9.1; median files per commit 5 -> 7.8 |
| 5 Client contract | 10 | 9.3 | core commits touching WebGPU client 6% -> 9.6; core items imported by the client and tools 42 -> 8.3; contract tests (gfx, app::tests::mirror) 7 -> 10.0 |
| 6 Complexity | 8 | 5.9 | p90 function length 45 -> 7.9; core functions >100 lines 68 -> 0.0; core functions >50 decision points 11 -> 8.3; literals per named const 14:1 -> 7.5 |
| 7 Tests as a safety net | 12 | 7.7 | code in modules without tests 22% -> 8.1; end-to-end share of unit tests 50% -> 6.7; tests per kLOC 8.7 -> 5.8; harness checks 3327, deterministic stepping: yes -> 10.0 |
| 8 Duplication | 5 | 8.8 | exact clone lines 1.9% -> 9.2; renamed clone lines 4.0% -> 8.4 |
| 9 Docs and hygiene | 5 | 9.3 | doc code refs resolving 98.8% -> 9.4; TODO/FIXME 0 -> 10.0; dead-code allows 2 -> 9.3; harness/README.md changed on both sides of 20% of merges -> 8.6 |
| 10 Build/asset/parallel-work factors | 3 | 1.6 | largest core crate (chore_core; chore_core 52834, chore_map 40156) 52834 code lines in one compilation unit -> 0.0; core include_bytes! into game/assets 20 -> 3.3 |

Beyond the floor (sub-scores at 0, which the overall score no longer follows): core functions >100 lines 68 (0 from 60); largest core crate (chore_core; chore_core 52834, chore_map 40156) 52834 code lines in one compilation unit (0 from 50000)

## Module graph (generated by modgraph.py)

Components (top-level modules): 74; component edges: 473; density 0.09
File modules: 321; file edges: 1655

### Components: fan-in / fan-out / instability

| component | LOC (incl tests) | Ca | Ce | I | items used by others | depends on |
|---|---|---|---|---|---|---|
| math | 204 | 43 | 0 | 0.0 | 16 |  |
| sim | 17886 | 40 | 17 | 0.3 | 141 | compare, coats, boxing, gesture, math, sun, plan, footing, look, matchday, docks, meshgen, ragdoll, grid, world, town, roads |
| feature | 198 | 34 | 3 | 0.08 | 6 | sim, js, json |
| roads | 8489 | 32 | 5 | 0.14 | 91 | math, plan, tex, grid, terrain |
| footing | 591 | 24 | 3 | 0.11 | 10 | world, town, roads |
| js | 376 | 21 | 0 | 0.0 | 57 |  |
| world | 1075 | 21 | 7 | 0.25 | 18 | coats, math, plan, meshgen, grid, terrain, roads |
| grid | 25 | 19 | 0 | 0.0 | 5 |  |
| town | 29871 | 15 | 11 | 0.42 | 56 | gfx, coats, math, plan, meshgen, docks, grid, tex, signfont, world, roads |
| gesture | 1827 | 14 | 6 | 0.3 | 72 | gfx, math, models, face, meshgen, varder |
| compare | 207 | 11 | 0 | 0.0 | 4 |  |
| fight | 3172 | 11 | 13 | 0.54 | 22 | compare, sim, boxing, gesture, math, footing, face, feature, ragdoll, grid, world, jobs, roads |
| look | 468 | 11 | 1 | 0.08 | 12 | tex |
| meshgen | 1798 | 10 | 5 | 0.33 | 28 | gfx, math, models, look, tex |
| coats | 236 | 9 | 0 | 0.0 | 10 |  |
| gfx | 620 | 9 | 3 | 0.25 | 13 | tex, meshgen, math |
| jobs | 3560 | 9 | 9 | 0.5 | 17 | sim, math, footing, look, feature, grid, world, town, roads |
| boxing | 4555 | 8 | 5 | 0.38 | 50 | compare, math, models, look, ragdoll |
| animals | 1347 | 7 | 8 | 0.53 | 10 | sim, coats, math, town, grid, world, jobs, roads |
| tex | 8633 | 7 | 4 | 0.36 | 78 | coats, signfont, meshgen, math |
| json | 109 | 6 | 0 | 0.0 | 3 |  |
| sun | 31 | 6 | 0 | 0.0 | 2 |  |
| face | 692 | 5 | 3 | 0.38 | 11 | gfx, meshgen, math |
| gang | 1248 | 5 | 9 | 0.64 | 15 | sim, boxing, math, footing, feature, grid, fight, world, roads |
| models | 408 | 5 | 2 | 0.29 | 28 | meshgen, math |
| plan | 538 | 5 | 1 | 0.17 | 10 | grid |
| ragdoll | 742 | 5 | 4 | 0.44 | 9 | world, models, footing, math |
| daytime | 144 | 4 | 1 | 0.2 | 6 | sun |
| docks | 529 | 4 | 4 | 0.5 | 33 | world, sun, math, roads |
| prejudice | 764 | 4 | 8 | 0.67 | 11 | sim, math, gang, footing, feature, grid, fight, roads |
| matchday | 253 | 3 | 5 | 0.62 | 6 | gesture, math, footing, town, roads |
| record | 526 | 3 | 5 | 0.62 | 7 | sim, json, feature, fight, prejudice |
| render | 12310 | 3 | 42 | 0.93 | 11 | compare, fx, boxing, models, sun, signals, docks, grid, eggs, roads, gfx, sim, coats, gesture, footing, face, look, tex, act, world, jobs, prejudice, daytime, strays, matchday, site, meshgen, feature, signfont, clocks, beasts, math, gang, ride, animals, cob, varder, ragdoll, stealth, fight, derby, town |
| signfont | 366 | 3 | 0 | 0.0 | 5 |  |
| site | 494 | 3 | 12 | 0.8 | 3 | sim, math, footing, animals, look, feature, js, grid, stealth, fight, world, town |
| stealth | 1645 | 3 | 11 | 0.79 | 8 | sim, boxing, math, gang, footing, animals, docks, feature, fight, world, roads |
| varder | 139 | 3 | 3 | 0.5 | 25 | world, math, roads |
| act | 80 | 2 | 1 | 0.33 | 5 | math |
| busker | 133 | 2 | 6 | 0.75 | 2 | sim, gesture, feature, js, grid, roads |
| clocks | 255 | 2 | 7 | 0.78 | 6 | sim, math, feature, js, world, busker, town |
| cob | 877 | 2 | 9 | 0.82 | 5 | compare, sim, json, gesture, math, animals, feature, js, jobs |
| derby | 1267 | 2 | 7 | 0.78 | 9 | sim, gesture, math, footing, feature, js, roads |
| driven | 306 | 2 | 3 | 0.6 | 4 | sim, gesture, roads |
| eggs | 1942 | 2 | 13 | 0.87 | 6 | sim, boxing, gesture, math, footing, look, feature, ragdoll, js, grid, fight, town, roads |
| fx | 821 | 2 | 5 | 0.71 | 4 | gfx, sim, math, footing, world |
| ride | 456 | 2 | 1 | 0.33 | 5 | sim |
| ride_on | 368 | 2 | 7 | 0.78 | 4 | sim, gang, daytime, feature, fight, jobs, roads |
| signals | 59 | 2 | 4 | 0.67 | 9 | feature, sim, js, roads |
| story | 11406 | 2 | 20 | 0.91 | 5 | compare, boxing, roads, sim, gesture, json, record, footing, look, face, js, act, world, jobs, feature, driven, math, animals, varder, fight |
| strays | 1528 | 2 | 8 | 0.8 | 9 | sim, math, sun, animals, feature, grid, world, roads |
| terrain | 126 | 2 | 3 | 0.6 | 4 | grid, plan, math |
| beasts | 1910 | 1 | 8 | 0.89 | 29 | gfx, compare, coats, math, render, footing, meshgen, tex |
| carrying | 107 | 1 | 4 | 0.8 | 1 | feature, sim, footing, roads |
| cattle_grid | 387 | 1 | 5 | 0.83 | 1 | compare, sim, feature, town, roads |
| courses | 548 | 1 | 2 | 0.67 | 7 | footing, roads |
| dev | 140 | 1 | 3 | 0.75 | 1 | feature, sim, js |
| farmyard | 434 | 1 | 7 | 0.88 | 1 | sim, math, feature, js, grid, town, roads |
| firsts | 158 | 1 | 4 | 0.8 | 2 | feature, sim, jobs, math |
| garden | 170 | 1 | 5 | 0.83 | 1 | sim, gesture, matchday, feature, js |
| moveset | 49 | 1 | 2 | 0.67 | 1 | feature, sim |
| onhome | 167 | 1 | 4 | 0.8 | 1 | feature, compare, sim, daytime |
| plant | 209 | 1 | 5 | 0.83 | 1 | sim, feature, js, grid, town |
| proficiency | 930 | 1 | 7 | 0.88 | 1 | sim, math, feature, js, world, town, roads |
| puppets | 213 | 1 | 5 | 0.83 | 1 | sim, gesture, math, footing, face |
| races | 482 | 1 | 8 | 0.89 | 1 | courses, sim, math, footing, feature, js, world, roads |
| radio | 54 | 1 | 6 | 0.86 | 1 | sim, json, story, feature, js, roads |
| scooters | 167 | 1 | 6 | 0.86 | 2 | sim, math, footing, look, feature, js |
| scramblers | 916 | 1 | 13 | 0.93 | 4 | sim, boxing, math, footing, look, site, feature, js, grid, fight, world, town, roads |
| trotshow | 248 | 1 | 7 | 0.88 | 2 | sim, gesture, math, render, footing, feature, js |
| trotting | 2419 | 1 | 13 | 0.93 | 3 | compare, sim, ride_on, coats, gesture, math, record, footing, feature, js, prejudice, jobs, roads |
| weather | 110 | 1 | 2 | 0.67 | 1 | gfx, math |
| (map) | 27 | 0 | 0 | 0.0 | 0 |  |
| (root) | 83 | 0 | 0 | 0.0 | 0 |  |
| app | 1889 | 0 | 53 | 1.0 | 0 | compare, fx, dev, trotshow, carrying, sun, weather, story, signals, radio, scooters, eggs, roads, gfx, sim, coats, plant, json, ride_on, record, trotting, footing, render, look, js, firsts, world, moveset, busker, jobs, prejudice, garden, daytime, strays, farmyard, puppets, site, feature, cattle_grid, driven, clocks, scramblers, gang, ride, onhome, animals, cob, stealth, fight, derby, proficiency, town, races |

### Cycles

Component-level strongly connected components (size>1): 2
- size 5: gfx, look, meshgen, models, tex
- size 2: beasts, render

Mutual (two-way) component pairs: 4 (items used each way; the thin direction is the cheap one to cut)

| A | B | A->B items | A->B | B->A items | B->A |
|---|---|---|---|---|---|
| beasts | render | 6 | H, Surfs, mesh_node, parts_surfaces, pivot, set | 29 | DOG_SOLES, DogMood, DogWhole, HORSE_SOLES, HorseAnim, HorseGfx, HorsePoints, Rig |
| gfx | meshgen | 1 | MeshData | 3 | Light, Mesh, WaterKind |
| meshgen | models | 1 | rest_joints | 3 | Geo, Parts, pal_uv |
| meshgen | tex | 12 | S, Src, T_BUS, T_MOTO, T_PICKUP, T_QUAD, T_TRACTOR, T_TRAILER | 1 | MODEL_TEX |

File-level SCCs (size>1): 14
- size 18: gfx, look, meshgen, models, tex, tex::allot, tex::decals, tex::dial, tex::fronts, tex::garage, tex::hedge, tex::limestone, tex::newbuild, tex::softtrees, tex::superstore, tex::townhall, tex::verge, tex::works
- size 6: roads, roads::build, roads::hill, roads::layout, roads::patterns, roads::sites
- size 2: roads::ground, roads::ground::meet
- size 4: gesture, gesture::matchday, gesture::tend, gesture::varder
- size 74: town, town::camp, town::clocks, town::dress, town::drystone, town::far, town::farm, town::furniture, town::gatehouse, town::graph, town::graph::edges, town::graph::forks, town::graph::humps, town::graph::lxing, town::graph::nodes, town::graph::roadside, town::hedge, town::layers, town::newbuild, town::newbuild::house, town::newbuild::yard, town::places, town::places::allot, town::places::busstation, town::places::camp, town::places::cemetery, town::places::chippy, town::places::church, town::places::clocks, town::places::coursing, town::places::enginehouse, town::places::fair, town::places::farm, town::places::field, town::places::folly, town::places::football, town::places::gasworks, town::places::gate, town::places::green, town::places::grid, town::places::harbour, town::places::hide, town::places::horses, town::places::kind, town::places::market, town::places::mast, town::places::newbuild, town::places::phonebox, town::places::pier, town::places::postoffice, town::places::power, town::places::prison, town::places::school, town::places::scrapyard, town::places::shops, town::places::spire, town::places::station, town::places::supermarket, town::places::townhall, town::places::trig, town::places::viaduct, town::places::warehouse, town::places::wayside, town::plant, town::quarry, town::rock, town::shopfronts, town::signs, town::sitepave, town::stadium, town::station, town::superstore, town::water, town::works
- size 9: boxing, boxing::aim, boxing::buffer, boxing::footwork, boxing::mind, boxing::tells, boxing::tune, boxing::wear, boxing::winded
- size 16: sim, sim::bus, sim::crowd, sim::cue, sim::graph, sim::guest, sim::horsebox, sim::mine, sim::parking, sim::people, sim::pops, sim::posing, sim::progress, sim::rescue, sim::rngs, sim::scooter
- size 3: jobs, jobs::labour, jobs::run
- size 5: story, story::director, story::director::bed, story::director::camera, story::director::days
- size 2: sim::moto, sim::moto::thrown
- size 2: derby, derby::round
- size 26: beasts, render, render::cars, render::clocks, render::derby, render::doors, render::drive, render::eggs, render::eggs::arcade, render::far, render::farmgfx, render::fightgfx, render::folk, render::held, render::motos, render::moves, render::people, render::pickglow, render::scooters, render::signals, render::sitegfx, render::stealthgfx, render::strays, render::tack, render::telly, render::vardergfx
- size 2: trotting, trotting::game
- size 3: app, app::perf, app::photo

### File modules

| module | LOC | Ca | Ce | I |
|---|---|---|---|---|
| roads | 1119 | 117 | 2 | 0.02 |
| sim | 1847 | 110 | 21 | 0.16 |
| math | 204 | 104 | 0 | 0.0 |
| town | 1951 | 99 | 22 | 0.18 |
| roads::layout | 1210 | 49 | 7 | 0.12 |
| meshgen | 1798 | 48 | 5 | 0.09 |
| town::places | 535 | 48 | 44 | 0.48 |
| footing | 591 | 46 | 5 | 0.1 |
| world | 1075 | 40 | 10 | 0.2 |
| feature | 198 | 38 | 3 | 0.07 |
| tex | 2644 | 37 | 15 | 0.29 |
| grid | 25 | 35 | 0 | 0.0 |
| gesture | 997 | 33 | 8 | 0.2 |
| gfx | 530 | 31 | 3 | 0.09 |
| render | 1807 | 27 | 46 | 0.63 |
| compare | 207 | 26 | 0 | 0.0 |
| town::graph | 540 | 25 | 18 | 0.42 |
| boxing | 1444 | 22 | 11 | 0.33 |
| js | 376 | 22 | 0 | 0.0 |
| look | 468 | 22 | 1 | 0.04 |
| town::far | 406 | 20 | 13 | 0.39 |
| jobs | 1544 | 19 | 11 | 0.37 |
| fight | 3172 | 18 | 25 | 0.58 |
| roads::ground | 2079 | 18 | 5 | 0.22 |
| story::director | 1481 | 14 | 15 | 0.52 |
| animals | 1347 | 12 | 10 | 0.45 |
| coats | 236 | 12 | 0 | 0.0 |
| face | 692 | 11 | 3 | 0.21 |
| docks | 529 | 10 | 4 | 0.29 |
| boxing::tune | 401 | 9 | 2 | 0.18 |
| models | 408 | 9 | 2 | 0.18 |
| sim::scooter | 393 | 9 | 6 | 0.4 |
| gang | 1248 | 8 | 12 | 0.6 |
| record | 526 | 8 | 5 | 0.38 |
| roads::signals | 441 | 8 | 2 | 0.2 |
| roads::sites | 158 | 8 | 1 | 0.11 |
| sim::crowd | 1077 | 8 | 15 | 0.65 |
| sim::horsebox | 336 | 8 | 3 | 0.27 |
| json | 109 | 6 | 0 | 0.0 |
| ragdoll::fall | 486 | 6 | 2 | 0.25 |
| roads::spots | 196 | 6 | 2 | 0.25 |
| sim::bus | 166 | 6 | 5 | 0.45 |
| sim::dumper | 182 | 6 | 1 | 0.14 |
| sun | 31 | 6 | 0 | 0.0 |
| town::newbuild | 629 | 6 | 4 | 0.4 |
| town::softclocks | 317 | 6 | 3 | 0.33 |
| daytime | 144 | 5 | 1 | 0.17 |
| derby | 256 | 5 | 5 | 0.5 |
| driven | 306 | 5 | 3 | 0.38 |
| plan | 538 | 5 | 1 | 0.17 |
| prejudice | 764 | 5 | 9 | 0.64 |
| roads::hill | 370 | 5 | 3 | 0.38 |
| stealth | 1645 | 5 | 12 | 0.71 |
| story::data | 1779 | 5 | 3 | 0.38 |
| strays | 1528 | 5 | 9 | 0.64 |
| terrain | 126 | 5 | 3 | 0.38 |
| tex::hedge | 570 | 5 | 1 | 0.17 |
| town::farm | 1679 | 5 | 6 | 0.55 |
| varder | 139 | 5 | 3 | 0.38 |
| cob | 467 | 4 | 13 | 0.76 |
| ride | 456 | 4 | 1 | 0.2 |
| signfont | 366 | 4 | 0 | 0.0 |
| sim::moto | 515 | 4 | 9 | 0.69 |
| sim::moves | 1684 | 4 | 6 | 0.6 |
| sim::tractor | 116 | 4 | 1 | 0.2 |
| site | 494 | 4 | 13 | 0.76 |
| trotting | 371 | 4 | 9 | 0.69 |
| trotting::course | 127 | 4 | 2 | 0.33 |
| app | 741 | 3 | 28 | 0.9 |
| beasts | 1349 | 3 | 10 | 0.77 |
| boxing::aim | 355 | 3 | 3 | 0.5 |
| boxing::tells | 164 | 3 | 3 | 0.5 |
| boxing::wear | 118 | 3 | 3 | 0.5 |
| clocks | 255 | 3 | 7 | 0.7 |
| cob::keep | 301 | 3 | 0 | 0.0 |
| eggs | 200 | 3 | 7 | 0.7 |
| eggs::arcade | 1051 | 3 | 9 | 0.75 |
| gesture::tend | 335 | 3 | 1 | 0.25 |
| jobs::labour | 235 | 3 | 5 | 0.62 |
| matchday | 253 | 3 | 6 | 0.67 |
| ragdoll | 256 | 3 | 4 | 0.57 |
| render::drive | 229 | 3 | 5 | 0.62 |
| render::eggs | 454 | 3 | 14 | 0.82 |
| render::motos | 603 | 3 | 6 | 0.67 |
| render::scooters | 110 | 3 | 5 | 0.62 |
| roads::named | 111 | 3 | 1 | 0.25 |
| scramblers | 916 | 3 | 14 | 0.82 |
| sim::quad | 126 | 3 | 1 | 0.25 |
| sim::trailer | 222 | 3 | 3 | 0.5 |
| story | 571 | 3 | 6 | 0.67 |
| tex::newbuild | 606 | 3 | 2 | 0.4 |
| town::drystone | 449 | 3 | 3 | 0.5 |
| town::furniture | 547 | 3 | 4 | 0.57 |
| town::graph::edges | 851 | 3 | 6 | 0.67 |
| town::hedge | 877 | 3 | 6 | 0.67 |
| town::layers | 243 | 3 | 3 | 0.5 |
| town::shopfronts | 211 | 3 | 4 | 0.57 |
| town::signs | 399 | 3 | 9 | 0.75 |
| act | 80 | 2 | 1 | 0.33 |
| beasts::hooves | 413 | 2 | 3 | 0.6 |
| beasts::tended | 148 | 2 | 2 | 0.5 |
| boxing::buffer | 224 | 2 | 2 | 0.5 |
| boxing::contact | 374 | 2 | 5 | 0.71 |
| boxing::footwork | 226 | 2 | 3 | 0.6 |
| boxing::mind | 487 | 2 | 3 | 0.6 |
| boxing::winded | 137 | 2 | 3 | 0.6 |
| busker | 133 | 2 | 7 | 0.78 |
| cob::feel | 64 | 2 | 3 | 0.6 |
| derby::arena | 99 | 2 | 3 | 0.6 |
| eggs::mushroom | 137 | 2 | 4 | 0.67 |
| firsts | 158 | 2 | 4 | 0.67 |
| fx | 821 | 2 | 5 | 0.71 |
| render::animq | 670 | 2 | 6 | 0.75 |
| render::blend | 1194 | 2 | 2 | 0.5 |
| render::cars | 831 | 2 | 8 | 0.8 |
| render::folk | 311 | 2 | 7 | 0.78 |
| render::people | 2147 | 2 | 20 | 0.91 |
| ride_on | 368 | 2 | 7 | 0.78 |
| roads::build | 785 | 2 | 1 | 0.33 |
| roads::bus | 136 | 2 | 2 | 0.5 |
| roads::humps | 236 | 2 | 2 | 0.5 |
| scooters | 167 | 2 | 7 | 0.78 |
| signals | 59 | 2 | 5 | 0.71 |
| sim::graph | 656 | 2 | 8 | 0.8 |
| sim::parking | 639 | 2 | 9 | 0.82 |
| sim::pickup | 39 | 2 | 1 | 0.33 |
| tex::allot | 551 | 2 | 1 | 0.33 |
| tex::fronts | 1100 | 2 | 2 | 0.5 |
| tex::garage | 482 | 2 | 2 | 0.5 |
| tex::townhall | 350 | 2 | 3 | 0.6 |
| tex::verge | 361 | 2 | 2 | 0.5 |
| town::camp | 461 | 2 | 5 | 0.71 |
| town::dress | 141 | 2 | 7 | 0.78 |
| town::graph::forks | 306 | 2 | 2 | 0.5 |
| town::graph::lxing | 295 | 2 | 3 | 0.6 |
| town::mushrooms | 67 | 2 | 8 | 0.8 |
| town::newbuild::house | 994 | 2 | 6 | 0.75 |
| town::places::trig | 122 | 2 | 4 | 0.67 |
| town::quarry | 451 | 2 | 7 | 0.78 |
| town::sitepave | 341 | 2 | 4 | 0.67 |
| town::station | 500 | 2 | 6 | 0.75 |
| town::water | 96 | 2 | 2 | 0.5 |
| town::works | 572 | 2 | 3 | 0.6 |
| trotshow | 248 | 2 | 7 | 0.78 |
| trotting::gait | 165 | 2 | 1 | 0.33 |
| trotting::game | 493 | 2 | 12 | 0.86 |
| trotting::panda | 224 | 2 | 4 | 0.67 |
| trotting::rival | 276 | 2 | 5 | 0.71 |
| app::features | 69 | 1 | 32 | 0.97 |
| app::perf | 43 | 1 | 1 | 0.5 |
| app::photo | 119 | 1 | 4 | 0.8 |
| app::systems | 144 | 1 | 23 | 0.96 |
| boxing::bottle | 49 | 1 | 2 | 0.67 |
| boxing::ring | 416 | 1 | 1 | 0.5 |
| boxing::weight | 160 | 1 | 3 | 0.75 |
| carrying | 107 | 1 | 4 | 0.8 |
| cattle_grid | 387 | 1 | 5 | 0.83 |
| cob::card | 45 | 1 | 2 | 0.67 |
| courses | 548 | 1 | 2 | 0.67 |
| derby::round | 824 | 1 | 7 | 0.88 |
| derby::tally | 88 | 1 | 2 | 0.67 |
| dev | 140 | 1 | 3 | 0.75 |
| eggs::genie | 393 | 1 | 5 | 0.83 |
| eggs::yardman | 161 | 1 | 6 | 0.86 |
| farmyard | 434 | 1 | 12 | 0.92 |
| garden | 170 | 1 | 6 | 0.86 |
| gesture::matchday | 190 | 1 | 2 | 0.67 |
| gesture::varder | 305 | 1 | 2 | 0.67 |
| jobs::run | 746 | 1 | 4 | 0.8 |
| moveset | 49 | 1 | 2 | 0.67 |
| onhome | 167 | 1 | 4 | 0.8 |
| plant | 209 | 1 | 6 | 0.86 |
| proficiency | 930 | 1 | 8 | 0.89 |
| puppets | 213 | 1 | 5 | 0.83 |
| races | 482 | 1 | 9 | 0.9 |
| radio | 54 | 1 | 6 | 0.86 |
| render::clocks | 158 | 1 | 5 | 0.83 |
| render::derby | 398 | 1 | 5 | 0.83 |
| render::doors | 76 | 1 | 3 | 0.75 |
| render::eggs::arcade | 250 | 1 | 4 | 0.8 |
| render::far | 592 | 1 | 4 | 0.8 |
| render::farmgfx | 177 | 1 | 8 | 0.89 |
| render::fightgfx | 201 | 1 | 7 | 0.88 |
| render::held | 66 | 1 | 3 | 0.75 |
| render::moves | 272 | 1 | 7 | 0.88 |
| render::pickglow | 124 | 1 | 2 | 0.67 |
| render::signals | 160 | 1 | 4 | 0.8 |
| render::sitegfx | 33 | 1 | 3 | 0.75 |
| render::stealthgfx | 101 | 1 | 4 | 0.8 |
| render::strays | 96 | 1 | 5 | 0.83 |
| render::tack | 202 | 1 | 7 | 0.88 |
| render::telly | 213 | 1 | 6 | 0.86 |
| render::vardergfx | 323 | 1 | 3 | 0.75 |
| roads::ground::meet | 257 | 1 | 1 | 0.5 |
| roads::patterns | 875 | 1 | 5 | 0.83 |
| sim::carry | 939 | 1 | 3 | 0.75 |
| sim::cue | 781 | 1 | 4 | 0.8 |
| sim::doors | 274 | 1 | 2 | 0.67 |
| sim::guest | 101 | 1 | 2 | 0.67 |
| sim::mine | 151 | 1 | 1 | 0.5 |
| sim::moto::thrown | 89 | 1 | 2 | 0.67 |
| sim::parts | 100 | 1 | 0 | 0.0 |
| sim::people | 1472 | 1 | 7 | 0.88 |
| sim::pops | 419 | 1 | 2 | 0.67 |
| sim::posing | 40 | 1 | 2 | 0.67 |
| sim::progress | 213 | 1 | 1 | 0.5 |
| sim::rescue | 68 | 1 | 2 | 0.67 |
| sim::rngs | 86 | 1 | 2 | 0.67 |
| story::check | 1123 | 1 | 5 | 0.83 |
| story::director::act | 610 | 1 | 6 | 0.86 |
| story::director::bed | 474 | 1 | 4 | 0.8 |
| story::director::camera | 590 | 1 | 7 | 0.88 |
| story::director::cut | 606 | 1 | 9 | 0.9 |
| story::director::days | 887 | 1 | 2 | 0.67 |
| story::gen | 688 | 1 | 3 | 0.75 |
| story::mouth | 290 | 1 | 1 | 0.5 |
| tex::decals | 505 | 1 | 2 | 0.67 |
| tex::dial | 194 | 1 | 2 | 0.67 |
| tex::limestone | 239 | 1 | 2 | 0.67 |
| tex::softtrees | 167 | 1 | 2 | 0.67 |
| tex::superstore | 529 | 1 | 2 | 0.67 |
| tex::works | 335 | 1 | 1 | 0.5 |
| town::clocks | 330 | 1 | 5 | 0.83 |
| town::gatehouse | 384 | 1 | 3 | 0.75 |
| town::graph::humps | 165 | 1 | 4 | 0.8 |
| town::graph::nodes | 513 | 1 | 1 | 0.5 |
| town::graph::roadside | 779 | 1 | 10 | 0.91 |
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
| town::places::grid | 130 | 1 | 6 | 0.86 |
| town::places::harbour | 26 | 1 | 4 | 0.8 |
| town::places::hide | 44 | 1 | 6 | 0.86 |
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
| town::places::townhall | 286 | 1 | 9 | 0.9 |
| town::places::viaduct | 58 | 1 | 7 | 0.88 |
| town::places::warehouse | 24 | 1 | 3 | 0.75 |
| town::places::wayside | 350 | 1 | 8 | 0.89 |
| town::plant | 191 | 1 | 3 | 0.75 |
| town::pubs | 404 | 1 | 5 | 0.83 |
| town::rock | 612 | 1 | 7 | 0.88 |
| town::stadium | 773 | 1 | 7 | 0.88 |
| town::superstore | 351 | 1 | 3 | 0.75 |
| trotting::moments | 298 | 1 | 4 | 0.8 |
| trotting::stake | 116 | 1 | 0 | 0.0 |
| weather | 110 | 1 | 2 | 0.67 |
| (lib) | 83 | 0 | 0 | 0.0 |
| (map) | 27 | 0 | 0 | 0.0 |
| app::commands | 773 | 0 | 17 | 1.0 |
| gfx::mirror | 90 | 0 | 2 | 1.0 |
| jobs::catalog | 1035 | 0 | 4 | 1.0 |
| render::lights | 43 | 0 | 2 | 1.0 |
| render::traps | 469 | 0 | 12 | 1.0 |
| roads::picture | 516 | 0 | 6 | 1.0 |
| sim::camera | 543 | 0 | 5 | 1.0 |
| sim::camp_tests | 209 | 0 | 4 | 1.0 |
| sim::cars | 1610 | 0 | 17 | 1.0 |
| sim::hazards | 774 | 0 | 5 | 1.0 |
| sim::hunt | 89 | 0 | 1 | 1.0 |
| sim::known | 208 | 0 | 1 | 1.0 |
| sim::moto::mount | 445 | 0 | 1 | 1.0 |
| sim::police | 356 | 0 | 2 | 1.0 |
| sim::rig | 35 | 0 | 1 | 1.0 |
| sim::shown | 31 | 0 | 1 | 1.0 |
| sim::struck | 88 | 0 | 2 | 1.0 |
| sim::systems | 267 | 0 | 1 | 1.0 |
| sim::trap_feel | 121 | 0 | 2 | 1.0 |
| sim::verbs | 179 | 0 | 2 | 1.0 |
| sim::way | 200 | 0 | 2 | 1.0 |
| story::director::dip | 211 | 0 | 1 | 1.0 |
| story::director::jump | 529 | 0 | 7 | 1.0 |
| story::director::resume | 59 | 0 | 1 | 1.0 |
| story::director::sight | 558 | 0 | 8 | 1.0 |
| story::director::stage | 860 | 0 | 9 | 1.0 |
| story::director::walks | 90 | 0 | 1 | 1.0 |
| town::docks | 585 | 0 | 4 | 1.0 |
| town::graph::areas | 107 | 0 | 4 | 1.0 |
| town::graph::bridges | 433 | 0 | 2 | 1.0 |
| town::graph::fields | 494 | 0 | 3 | 1.0 |
| town::graph::paths | 140 | 0 | 1 | 1.0 |
| town::graph::plots | 229 | 0 | 2 | 1.0 |
| town::graph::rails | 112 | 0 | 2 | 1.0 |
| town::graph::shore | 185 | 0 | 4 | 1.0 |
| town::graph::sites | 74 | 0 | 1 | 1.0 |
| town::graph::terrain | 568 | 0 | 4 | 1.0 |
| town::graph::viaducts | 149 | 0 | 2 | 1.0 |
| town::newbuild::spots | 208 | 0 | 1 | 1.0 |
| town::places::kit | 165 | 0 | 6 | 1.0 |
| town::places::pub | 29 | 0 | 5 | 1.0 |
| town::solid_tests | 316 | 0 | 6 | 1.0 |
| trotting::match_tests | 349 | 0 | 5 | 1.0 |

### Clients -> chore_core

- **webgpu**: `(root)` (1: nalgebra); `app` (1: App); `daytime` (1: dark); `fx` (1: WIND_DIR); `gfx` (10: Changes, Light, LightKind, Mat, Node, Scene, Skin, Sprite, SpriteKind, WaterKind); `js` (2: loading, ready); `math` (1: V3); `meshgen` (6: MODEL_FILES, MeshData, car_json_files, palette_rgba, provide_car_json, provide_model); `sun` (2: DEFAULT_HOUR, sun_at); `tex` (17: T_BURNT, T_COUNT, T_HEDGEROW, T_PLAYER, T_TREES, T_WATER, cuts, find, generate, generated_rough, is_car, mean_colour...)

### Client files -> core modules

- webgpu/src/character.rs: tex(1)
- webgpu/src/fire.rs: fx(1), gfx(2)
- webgpu/src/grass.rs: gfx(1), meshgen(1), tex(1)
- webgpu/src/lib.rs: app(1), gfx(2), js(2), meshgen(4), tex(3)
- webgpu/src/lights.rs: gfx(2)
- webgpu/src/mats.rs: gfx(2), meshgen(1), tex(13)
- webgpu/src/mirror.rs: (root)(1), gfx(5), math(1), meshgen(1), tex(1)
- webgpu/src/sky.rs: daytime(1), sun(2), tex(2)
- webgpu/src/surfaces.rs: gfx(1), tex(4)
- webgpu/src/water.rs: gfx(1)

## API surface (generated by surface.py)

Top-level items: 435 pub, 1240 private/pub(crate) (26% pub). Methods/assoc: 1157 pub, 4911 private (19% pub).
pub items (incl. methods) never named in any other file: 145.
Struct fields in core: 3859; pub: 485 in 100 structs with pub fields (13%).

| module | pub items | pub(crate) | private | pub methods | private methods | pub never used outside file |
|---|---|---|---|---|---|---|
| js | 19 | 0 | 1 | 78 | 4 | 0 |
| roads | 18 | 2 | 1 | 65 | 12 | 3 |
| meshgen | 16 | 3 | 33 | 53 | 26 | 8 |
| tex | 19 | 50 | 8 | 35 | 122 | 7 |
| gesture | 14 | 8 | 7 | 37 | 22 | 2 |
| roads::ground | 8 | 1 | 14 | 39 | 56 | 5 |
| world | 15 | 1 | 1 | 30 | 21 | 5 |
| story::data | 24 | 9 | 3 | 20 | 33 | 1 |
| docks | 9 | 9 | 1 | 33 | 8 | 0 |
| look | 7 | 0 | 1 | 31 | 10 | 5 |
| gfx | 14 | 0 | 0 | 22 | 3 | 2 |
| sim::cars | 6 | 3 | 4 | 28 | 36 | 1 |
| coats | 14 | 0 | 0 | 17 | 5 | 12 |
| varder | 13 | 0 | 2 | 17 | 1 | 0 |
| sim::horsebox | 5 | 0 | 6 | 24 | 17 | 8 |
| models | 6 | 0 | 2 | 22 | 2 | 0 |
| plan | 8 | 0 | 1 | 19 | 10 | 3 |
| roads::signals | 8 | 3 | 6 | 18 | 18 | 0 |
| face | 4 | 0 | 14 | 20 | 10 | 1 |
| story::director | 3 | 2 | 6 | 21 | 36 | 0 |
| courses | 8 | 0 | 2 | 16 | 8 | 7 |
| boxing | 5 | 3 | 2 | 18 | 19 | 1 |
| math | 3 | 0 | 0 | 20 | 0 | 0 |
| gesture::tend | 5 | 3 | 7 | 16 | 16 | 3 |
| sim::people | 8 | 1 | 0 | 12 | 31 | 0 |
| roads::layout | 10 | 1 | 1 | 10 | 28 | 0 |
| ragdoll::fall | 3 | 0 | 1 | 15 | 12 | 0 |
| sim::moves | 2 | 11 | 4 | 16 | 34 | 0 |
| footing | 7 | 0 | 10 | 11 | 26 | 0 |
| fight | 3 | 7 | 3 | 14 | 113 | 10 |
| roads::humps | 8 | 0 | 2 | 9 | 4 | 3 |
| sim::scooter | 2 | 0 | 2 | 13 | 16 | 2 |
| roads::spots | 1 | 0 | 0 | 14 | 0 | 0 |
| stealth | 5 | 8 | 1 | 9 | 63 | 3 |
| roads::build | 2 | 0 | 3 | 12 | 15 | 0 |
| animals | 5 | 3 | 3 | 8 | 33 | 0 |
| jobs::catalog | 5 | 3 | 1 | 8 | 44 | 0 |
| sim::trailer | 2 | 2 | 1 | 11 | 5 | 1 |
| roads::hill | 3 | 0 | 0 | 10 | 7 | 1 |
| gesture::matchday | 7 | 0 | 2 | 5 | 13 | 0 |
| record | 3 | 1 | 1 | 9 | 21 | 4 |
| scramblers | 5 | 3 | 6 | 7 | 31 | 6 |
| strays | 7 | 1 | 8 | 5 | 65 | 5 |
| town::newbuild::spots | 1 | 0 | 0 | 10 | 10 | 0 |
| daytime | 1 | 0 | 0 | 9 | 1 | 2 |
| fx | 2 | 0 | 5 | 8 | 25 | 0 |
| gang | 2 | 2 | 4 | 8 | 53 | 0 |
| prejudice | 3 | 2 | 4 | 7 | 28 | 5 |
| sim::moto | 0 | 1 | 6 | 10 | 7 | 5 |
| story::gen | 0 | 0 | 0 | 10 | 9 | 8 |
| ragdoll | 2 | 7 | 2 | 7 | 3 | 0 |
| sim::crowd | 5 | 3 | 2 | 4 | 25 | 1 |
| sim::dumper | 2 | 0 | 1 | 7 | 9 | 2 |
| story::mouth | 0 | 0 | 2 | 9 | 10 | 0 |
| town::pubs | 3 | 0 | 0 | 6 | 13 | 0 |
| sim::carry | 2 | 1 | 1 | 6 | 35 | 0 |
| roads::patterns | 3 | 0 | 7 | 5 | 16 | 0 |
| town::softclocks | 3 | 1 | 1 | 5 | 13 | 0 |
| act | 0 | 0 | 0 | 7 | 0 | 2 |
| app | 1 | 0 | 0 | 6 | 19 | 0 |
| story::check | 2 | 0 | 1 | 5 | 33 | 4 |
| roads::picture | 1 | 0 | 2 | 6 | 11 | 0 |
| signfont | 1 | 0 | 6 | 6 | 13 | 0 |
| town::far | 2 | 0 | 1 | 5 | 8 | 0 |
| sim | 3 | 1 | 0 | 3 | 21 | 0 |
| sim::hazards | 4 | 3 | 1 | 2 | 16 | 0 |
| sim::tractor | 1 | 0 | 1 | 5 | 5 | 0 |
| town | 2 | 1 | 5 | 4 | 121 | 2 |
| derby | 5 | 3 | 0 | 0 | 11 | 0 |
| jobs | 4 | 6 | 3 | 1 | 54 | 0 |
| sim::quad | 1 | 0 | 2 | 4 | 4 | 0 |
| weather | 1 | 0 | 2 | 4 | 1 | 0 |
| grid | 0 | 0 | 0 | 5 | 0 | 0 |
| roads::bus | 2 | 0 | 2 | 3 | 3 | 1 |
| town::graph::fields | 1 | 1 | 0 | 4 | 19 | 0 |
| town::signs | 0 | 0 | 4 | 5 | 10 | 0 |
| driven | 0 | 0 | 0 | 4 | 6 | 0 |
| sim::bus | 0 | 0 | 0 | 4 | 3 | 0 |
| sim::known | 4 | 0 | 0 | 0 | 43 | 0 |
| sim::pickup | 2 | 0 | 0 | 2 | 1 | 0 |
| sim::progress | 1 | 4 | 0 | 3 | 15 | 0 |
| gfx::mirror | 2 | 0 | 0 | 2 | 0 | 1 |
| roads::named | 1 | 0 | 0 | 3 | 1 | 0 |
| town::places::pier | 0 | 1 | 3 | 4 | 26 | 0 |
| puppets | 1 | 1 | 0 | 2 | 1 | 0 |
| render | 1 | 2 | 1 | 2 | 37 | 0 |
| sim::cue | 2 | 16 | 0 | 1 | 15 | 0 |
| sim::moto::mount | 1 | 0 | 1 | 2 | 17 | 0 |
| sim::police | 2 | 1 | 0 | 1 | 9 | 0 |
| sim::posing | 2 | 0 | 0 | 1 | 1 | 1 |
| story::director::cut | 0 | 2 | 0 | 3 | 16 | 0 |
| story::director::jump | 0 | 1 | 0 | 3 | 11 | 0 |
| terrain | 0 | 0 | 0 | 3 | 6 | 0 |
| town::farm | 2 | 2 | 10 | 1 | 59 | 0 |
| town::graph::edges | 0 | 1 | 1 | 3 | 40 | 1 |
| eggs | 2 | 1 | 0 | 0 | 11 | 0 |
| eggs::arcade | 2 | 10 | 12 | 0 | 53 | 0 |
| render::fightgfx | 1 | 0 | 0 | 1 | 8 | 0 |
| render::stealthgfx | 0 | 1 | 0 | 2 | 3 | 0 |
| sim::systems | 0 | 5 | 0 | 2 | 17 | 0 |
| sun | 0 | 0 | 0 | 2 | 2 | 0 |
| town::furniture | 1 | 0 | 5 | 1 | 21 | 0 |
| town::graph | 0 | 1 | 4 | 2 | 15 | 0 |
| town::places::grid | 1 | 0 | 5 | 1 | 6 | 0 |
| town::plant | 1 | 0 | 1 | 1 | 11 | 0 |
| app::commands | 0 | 0 | 0 | 1 | 20 | 0 |
| beasts | 0 | 13 | 13 | 1 | 34 | 0 |
| boxing::aim | 1 | 6 | 11 | 0 | 25 | 0 |
| ride | 0 | 1 | 2 | 1 | 15 | 0 |
| sim::camera | 1 | 1 | 9 | 0 | 19 | 0 |
| sim::doors | 1 | 0 | 0 | 0 | 18 | 0 |
| sim::parking | 0 | 4 | 2 | 1 | 32 | 1 |
| sim::parts | 1 | 0 | 0 | 0 | 5 | 0 |
| sim::rescue | 1 | 0 | 0 | 0 | 2 | 0 |
| sim::way | 0 | 0 | 0 | 1 | 3 | 0 |
| site | 1 | 1 | 6 | 0 | 34 | 0 |
| story | 0 | 1 | 0 | 1 | 20 | 0 |
| story::director::camera | 0 | 2 | 0 | 1 | 27 | 0 |
| story::director::resume | 0 | 0 | 0 | 1 | 2 | 0 |
| story::director::stage | 0 | 2 | 0 | 1 | 26 | 0 |
| roads::sites | 0 | 3 | 1 | 1 | 7 | 0 |
| tex::dial | 0 | 0 | 3 | 1 | 7 | 0 |
| town::camp | 1 | 0 | 1 | 0 | 18 | 0 |
| town::graph::sites | 0 | 0 | 1 | 1 | 5 | 0 |
| town::graph::terrain | 0 | 1 | 2 | 1 | 17 | 0 |
| town::mushrooms | 0 | 0 | 0 | 1 | 2 | 0 |
| town::places::market | 0 | 0 | 0 | 1 | 5 | 0 |
| town::places::wayside | 0 | 0 | 1 | 1 | 24 | 0 |
| town::station | 0 | 0 | 2 | 1 | 25 | 0 |
| town::water | 0 | 0 | 1 | 1 | 5 | 0 |
| app::features | 0 | 0 | 0 | 0 | 1 | 0 |
| app::perf | 0 | 1 | 1 | 0 | 4 | 0 |
| app::photo | 0 | 1 | 1 | 0 | 1 | 0 |
| app::systems | 0 | 1 | 0 | 0 | 10 | 0 |
| beasts::hooves | 0 | 4 | 10 | 0 | 12 | 0 |
| beasts::tended | 0 | 3 | 2 | 0 | 11 | 0 |
| boxing::bottle | 0 | 0 | 0 | 0 | 1 | 0 |
| boxing::buffer | 0 | 2 | 0 | 0 | 5 | 0 |
| boxing::contact | 0 | 6 | 0 | 0 | 10 | 0 |
| boxing::footwork | 0 | 1 | 0 | 0 | 8 | 0 |
| boxing::mind | 0 | 4 | 0 | 0 | 9 | 0 |
| boxing::ring | 0 | 7 | 0 | 0 | 11 | 0 |
| boxing::tells | 0 | 0 | 0 | 0 | 6 | 0 |
| boxing::tune | 0 | 13 | 0 | 0 | 3 | 0 |
| boxing::wear | 0 | 1 | 0 | 0 | 4 | 0 |
| boxing::weight | 0 | 2 | 2 | 0 | 9 | 0 |
| boxing::winded | 0 | 0 | 0 | 0 | 3 | 0 |
| busker | 0 | 1 | 0 | 0 | 11 | 0 |
| carrying | 0 | 1 | 0 | 0 | 8 | 0 |
| cattle_grid | 0 | 1 | 2 | 0 | 26 | 0 |
| clocks | 0 | 1 | 0 | 0 | 17 | 0 |
| cob | 0 | 2 | 3 | 0 | 35 | 0 |
| cob::card | 0 | 0 | 0 | 0 | 2 | 0 |
| cob::feel | 0 | 0 | 1 | 0 | 4 | 0 |
| cob::keep | 0 | 2 | 6 | 0 | 20 | 0 |
| compare | 0 | 1 | 1 | 0 | 5 | 0 |
| derby::arena | 0 | 2 | 0 | 0 | 12 | 0 |
| derby::round | 0 | 8 | 2 | 0 | 42 | 0 |
| derby::tally | 0 | 1 | 1 | 0 | 9 | 0 |
| dev | 0 | 1 | 0 | 0 | 8 | 0 |
| eggs::genie | 0 | 2 | 0 | 0 | 16 | 0 |
| eggs::mushroom | 0 | 2 | 0 | 0 | 12 | 0 |
| eggs::yardman | 0 | 2 | 2 | 0 | 6 | 0 |
| farmyard | 0 | 1 | 3 | 0 | 29 | 0 |
| feature | 0 | 5 | 0 | 0 | 32 | 0 |
| firsts | 0 | 4 | 2 | 0 | 16 | 0 |
| garden | 0 | 1 | 0 | 0 | 9 | 0 |
| gesture::varder | 0 | 1 | 7 | 0 | 12 | 0 |
| jobs::labour | 0 | 0 | 0 | 0 | 7 | 0 |
| jobs::run | 0 | 1 | 0 | 0 | 25 | 0 |
| json | 0 | 1 | 0 | 0 | 8 | 0 |
| (lib) | 0 | 0 | 0 | 0 | 0 | 0 |
| matchday | 0 | 2 | 1 | 0 | 13 | 0 |
| moveset | 0 | 1 | 0 | 0 | 6 | 0 |
| onhome | 0 | 1 | 1 | 0 | 15 | 0 |
| plant | 0 | 1 | 1 | 0 | 14 | 0 |
| proficiency | 0 | 4 | 7 | 0 | 72 | 0 |
| races | 0 | 1 | 4 | 0 | 29 | 0 |
| radio | 0 | 1 | 0 | 0 | 4 | 0 |
| render::animq | 0 | 0 | 2 | 0 | 11 | 0 |
| render::blend | 0 | 12 | 4 | 0 | 55 | 0 |
| render::cars | 0 | 5 | 2 | 0 | 24 | 0 |
| render::clocks | 0 | 1 | 1 | 0 | 11 | 0 |
| render::derby | 0 | 1 | 12 | 0 | 16 | 0 |
| render::doors | 0 | 1 | 1 | 0 | 6 | 0 |
| render::drive | 0 | 2 | 1 | 0 | 8 | 0 |
| render::eggs | 0 | 1 | 5 | 0 | 21 | 0 |
| render::eggs::arcade | 0 | 1 | 2 | 0 | 9 | 0 |
| render::far | 0 | 3 | 0 | 0 | 33 | 0 |
| render::farmgfx | 0 | 0 | 1 | 0 | 10 | 0 |
| render::folk | 0 | 3 | 5 | 0 | 15 | 0 |
| render::held | 0 | 1 | 0 | 0 | 4 | 0 |
| render::lights | 0 | 0 | 0 | 0 | 4 | 0 |
| render::motos | 0 | 4 | 4 | 0 | 20 | 0 |
| render::moves | 0 | 2 | 0 | 0 | 10 | 0 |
| render::people | 0 | 11 | 10 | 0 | 74 | 0 |
| render::pickglow | 0 | 1 | 1 | 0 | 11 | 0 |
| render::scooters | 0 | 1 | 0 | 0 | 5 | 0 |
| render::signals | 0 | 1 | 1 | 0 | 6 | 0 |
| render::sitegfx | 0 | 1 | 0 | 0 | 1 | 0 |
| render::strays | 0 | 1 | 1 | 0 | 6 | 0 |
| render::tack | 0 | 1 | 1 | 0 | 11 | 0 |
| render::telly | 0 | 1 | 2 | 0 | 9 | 0 |
| render::traps | 0 | 3 | 2 | 0 | 11 | 0 |
| render::vardergfx | 0 | 1 | 6 | 0 | 8 | 0 |
| ride_on | 0 | 2 | 2 | 0 | 26 | 0 |
| scooters | 0 | 2 | 0 | 0 | 10 | 0 |
| signals | 0 | 1 | 0 | 0 | 6 | 0 |
| sim::camp_tests | 0 | 0 | 4 | 0 | 5 | 0 |
| sim::graph | 0 | 0 | 1 | 0 | 22 | 0 |
| sim::guest | 0 | 0 | 0 | 0 | 5 | 0 |
| sim::hunt | 0 | 0 | 0 | 0 | 2 | 0 |
| sim::mine | 0 | 2 | 0 | 0 | 24 | 0 |
| sim::moto::thrown | 0 | 1 | 0 | 0 | 3 | 0 |
| sim::pops | 0 | 2 | 0 | 0 | 10 | 0 |
| sim::rig | 0 | 1 | 0 | 0 | 1 | 0 |
| sim::rngs | 0 | 1 | 0 | 0 | 3 | 0 |
| sim::shown | 0 | 0 | 0 | 0 | 4 | 0 |
| sim::struck | 0 | 2 | 0 | 0 | 3 | 0 |
| sim::trap_feel | 0 | 5 | 0 | 0 | 6 | 0 |
| sim::verbs | 0 | 0 | 0 | 0 | 19 | 0 |
| story::director::act | 0 | 1 | 1 | 0 | 18 | 0 |
| story::director::bed | 0 | 2 | 5 | 0 | 20 | 0 |
| story::director::days | 0 | 4 | 3 | 0 | 34 | 0 |
| story::director::dip | 0 | 1 | 2 | 0 | 13 | 0 |
| story::director::sight | 0 | 2 | 0 | 0 | 26 | 0 |
| story::director::walks | 0 | 2 | 0 | 0 | 4 | 0 |
| trotshow | 0 | 2 | 1 | 0 | 13 | 0 |
| trotting | 0 | 3 | 2 | 0 | 15 | 0 |
| trotting::course | 0 | 1 | 2 | 0 | 10 | 0 |
| trotting::gait | 0 | 3 | 2 | 0 | 8 | 0 |
| trotting::game | 0 | 3 | 0 | 0 | 29 | 0 |
| trotting::match_tests | 0 | 0 | 7 | 0 | 5 | 0 |
| trotting::moments | 0 | 2 | 2 | 0 | 19 | 0 |
| trotting::panda | 0 | 3 | 0 | 0 | 12 | 0 |
| trotting::rival | 0 | 4 | 0 | 0 | 20 | 0 |
| trotting::stake | 0 | 1 | 0 | 0 | 6 | 0 |
| (map) | 0 | 0 | 0 | 0 | 0 | 0 |
| roads::ground::meet | 0 | 0 | 0 | 0 | 10 | 0 |
| tex::allot | 0 | 21 | 3 | 0 | 27 | 0 |
| tex::decals | 0 | 3 | 6 | 0 | 20 | 0 |
| tex::fronts | 0 | 0 | 1 | 0 | 41 | 0 |
| tex::garage | 0 | 2 | 3 | 0 | 23 | 0 |
| tex::hedge | 0 | 19 | 4 | 0 | 24 | 0 |
| tex::limestone | 0 | 0 | 0 | 0 | 6 | 0 |
| tex::newbuild | 0 | 19 | 4 | 0 | 29 | 0 |
| tex::softtrees | 0 | 0 | 4 | 0 | 6 | 0 |
| tex::superstore | 0 | 6 | 2 | 0 | 14 | 0 |
| tex::townhall | 0 | 0 | 4 | 0 | 23 | 0 |
| tex::verge | 0 | 12 | 1 | 0 | 11 | 0 |
| tex::works | 0 | 0 | 0 | 0 | 8 | 0 |
| town::clocks | 0 | 0 | 1 | 0 | 18 | 0 |
| town::docks | 0 | 0 | 10 | 0 | 18 | 0 |
| town::dress | 0 | 0 | 0 | 0 | 5 | 0 |
| town::drystone | 0 | 2 | 7 | 0 | 10 | 0 |
| town::gatehouse | 0 | 0 | 12 | 0 | 18 | 0 |
| town::graph::areas | 0 | 0 | 0 | 0 | 1 | 0 |
| town::graph::bridges | 0 | 0 | 2 | 0 | 4 | 0 |
| town::graph::forks | 0 | 0 | 1 | 0 | 6 | 0 |
| town::graph::humps | 0 | 0 | 4 | 0 | 9 | 0 |
| town::graph::lxing | 0 | 0 | 7 | 0 | 9 | 0 |
| town::graph::nodes | 0 | 0 | 1 | 0 | 15 | 0 |
| town::graph::paths | 0 | 0 | 0 | 0 | 9 | 0 |
| town::graph::plots | 0 | 2 | 0 | 0 | 10 | 0 |
| town::graph::rails | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::roadside | 0 | 3 | 6 | 0 | 27 | 0 |
| town::graph::shore | 0 | 0 | 0 | 0 | 8 | 0 |
| town::graph::viaducts | 0 | 1 | 0 | 0 | 3 | 0 |
| town::hedge | 0 | 2 | 3 | 0 | 31 | 0 |
| town::layers | 0 | 8 | 1 | 0 | 11 | 0 |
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
| town::places::townhall | 0 | 0 | 8 | 0 | 15 | 0 |
| town::places::trig | 0 | 0 | 0 | 0 | 4 | 0 |
| town::places::viaduct | 0 | 0 | 0 | 0 | 2 | 0 |
| town::places::warehouse | 0 | 0 | 0 | 0 | 2 | 0 |
| town::quarry | 0 | 0 | 0 | 0 | 19 | 0 |
| town::rock | 0 | 3 | 0 | 0 | 26 | 0 |
| town::shopfronts | 0 | 0 | 0 | 0 | 11 | 0 |
| town::sitepave | 0 | 1 | 0 | 0 | 19 | 0 |
| town::solid_tests | 0 | 0 | 2 | 0 | 13 | 0 |
| town::stadium | 0 | 0 | 8 | 0 | 31 | 0 |
| town::superstore | 0 | 0 | 11 | 0 | 15 | 0 |
| town::works | 0 | 0 | 5 | 0 | 22 | 0 |

### Field-level coupling: structs whose pub fields are touched from other files (unique field names only)

| struct | fields | pub fields | ambiguous names | ext. refs | ext. writes | files reading | files writing |
|---|---|---|---|---|---|---|---|
| roads::Net | 13 | 5 | 4 | 280 | 0 | 50 | 0 |
| world::Cell | 12 | 12 | 8 | 150 | 131 | 52 | 46 |
| roads::Edge | 14 | 12 | 11 | 109 | 1 | 28 | 1 |
| meshgen::Geo | 4 | 4 | 3 | 89 | 77 | 19 | 19 |
| roads::layout::Layout | 11 | 5 | 1 | 75 | 0 | 32 | 0 |
| world::Collider | 6 | 6 | 2 | 62 | 0 | 8 | 0 |
| meshgen::Vertex | 4 | 4 | 1 | 47 | 21 | 15 | 8 |
| meshgen::Model | 4 | 3 | 2 | 41 | 0 | 16 | 0 |
| roads::Plot | 11 | 9 | 8 | 26 | 0 | 9 | 0 |
| roads::signals::Approach | 8 | 7 | 2 | 18 | 0 | 4 | 0 |
| tex::TexOut | 8 | 8 | 4 | 17 | 7 | 8 | 6 |
| world::HorseSpot | 9 | 9 | 7 | 16 | 0 | 3 | 0 |
| gfx::Scene | 7 | 3 | 1 | 15 | 11 | 8 | 6 |
| meshgen::CarInfo | 14 | 14 | 7 | 15 | 0 | 4 | 0 |
| roads::layout::District | 6 | 3 | 2 | 13 | 0 | 12 | 0 |
| roads::hill::Crag | 8 | 8 | 0 | 12 | 0 | 2 | 0 |
| record::RunRecord | 21 | 19 | 9 | 11 | 0 | 3 | 0 |
| meshgen::Parts | 12 | 12 | 10 | 8 | 4 | 4 | 3 |
| town::softclocks::Layout | 7 | 6 | 3 | 8 | 0 | 3 | 0 |
| gfx::Changes | 4 | 4 | 1 | 6 | 0 | 1 | 0 |
| roads::hill::Hill | 12 | 7 | 4 | 6 | 0 | 2 | 0 |
| roads::humps::Hump | 2 | 2 | 1 | 6 | 0 | 1 | 0 |
| town::far::FarCell | 6 | 6 | 3 | 6 | 4 | 5 | 4 |
| town::places::grid::Grid | 4 | 4 | 2 | 6 | 0 | 1 | 0 |
| app::App | 25 | 9 | 6 | 4 | 3 | 2 | 2 |
| derby::Banger | 6 | 6 | 5 | 4 | 0 | 2 | 0 |
| varder::Show | 4 | 4 | 3 | 4 | 0 | 2 | 0 |
| meshgen::Influence | 2 | 2 | 0 | 4 | 0 | 2 | 0 |
| record::Page | 4 | 4 | 1 | 3 | 0 | 1 | 0 |
| roads::ground::Deck | 8 | 1 | 0 | 3 | 0 | 2 | 0 |

Total external field refs (unique names): 1087; external writes: 263
- `app::App` most-touched fields: time_scale (2 refs/1 w/2 files), gfx (2 refs/2 w/2 files), pressed (0 refs/0 w/0 files)
- `world::World` most-touched fields: new_geo (2 refs/1 w/2 files), fresh (1 refs/1 w/1 files)

### Over-exposed: pub items named nowhere outside their file (could be private)

- coats (12): CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, coloured, FACE, LEG, describe
- fight (10): Venue, Boxing, watchers, bout_with, end_bout, fight_json, boxing_snapshot, boxing_release, box_command, v3z
- sim::horsebox (8): RAMP_LEN, RAMP_W, BATTEN, RAMP_ANGLE, BOX_FRONT, STALLS, open_angle, on_ramp
- story::gen (8): TAKE_EXT, take_file, voice_script, actor_scripts, manifest, scenario, outputs, status_lines
- meshgen (8): Influence, cuboid_rep, Hwm, parse_hwm, parse_hwm_file, CarInfo, synthetic_hwm3, shipped_skinned
- courses (7): Difficulty, Checkpoint, CP_EVERY, CP_R, SHARP, CORNER_COST, out_of_band
- tex (7): SurfaceTraits, T_HORSE, T_SHEEP, TEXTURES, photo_png, sun_dir, fingerprint
- scramblers (6): RECS, Dump, DUMPS, Lad, Rec, recs
- prejudice (5): Search, Prejudice, prej_json, prej_snapshot, prej_command
- sim::moto (5): LEAN_MAX, WHEELIE_MAX, STAND_LEAN, LOCK_MAX, SOFT_MOTO
- strays (5): COAT_BRINDLE, COAT_GREY, Haunt, haunts, Pack
- look (5): FOLK_BIT, Person, TOWN, BOBBIES, ARMED
- roads::ground (5): BeckSpan, beck_span_half, beck_depth, span_y, FAR_SQUARE
- world (5): MAX_I, HEADROOM, TileSource, solids_at, solid_at
- record (4): MIN_PAGES, hurt_total, killed_total, demo
- story::check (4): Needed, errors_in, take_timing, take_lengths
- gesture::tend (3): PIN_AT, MALLET_REACH, brushing
- stealth (3): Aware, NoiseKind, Stealth
- plan (3): takes_block, Landmark, cells_outside
- roads (3): chaikin, junction_rim_where, FAR_ROAD
- roads::humps (3): CUSHION_LEN, CUSHION_HIGH, SLOW_BEFORE
- act (2): KNOT_Y, REST_END
- daytime (2): SPEEDS, hours_per_sec
- gesture (2): STRUM_BPM, TAB_LEN
- sim::dumper (2): TIP_UP, TIP_DOWN
- sim::scooter (2): RIDERS, afoot
- gfx (2): is_live, live_nodes
- town (2): park_trees, hedge_trees
- boxing (1): REACT
- face (1): TALK_JAW
- sim::cars (1): trot_stride
- sim::crowd (1): busking
- sim::parking (1): TIRED_COLORS
- sim::posing (1): Tiles
- sim::trailer (1): fouls
- story::data (1): PropDef
- gfx::mirror (1): Mirrored
- roads::bus (1): STOPS
- roads::hill (1): smax
- town::graph::edges (1): lamp_columns

## Public surface check (generated by pubcheck.py)

Top-level items `pub`: 435 of 1675 (26%; target 55%). `pub` items named nowhere outside their file: 145 (target 40). A target is missed.

`pub` top-level items no client names (390): they are `pub` only for other core modules, or as the type of a `pub` field or result a client reaches.

- core/src/story/data.rs (22): Issue, Look, Word, Cue, Frame, Pose, PropDef, Cond, Effect, Verb, StageDef, Line, Opt, DItem, CamMove, Shot, Ev, Cut, Need, Start, Story, Seg
- core/src/js.rs (19): AXIS_STRAFE, K_S, K_A, K_D, K_SHIFT, K_SPACE, K_FIRE, K_USE, K_1, K_2, K_3, K_4, K_CANCEL, K_ROLL_R, K_ROLL_F, K_LOCK, K_SLIP, K_SHOVE, K_HOLSTER
- map/src/tex.rs (16): SurfaceTraits, Src, TexDef, T_CART, T_FOLK_PROP, T_HARE, T_HORSE, T_HOUND, T_MOTO, T_PICKUP, T_QUAD, T_SHEEP, T_TRACTOR, T_TRAILER, T_VARDO, TEXTURES
- map/src/meshgen.rs (15): Vertex, TriangleDefinition, Influence, Geo, Model, Bone, Hwm, PropModel, person_tex, prop_tex, CarInfo, Parts, Slider, synthetic_hwm3, shipped_skinned
- map/src/world.rs (15): BEACH0, MAX_X, LANE, nearest_node, CellKind, Collider, Obb, PropKind, PropSpawn, HorseSpot, SheepSpot, CourseSpot, Keep, Cell, World
- core/src/gesture.rs (14): STAKEIN, STAKEPAY, SHAKEON, WINARM, LOSENOD, STAKETAKE, PAYTAKE, SETDOWN_LET, BALE_BELOW, Perform, Body, Tab, HandRig, pose_hand
- core/src/varder.rs (13): BACK, FOOT_DOWN, HINGE_Y, LEAF_W, LEAF_T, LEAF_BOTTOM, LEAF_TOP, KNOB_Z, PANE_W, PANE_Z, WINDOW_SIZE, Show, Home
- map/src/coats.rs (13): BAY, SKEWBALD, GREY, CHESTNUT, CHESTNUT_FLAXEN, BLUE_ROAN, DUN, PALOMINO, DAPPLE, SPOTTED, TRICOLOUR, COATS, Marks
- map/src/roads.rs (12): mul, dist, unit, bbox, Class, NodeKind, Edge, Hit, Surface, Plot, Net, FAR_ROAD
- map/src/docks.rs (9): HALF_Z, STORE_DOOR, Spot, SPOT_REACH, DOG_YARD, ESCAPE_ROAD, Room, world, Lighting
- map/src/roads/layout.rs (9): Pattern, District, Area, Rise, Place, Rail, Layout, Land, PlotKind
- core/src/sim/people.rs (8): BoardStage, Board, How, Mount, BoardView, HKind, Human, Player
- core/src/gesture/matchday.rs (7): STAKEIN_LEN, STAKETAKE_LEN, STAKEPAY_LEN, PAYTAKE_LEN, SHAKEON_LEN, WINARM_LEN, LOSENOD_LEN
- core/src/strays.rs (7): COAT_TERRIER, COAT_GREY, Haunt, Act, Stray, Pack, Strays
- map/src/courses.rs (7): Side, Way, Shape, Difficulty, Course, Checkpoint, Laid
- map/src/look.rs (7): Look, CastId, FolkId, Person, CLUB_SHIRT, AWAY_SHIRT, ARMED
- map/src/plan.rs (7): District, J0, W, H, Use, Landmark, Plan
- map/src/roads/ground.rs (7): Deck, BECK_PARAPET, BECK_PARAPET_H, BeckSpan, PARAPET_H, Flow, Body
- map/src/roads/humps.rs (7): CUSHION_WIDE, CUSHION_HIGH, CUSHION_RAMP, CUSHION_SIDE, TAPER, SLOW_BEFORE, Hump
- map/src/roads/signals.rs (7): Aspect, LX_RED_X, LX_AMBER_Y, Crossing, Approach, Phase, Closings
- core/src/sim/cars.rs (6): CarKind, Driver, Ai, Car, Driven, Guest
- map/src/models.rs (6): KNEE, SHOULDER_Y, SHOULDER_X, ELBOW, tab_geo, lighter_geo
- core/src/animals.rs (5): Horse, Sheep, CoursePhase, Course, Animals
- core/src/boxing.rs (5): Move, Hit, Style, Fighter, BoxPose
- core/src/derby.rs (5): Banger, Bit, BitKind, Flag, Show
- core/src/gesture/tend.rs (5): PEG, BRUSH, FEET, BUCKET_LET, Pin
- core/src/scramblers.rs (5): Dump, Lad, Say, Rec, Mode
- core/src/sim/crowd.rs (5): Act, Kit, Spot, Crowd, Stay
- core/src/sim/horsebox.rs (5): ACC, RAMP_W, BATTEN, RAMP_ANGLE, BOX_HALF
- core/src/face.rs (4): Shape, Viseme, Rig, Want
- core/src/jobs.rs (4): RiderState, LoadView, Row, Jobs
- core/src/jobs/catalog.rs (4): JobKind, Act, Stage, Board
- core/src/sim/hazards.rs (4): Harm, PickKind, Pickup, Prop
- core/src/sim/known.rs (4): Him, Shot, Looks, Known
- map/src/footing.rs (4): Asker, Hint, Footing, Laid
- core/src/fight.rs (3): Venue, Bout, Boxing
- core/src/prejudice.rs (3): Search, Shop, Prejudice
- core/src/ragdoll/fall.rs (3): FallKind, Body, Fall
- core/src/record.rs (3): MIN_PAGES, Page, RunRecord
- core/src/sim.rs (3): Input, Fx, Sim
- core/src/stealth.rs (3): Aware, NoiseKind, Stealth
- core/src/story/director.rs (3): State, Out, Director
- map/src/gfx.rs (3): Surfs, H, Camera
- map/src/roads/hill.rs (3): Crag, Cover, Hill
- map/src/roads/patterns.rs (3): Theme, GridOpt, RingOpt
- map/src/town/pubs.rs (3): BENCH_OFF, SCREEN_W, SCREEN_H
- map/src/town/softclocks.rs (3): Support, Dial, Layout
- core/src/eggs.rs (2): Show, Drawn
- core/src/eggs/arcade.rs (2): Act, Show
- core/src/gang.rs (2): Front, Gang
- core/src/ragdoll.rs (2): CarSnap, Ragdoll
- core/src/sim/carry.rs (2): Capsule, Give
- core/src/sim/cue.rs (2): Cued, Mode
- core/src/sim/dumper.rs (2): ACC, TIP_DOWN
- core/src/sim/moves.rs (2): Move, Moves
- core/src/sim/pickup.rs (2): ACC, SOFT_DRAG
- core/src/sim/posing.rs (2): Posing, Tiles
- core/src/sim/scooter.rs (2): ACC, GRIP
- core/src/sim/trailer.rs (2): STOCK, HITCHED
- core/src/story/check.rs (2): Needed, Report
- map/src/math.rs (2): rot_x, rot_z
- map/src/roads/bus.rs (2): Stop, BusStop
- map/src/town.rs (2): Land, Pasture
- map/src/town/far.rs (2): FarCell, BLOB_LEAF
- map/src/town/farm.rs (2): Kit, KitSpot
- core/src/boxing/aim.rs (1): Aim
- core/src/daytime.rs (1): DayClock
- core/src/fx.rs (1): Effects
- core/src/puppets.rs (1): Puppets
- core/src/render/fightgfx.rs (1): Extra
- core/src/sim/camera.rs (1): Cam
- core/src/sim/doors.rs (1): Through
- core/src/sim/moto/mount.rs (1): Way
- core/src/sim/parts.rs (1): Parts
- core/src/sim/police.rs (1): Asked
- core/src/sim/progress.rs (1): Progress
- core/src/sim/quad.rs (1): ACC
- core/src/sim/rescue.rs (1): Rescues
- core/src/sim/tractor.rs (1): ACC
- core/src/site.rs (1): DogView
- core/src/weather.rs (1): Cap
- map/src/gfx/mirror.rs (1): Mirrored
- map/src/roads/build.rs (1): Ctx
- map/src/roads/named.rs (1): Spot
- map/src/roads/spots.rs (1): Spot
- map/src/town/camp.rs (1): solid_things
- map/src/town/furniture.rs (1): SIGNAL_LENS_OUT
- map/src/town/graph/fields.rs (1): GRAZE_HARD
- map/src/town/newbuild/spots.rs (1): SiteSpot
- map/src/town/places/grid.rs (1): Grid
- map/src/town/plant.rs (1): DumperSpot

## Cohesion (generated by cohesion.py)

### LCOM4 of the big types (1 = one cohesive unit; higher = that many unrelated method groups)

Raw LCOM4 is near 1 for everything because a few hub fields (`self.player`, `self.world`, `self.rng`) link every method; the second column drops fields/calls used by more than 25% of the methods, which exposes the real sub-groups.

| type | methods | files with impl | LCOM4 raw | LCOM4 (hub fields/calls excluded) | groups of >=2 | largest group | other groups (sample) |
|---|---|---|---|---|---|---|---|
| Sim | 231 | 34 | 6 | 26 | 1 | 206 |  |
| App | 20 | 1 | 2 | 11 | 1 | 10 |  |
| Render | 18 | 1 | 8 | 8 | 5 | 5 | build_marker, cam_near, sync, sync_pickups; mouths, player_blends; apply_fx, sync_effects |
| Director | 37 | 1 | 5 | 14 | 1 | 24 |  |
| Gen | 91 | 4 | 2 | 6 | 2 | 85 | sign, sign_face |
| World | 20 | 1 | 2 | 8 | 2 | 12 | solids_at, solids_near |
| Net | 44 | 2 | 2 | 10 | 4 | 30 | door, kerb, out, pave; turn, turn_back; name, named_edges |

`Sim` methods per file (the type is extended by `impl Sim` in each of these):

sim/cars.rs (20), sim/people.rs (19), sim/verbs.rs (19), sim.rs (17), sim/moves.rs (16), sim/carry.rs (13), sim/hazards.rs (13), sim/graph.rs (10), sim/systems.rs (9), sim/camera.rs (8), sim/mine.rs (8), sim/progress.rs (8), sim/police.rs (7), sim/doors.rs (6), sim/parking.rs (6), sim/pops.rs (6), sim/crowd.rs (5), sim/trap_feel.rs (5), sim/guest.rs (4), sim/scooter.rs (4), sim/shown.rs (4), sim/bus.rs (3), sim/moto/thrown.rs (3), sim/struck.rs (3), sim/trailer.rs (3), sim/dumper.rs (2), sim/hunt.rs (2), sim/posing.rs (2), sim/cue.rs (1), sim/horsebox.rs (1), sim/rescue.rs (1), sim/rig.rs (1), sim/rngs.rs (1), sim/way.rs (1)

### Function clusters per file (calls + shared self fields, utilities called by >15% of the file excluded; clusters of >=3 functions are separate concerns)

| file | fns | components | clusters >=3 | singletons | largest share | secondary clusters (sample) |
|---|---|---|---|---|---|---|
| fight.rs | 115 | 6 | 1 | 5 | 96% |  |
| tex.rs | 129 | 43 | 4 | 37 | 54% | baked_entry, cuts, fingerprint / before, id, same / dist, seams, seams_in |
| render/people.rs | 49 | 8 | 2 | 4 | 76% | seat_fade, seat_pose, seat_pose_w |
| roads/ground.rs | 68 | 9 | 1 | 8 | 88% |  |
| town.rs | 99 | 10 | 1 | 9 | 91% |  |
| render.rs | 30 | 10 | 2 | 5 | 53% | model_part_surfs, sync_props, sync_rope |
| sim.rs | 17 | 2 | 1 | 1 | 94% |  |
| meshgen.rs | 64 | 23 | 4 | 18 | 22% | file, hwm_tangents, mend_normals / col, glass, gloss / car_file, car_info, car_models |
| town/farm.rs | 51 | 11 | 1 | 10 | 80% |  |
| story/data.rs | 44 | 23 | 2 | 15 | 23% | name, parse_cast, parse_music |
| sim/moves.rs | 31 | 16 | 4 | 11 | 19% | ahead, dodging, hit_scale / foot_vertical, footing, land / foot_slide, keep_out_of_cars, over_car |
| sim/cars.rs | 52 | 14 | 2 | 11 | 69% | door_local, passenger_local, seat_local |
| beasts.rs | 23 | 6 | 1 | 5 | 78% |  |
| stealth.rs | 61 | 13 | 1 | 10 | 77% |  |
| jobs.rs | 49 | 12 | 3 | 7 | 65% | banner, clocks, fresh_start / toast, yard_buy, yard_price |
| story/director.rs | 54 | 16 | 1 | 15 | 72% |  |
| animals.rs | 33 | 13 | 2 | 11 | 39% | amble, local, path_ok |
| sim/people.rs | 35 | 6 | 2 | 4 | 80% | drives, seated, steers |
| boxing.rs | 27 | 6 | 1 | 4 | 78% |  |
| strays.rs | 60 | 11 | 2 | 9 | 78% | clear, command#60519, cue |
| story/check.rs | 37 | 13 | 1 | 8 | 57% |  |
| gang.rs | 57 | 8 | 1 | 7 | 88% |  |
| roads/layout.rs | 33 | 12 | 2 | 8 | 52% | parse, pt, site_half |
| tex/fronts.rs | 38 | 25 | 2 | 23 | 29% | bookies_b, bookies_c, frosted |
| sim/crowd.rs | 22 | 12 | 2 | 10 | 36% | ground_spots, out, pub_spots |
| town/places/allot.rs | 36 | 19 | 2 | 17 | 42% | brassicas, rhubarb, rod |
| gesture.rs | 28 | 25 | 0 | 22 | 7% |  |
| render/blend.rs | 40 | 4 | 1 | 3 | 92% |  |
| eggs/arcade.rs | 36 | 11 | 1 | 9 | 69% |  |
| town/newbuild/house.rs | 39 | 17 | 4 | 13 | 33% | far, garden, lit / bay_x, gx1, ladder_x / footings, materials, wall_strips |
| roads.rs | 80 | 9 | 1 | 7 | 89% |  |
| world.rs | 41 | 16 | 3 | 12 | 51% | default, front_range, new / district, district_name, layout_name |
| sim/carry.rs | 30 | 5 | 1 | 4 | 87% |  |
| jobs/catalog.rs | 49 | 22 | 4 | 17 | 39% | cur, estimate, margin / area_name, job_moor, moor_walk / board_kinds, boards, boards_in |
| story/director/days.rs | 25 | 12 | 2 | 9 | 36% | day_hint, day_text, days_snapshot |
| story/director/stage.rs | 25 | 9 | 1 | 8 | 68% |  |
| town/hedge.rs | 26 | 11 | 1 | 10 | 62% |  |
| scramblers.rs | 29 | 14 | 1 | 13 | 55% |  |
| town/graph/edges.rs | 40 | 11 | 3 | 8 | 38% | at, disc_paint, end_kerb / end_sec, knot_in, knot_sec |
| town/newbuild/yard.rs | 24 | 7 | 1 | 6 | 75% |  |
| render/cars.rs | 20 | 7 | 1 | 5 | 65% |  |
| town/stadium.rs | 24 | 9 | 2 | 7 | 54% | ends, on_land, turnstile_block |
| roads/patterns.rs | 15 | 4 | 1 | 2 | 73% |  |
| town/graph/roadside.rs | 19 | 4 | 2 | 2 | 58% | cut, edging_at, line_off |
| app.rs | 21 | 12 | 1 | 11 | 48% |  |
| fx.rs | 28 | 15 | 1 | 11 | 39% |  |
| proficiency.rs | 45 | 15 | 1 | 13 | 67% |  |
| app/commands.rs | 19 | 12 | 2 | 10 | 32% | goto, goto_place, sign_stand |
| roads/build.rs | 21 | 9 | 2 | 6 | 43% | junctions, new, seg_grid |
| town/places/pier.rs | 19 | 7 | 2 | 5 | 37% | bench, bin, hut |
| derby/round.rs | 31 | 12 | 2 | 10 | 58% | his_health, hud, left |
| story/gen.rs | 18 | 10 | 1 | 7 | 39% |  |
| sim/graph.rs | 22 | 3 | 1 | 2 | 91% |  |
| jobs/run.rs | 24 | 10 | 2 | 8 | 50% | job_nearest, job_sync, stage_reached |
| prejudice.rs | 28 | 12 | 1 | 11 | 61% |  |
| sim/parking.rs | 26 | 9 | 2 | 6 | 58% | before_lens, kept_clear, seg_d |
| sim/hazards.rs | 15 | 1 | 1 | 0 | 100% |  |
| face.rs | 18 | 9 | 1 | 6 | 44% |  |
| render/motos.rs | 18 | 7 | 3 | 4 | 44% | build_moto, stand_at, stand_rot / down_lift, moto_frame, moto_points |
| story/director/act.rs | 15 | 2 | 1 | 1 | 93% |  |
| sim/cue.rs | 15 | 11 | 0 | 7 | 13% |  |
| tex/hedge.rs | 18 | 13 | 1 | 10 | 22% |  |
| town/docks.rs | 17 | 12 | 1 | 9 | 24% |  |
| render/far.rs | 20 | 12 | 1 | 9 | 35% |  |
| story/director/camera.rs | 17 | 11 | 2 | 8 | 24% | back_begin, back_tick, hand_back |
| story/director/cut.rs | 17 | 4 | 1 | 3 | 82% |  |
| town/newbuild.rs | 23 | 6 | 1 | 5 | 78% |  |
| town/works.rs | 15 | 5 | 1 | 4 | 73% |  |
| story.rs | 20 | 15 | 2 | 13 | 20% | done, flag, standing |
| tex/newbuild.rs | 19 | 13 | 1 | 12 | 37% |  |
| town/rock.rs | 22 | 5 | 1 | 3 | 77% |  |
| story/director/sight.rs | 24 | 4 | 2 | 2 | 71% | clear, leave_behind, left_at |
| town/furniture.rs | 18 | 5 | 1 | 3 | 72% |  |
| footing.rs | 19 | 13 | 2 | 11 | 26% | new, normal, road |
| town/camp.rs | 15 | 13 | 1 | 12 | 20% |  |
| tex/allot.rs | 23 | 22 | 0 | 21 | 9% |  |
| town/station.rs | 19 | 9 | 1 | 8 | 58% |  |
| ragdoll/fall.rs | 24 | 4 | 1 | 2 | 83% |  |
| site.rs | 26 | 12 | 2 | 9 | 42% | fittings, made, made_at |
| town/graph/fields.rs | 18 | 8 | 1 | 6 | 56% |  |
| docks.rs | 19 | 4 | 1 | 2 | 79% |  |
| tex/garage.rs | 17 | 10 | 1 | 8 | 41% |  |
| courses.rs | 16 | 8 | 2 | 6 | 31% | at, centre, pavement_off |
| record.rs | 24 | 9 | 1 | 7 | 62% |  |
| plan.rs | 25 | 18 | 2 | 14 | 16% | district#15640, land, moor |
| town/quarry.rs | 17 | 5 | 1 | 4 | 76% |  |
| gfx.rs | 22 | 11 | 1 | 9 | 50% |  |
| roads/picture.rs | 16 | 7 | 1 | 6 | 62% |  |
| cob.rs | 26 | 14 | 1 | 13 | 50% |  |
| models.rs | 18 | 15 | 1 | 13 | 17% |  |
| farmyard.rs | 23 | 8 | 1 | 6 | 65% |  |
| trotting/game.rs | 21 | 10 | 1 | 9 | 57% |  |
| look.rs | 25 | 20 | 1 | 19 | 24% |  |
| races.rs | 22 | 7 | 1 | 6 | 73% |  |
| boxing/aim.rs | 19 | 4 | 1 | 3 | 84% |  |
| cattle_grid.rs | 17 | 9 | 1 | 8 | 53% |  |
| town/places.rs | 16 | 9 | 2 | 6 | 31% | gbox_lines, gline, scenery |
| roads/signals.rs | 25 | 10 | 3 | 5 | 36% | close, open, phase#15857 / barrier_back, reach, sin |
| tex/townhall.rs | 16 | 4 | 2 | 1 | 62% | bill_uv, sign_uv, uv |
| town/places/wayside.rs | 18 | 15 | 1 | 14 | 22% |  |
| js.rs | 40 | 40 | 0 | 40 | 2% |  |
| gesture/tend.rs | 16 | 6 | 1 | 5 | 69% |  |
| ride_on.rs | 19 | 3 | 1 | 2 | 89% |  |
| roads/hill.rs | 16 | 3 | 1 | 2 | 88% |  |
| town/sitepave.rs | 15 | 3 | 1 | 2 | 87% |  |
| sim/horsebox.rs | 23 | 6 | 2 | 2 | 61% | on_ramp, ramp_down, ramp_y |
| trotting/rival.rs | 16 | 11 | 1 | 8 | 25% |  |
| feature.rs | 23 | 16 | 2 | 13 | 17% | dip#4015, director, split |
| math.rs | 20 | 13 | 2 | 10 | 25% | hash, keyed, named |
| sim/known.rs | 22 | 17 | 1 | 13 | 14% |  |
| sim/verbs.rs | 19 | 15 | 1 | 14 | 26% |  |
| sim/mine.rs | 20 | 16 | 0 | 12 | 10% |  |

### Who touches `Sim`'s fields (files other than Sim's own; reads incl. writes / writes)

| file | Sim fields used | refs | writes | top fields |
|---|---|---|---|---|
| sim/moves.rs | 7 | 64 | 9 | player:31, world:9, cars:9, cam:6, fx:4, systems:3, time:2 |
| sim/carry.rs | 8 | 56 | 10 | humans:27, player:20, world:4, rngs:1, time:1, cars:1, props:1, crowd:1 |
| sim/pops.rs | 9 | 54 | 13 | pops:27, cam:9, cars:5, player:4, time:3, view:3, systems:1, humans:1 |
| sim/crowd.rs | 8 | 50 | 8 | crowd:21, rngs:8, humans:6, world:4, time:4, hour:4, player:2, cars:1 |
| sim/graph.rs | 8 | 45 | 6 | rngs:18, humans:8, cars:6, player:4, closed:4, time:3, world:1, closings:1 |
| sim/parking.rs | 5 | 40 | 9 | cars:18, parking:13, player:4, world:3, props:2 |
| sim/progress.rs | 5 | 40 | 25 | progress:22, cars:7, player:6, discovered:4, kept:1 |
| app.rs | 15 | 36 | 3 | heat:8, heli:6, pops:3, parking:3, pickups:2, rescues:2, prompt:2, district:2 |
| fight.rs | 7 | 30 | 2 | rngs:9, parts:5, heat:4, crowd:4, time:3, progress:3, acting:2 |
| jobs.rs | 6 | 28 | 8 | progress:21, parts:3, pickups:1, props:1, heat:1, asked:1 |
| sim/verbs.rs | 7 | 26 | 18 | player:14, cars:4, world:3, asked:2, humans:1, heat:1, cam:1 |
| sim/camp_tests.rs | 6 | 25 | 13 | player:12, world:7, cars:2, humans:2, props:1, cam:1 |
| sim/doors.rs | 3 | 22 | 1 | player:10, cars:8, world:4 |
| jobs/run.rs | 5 | 21 | 11 | progress:7, props:6, pickups:4, heat:3, asked:1 |
| sim/moto/mount.rs | 5 | 21 | 6 | cars:8, player:6, parts:3, world:2, fx:2 |
| sim/scooter.rs | 4 | 19 | 2 | humans:12, cars:4, player:2, world:1 |
| stealth.rs | 3 | 16 | 0 | time:12, parts:3, hour:1 |
| sim/guest.rs | 4 | 15 | 4 | player:8, cars:5, world:1, rngs:1 |
| gang.rs | 6 | 14 | 1 | rngs:4, progress:3, parts:3, crowd:2, heat:1, asked:1 |
| prejudice.rs | 3 | 12 | 0 | heat:6, parts:5, progress:1 |
| sim/trailer.rs | 2 | 12 | 0 | cars:10, world:2 |
| sim/moto/thrown.rs | 5 | 11 | 2 | player:4, cars:3, cam:2, world:1, asked:1 |
| animals.rs | 6 | 10 | 1 | rngs:3, parts:3, props:1, progress:1, keep_clear:1, pops:1 |
| scramblers.rs | 3 | 10 | 0 | parts:5, asked:3, hour:2 |
| strays.rs | 7 | 10 | 0 | parts:3, keep_clear:2, props:1, asked:1, closed:1, view:1, hour:1 |
| clocks.rs | 3 | 9 | 2 | finds:6, time:2, progress:1 |
| garden.rs | 3 | 9 | 1 | crowd:4, time:3, hour:2 |
| sim/bus.rs | 4 | 9 | 3 | cars:5, player:2, world:1, rngs:1 |
| sim/hunt.rs | 3 | 9 | 0 | player:4, cars:4, systems:1 |
| sim/struck.rs | 2 | 9 | 4 | humans:5, player:4 |
| sim/systems.rs | 1 | 9 | 0 | systems:9 |
| site.rs | 4 | 9 | 1 | crowd:4, time:2, props:2, asked:1 |
| trotting/match_tests.rs | 3 | 9 | 7 | dispatch_t:4, spawn_t:3, heat:2 |
| app/commands.rs | 4 | 6 | 3 | pickups:2, spawn_t:2, heat:1, crowd:1 |
| firsts.rs | 3 | 6 | 0 | parts:3, time:2, progress:1 |
| signals.rs | 2 | 6 | 0 | time:3, closings:3 |
| sim/trap_feel.rs | 2 | 6 | 0 | parts:5, cars:1 |
| render.rs | 5 | 5 | 0 | rockets:1, pickups:1, props:1, heli:1, asked:1 |
| ride.rs | 3 | 5 | 0 | parts:3, heat:1, asked:1 |
| sim/mine.rs | 3 | 5 | 1 | humans:3, world:1, cars:1 |
| sim/posing.rs | 4 | 5 | 0 | world:2, player:1, cars:1, humans:1 |
| cob.rs | 3 | 4 | 1 | time:2, prompt:1, parts:1 |
| dev.rs | 2 | 4 | 3 | asked:3, progress:1 |
| eggs/arcade.rs | 2 | 4 | 0 | time:3, parts:1 |
| eggs/genie.rs | 3 | 4 | 1 | heat:2, asked:1, prompt:1 |
| sim/dumper.rs | 1 | 4 | 2 | cars:4 |
| sim/rescue.rs | 3 | 4 | 3 | rescues:2, player:1, cars:1 |
| sim/rig.rs | 4 | 4 | 0 | world:1, player:1, cars:1, humans:1 |
| sim/shown.rs | 1 | 4 | 2 | fx:4 |
| trotshow.rs | 2 | 4 | 0 | acting:3, parts:1 |
| derby/round.rs | 1 | 3 | 0 | time:3 |
| eggs.rs | 2 | 3 | 2 | prompt:2, asked:1 |
| eggs/mushroom.rs | 2 | 3 | 1 | finds:2, progress:1 |
| farmyard.rs | 2 | 3 | 0 | time:2, asked:1 |
| render/clocks.rs | 1 | 3 | 0 | time:3 |
| render/telly.rs | 3 | 3 | 0 | time:1, hour:1, crowd:1 |
| sim/way.rs | 1 | 3 | 0 | world:3 |
| trotting.rs | 1 | 3 | 0 | parts:3 |
| app/photo.rs | 1 | 2 | 2 | parking:2 |
| cattle_grid.rs | 1 | 2 | 0 | time:2 |
| derby.rs | 1 | 2 | 0 | parts:2 |
| onhome.rs | 1 | 2 | 0 | time:2 |
| plant.rs | 1 | 2 | 0 | time:2 |
| puppets.rs | 1 | 2 | 0 | acting:2 |
| races.rs | 1 | 2 | 0 | time:2 |
| record.rs | 2 | 2 | 0 | progress:1, parts:1 |
| render/cars.rs | 1 | 2 | 0 | heat:2 |
| render/people.rs | 2 | 2 | 0 | view:1, acting:1 |
| render/pickglow.rs | 2 | 2 | 0 | pickups:1, asked:1 |
| render/signals.rs | 2 | 2 | 0 | time:1, closings:1 |
| ride_on.rs | 1 | 2 | 0 | time:2 |
| story/data.rs | 2 | 2 | 2 | props:1, hour:1 |
| trotting/moments.rs | 1 | 2 | 0 | acting:2 |
| busker.rs | 1 | 1 | 0 | crowd:1 |
| eggs/yardman.rs | 1 | 1 | 0 | asked:1 |
| proficiency.rs | 1 | 1 | 0 | time:1 |
| render/folk.rs | 1 | 1 | 0 | crowd:1 |
| scooters.rs | 1 | 1 | 0 | parts:1 |
| sim/horsebox.rs | 1 | 1 | 1 | cars:1 |
| sim/rngs.rs | 1 | 1 | 1 | rngs:1 |

Sim fields by number of other files touching them: time:26, cars:24, player:20, parts:19, world:18, asked:16, progress:13, props:12, heat:12, humans:11, crowd:10, rngs:9, hour:8, pickups:6, cam:5, acting:5, systems:4, prompt:4, view:4, fx:3, closings:3, pops:3, parking:3, heli:2, rescues:2, closed:2, keep_clear:2, spawn_t:2, finds:2, rockets:1, skid:1, kept:1, tiles_each_step:1, district:1, discovered:1, dispatch_t:1

Sim: 45 fields; touched from 80 other files; 900 external refs, 195 external writes (Sim's own files: sim.rs, sim/camera.rs, sim/cars.rs, sim/cue.rs, sim/hazards.rs, sim/people.rs, sim/police.rs; counting every file but sim.rs as outside: 423).

## Complexity (generated by complexity.py)

core non-test functions: 4526; LOC median 8, p90 45, p99 112, max 280

| fn length (non-blank lines) | functions | share of fn code |
|---|---|---|
| 1-10 | 2568 | 16% |
| 11-25 | 1086 | 23% |
| 26-50 | 497 | 23% |
| 51-100 | 307 | 27% |
| 101-200 | 66 | 10% |
| 201-... | 2 | 1% |

### Longest / most complex functions (all crates)

| file | fn | line | LOC | decision pts | max nesting | biggest match arms | magic numbers |
|---|---|---|---|---|---|---|---|
| town/places/spire.rs | spire | 209 | 280 | 22 | 4 | 0 | 111 |
| town/places/scrapyard.rs | scrapyard | 198 | 205 | 12 | 4 | 0 | 183 |
| town/drystone.rs | along | 256 | 177 | 46 | 3 | 4 | 110 |
| tex/garage.rs | paint_door | 238 | 176 | 37 | 6 | 4 | 164 |
| town/places/fair.rs | fair | 18 | 158 | 12 | 3 | 0 | 125 |
| tex/newbuild.rs | hoarding_atlas | 414 | 155 | 26 | 4 | 16 | 213 |
| app/commands.rs | command | 184 | 152 | 87 | 4 | 45 | 16 |
| gesture.rs | body | 559 | 150 | 42 | 2 | 38 | 179 |
| sim/crowd.rs | stay_update | 729 | 149 | 47 | 5 | 6 | 46 |
| tex/verge.rs | verge_atlas | 158 | 149 | 31 | 5 | 0 | 201 |
| town/hedge.rs | hedge_cards | 464 | 148 | 49 | 4 | 4 | 90 |
| render/blend.rs | settle | 455 | 147 | 37 | 4 | 2 | 8 |
| render/traps.rs | sync_animals | 258 | 147 | 43 | 4 | 4 | 20 |
| boxing.rs | pose_aimed | 675 | 142 | 26 | 3 | 3 | 137 |
| beasts.rs | animate_horse | 243 | 140 | 31 | 4 | 5 | 152 |
| render.rs | new | 540 | 139 | 2 | 2 | 0 | 11 |
| sim/hazards.rs | update_props | 552 | 138 | 40 | 6 | 3 | 37 |
| town/farm.rs | house | 613 | 138 | 42 | 5 | 4 | 173 |
| town/places/school.rs | school | 20 | 137 | 12 | 4 | 0 | 195 |
| stealth.rs | update_guards | 955 | 135 | 43 | 5 | 0 | 11 |
| plan.rs | parse | 272 | 134 | 64 | 6 | 9 | 0 |
| town/places/allot.rs | plan | 199 | 134 | 38 | 5 | 0 | 39 |
| town/drystone.rs | wall | 42 | 133 | 31 | 3 | 2 | 50 |
| story/gen.rs | scenario | 243 | 131 | 26 | 5 | 13 | 0 |
| town/newbuild/yard.rs | compound | 466 | 130 | 15 | 4 | 0 | 336 |
| roads/layout.rs | plots | 1024 | 128 | 44 | 5 | 3 | 17 |
| roads/ground/meet.rs | settle | 108 | 126 | 54 | 6 | 2 | 5 |
| sim/camera.rs | update_camera | 155 | 124 | 39 | 3 | 2 | 45 |
| story/director.rs | start_at | 483 | 124 | 49 | 4 | 3 | 3 |
| town/gatehouse.rs | masonry | 194 | 124 | 22 | 2 | 0 | 92 |

### Biggest match statements

| file | fn | arms |
|---|---|---|
| signfont.rs | glyph_of | 75 |
| app/commands.rs | command | 45 |
| gesture.rs | body | 38 |
| sim/cue.rs | apply | 25 |
| story/data.rs | parse_scene | 25 |
| town/dress.rs | front_light | 25 |
| story/data.rs | parse_effects | 24 |
| gesture.rs | once | 22 |
| story.rs | command | 22 |
| story/data.rs | parse_stage | 22 |
| story/data.rs | parse_event | 21 |
| record.rs | set | 20 |

Functions nested 7+ braces deep: 8; with > 100 decision points: 0; > 50: 11

### Tuning numbers: literals in function bodies vs named constants

Non-trivial float literals inside function bodies: 30970; named `const` items: 2256 (ratio 14:1).

| file | code lines | magic literals | per 100 lines | consts | lines >160 chars | longest line |
|---|---|---|---|---|---|---|
| tex/fronts.rs | 920 | 1509 | 164 | 3 | 3 | 186 |
| tex.rs | 2025 | 1399 | 69 | 95 | 11 | 188 |
| town/farm.rs | 1271 | 1088 | 86 | 14 | 11 | 243 |
| town/newbuild/yard.rs | 624 | 936 | 150 | 10 | 15 | 255 |
| town.rs | 1562 | 904 | 58 | 29 | 17 | 296 |
| gesture.rs | 648 | 787 | 121 | 51 | 21 | 411 |
| town/stadium.rs | 608 | 662 | 109 | 14 | 10 | 262 |
| town/docks.rs | 486 | 648 | 133 | 11 | 5 | 219 |
| town/places/allot.rs | 1395 | 618 | 44 | 13 | 0 | 100 |
| tex/superstore.rs | 408 | 601 | 147 | 13 | 4 | 182 |
| town/works.rs | 464 | 592 | 128 | 12 | 1 | 176 |
| town/newbuild/house.rs | 832 | 570 | 69 | 16 | 9 | 233 |
| town/camp.rs | 371 | 548 | 148 | 5 | 8 | 224 |
| signfont.rs | 271 | 454 | 168 | 9 | 2 | 166 |
| town/places/pier.rs | 759 | 429 | 57 | 13 | 0 | 107 |
| tex/newbuild.rs | 480 | 400 | 83 | 32 | 2 | 178 |
| beasts.rs | 692 | 398 | 58 | 22 | 13 | 258 |
| town/pubs.rs | 306 | 393 | 128 | 8 | 1 | 168 |
| fx.rs | 602 | 391 | 65 | 5 | 13 | 274 |
| town/station.rs | 403 | 383 | 95 | 7 | 4 | 208 |
| models.rs | 247 | 370 | 150 | 13 | 2 | 248 |
| tex/allot.rs | 418 | 355 | 85 | 27 | 1 | 180 |
| tex/hedge.rs | 438 | 355 | 81 | 27 | 7 | 176 |
| ragdoll/fall.rs | 291 | 351 | 121 | 2 | 19 | 212 |
| sim/crowd.rs | 693 | 334 | 48 | 11 | 11 | 220 |

Lines over 160 characters: 1028 of 97512 code lines (1.1%).
Files over 1000 code lines: 15 (fight.rs 2234, tex.rs 2025, render/people.rs 1609, town.rs 1562, roads/ground.rs 1439, town/places/allot.rs 1395, strays.rs 1275, town/farm.rs 1271, sim/cars.rs 1234, stealth.rs 1206, story/director.rs 1190, story/data.rs 1143, meshgen.rs 1131, sim/people.rs 1021, roads/layout.rs 1010); they hold 21% of all Rust code lines.

## Stringly-typed contracts (generated by contracts.py)

### Harness commands

`App::commands`: 77; README command rows: 77; scenario files: 225

- commands not documented in README: none
- README rows that are no command: none
- runner steps that hide a command (it never reaches the game): none
- scenario ops neither harness-native nor a command (a run fails "unknown step"): ['click', 'else', 'end', 'fire', 'hold', 'if', 'key', 'mouse', 'pad', 'release', 'tap', 'wait']
- arms never used by any scenario: ['animq', 'bolt', 'perf', 'prej', 'way']

### Snapshot fields

Keys produced by the 46 snapshot functions: 533 (+106 from the page, main.js). Keys the scenarios assert on: 439. README-documented: 591 of the produced.

- asserted in scenarios but produced by no snapshot function (assertion can only fail, or pass vacuously with `!=`): ['big_text', 'pad_setup', 'pad_setup_step', 'toast_last']
- produced but never asserted anywhere: 203 (air_h, alerted, aq, armor, blend_cause, blend_held, blend_on, blends, blown, boarding, bout_count, box_block, box_daze, box_foe, box_foe_daze, box_foe_dist, box_foe_guard, box_foe_stamina, box_guard, box_losses, box_move, box_stamina, box_stance, box_street, box_wins, bus_dist, cam, cam_pitch, canvas_h, canvas_w, car_mph, clock, clock_min, clocks_d, clocks_gain, clocks_tick, cob_card, cob_cards, cob_carriage, cob_days ...)
- produced but not in README: ['feedback_leaked', 'feedback_log_lines', 'feedback_moved', 'feedback_open', 'feedback_opened', 'feedback_sent', 'feedback_sent_details', 'feedback_sent_rating', 'feedback_sent_text', 'feedback_status', 'g1_cause', 'g1_dist', 'g1_lx', 'g1_lz', 'g1_state', 'g1_sus', 'g2_cause', 'g2_dist', 'g2_lx', 'g2_lz', 'g2_state', 'g2_sus', 'g3_cause', 'g3_dist', 'g3_lx', 'g3_lz', 'g3_sus', 'hud_overlap', 'opacityProperty', 'radio_caption', 'radio_duck', 'radio_heard', 'radio_hud', 'radio_idx', 'radio_on', 'radio_playing', 'radio_pos', 'radio_quiet', 'radio_ready', 'radio_track', 'radio_tracks', 'radio_vol', 'score_cue', 'score_on', 'score_playing', 'telemetry_privacy', 'visibilityProperty']
- documented in README but not produced: ['big_text', 'car_ai', 'chore_core', 'fore_l', 'goal_l', 'goal_r', 'goal_w', 'graze_ok', 'held_l', 'held_r', 'jobs_overview', 'nothing_pops_in_near_the_camera_across_the_tiles', 'pad_setup', 'pad_setup_step', 'pad_setup_total', 'pen_k', 'red_amber', 'root_at', 'shin_l', 'soft_ground_numbers', 'thigh_l', 'toast_last', 'toast_text', 'upper_l'] (heuristic: only names that look like fields)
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
| 5ab52abe Merge the first ten minutes (FT1–FT10): hints when first needed, Conti | 6 | 8 | sim.rs, app.rs, lib.rs, director.rs, main.js, README.md |
| 37280240 Merge mobility scooters: old lads ride them on the pavements, and Ladj | 5 | 1 | sim.rs, render.rs, lib.rs, main.js, README.md |
| 4051ea51 Merge the derby egg: seven vans driven onto The Green start a demoliti | 4 | 1 | render.rs, lib.rs, main.js, README.md |
| 867a05a1 Merge horsemanship H6–H8, H10, H11: keeping the cob, how he goes as he | 3 | 4 | sim.rs, lib.rs, main.js |
| 736548c5 Merge branch 'proficiency' | 3 | 1 | lib.rs, main.js, README.md |
| 1f410b13 Merge branch 'derby-wrecks' | 3 | 1 | sim.rs, main.js, README.md |
| b3bb7bb4 Merge race animations: a trap driver's body by pace and effort (rule d | 3 | 1 | sim.rs, render.rs, lib.rs |
| 28bc2e88 Merge telemetry-client: the anonymous stats sender, off (STATS = false | 3 | 0 | main.js, hw.mjs, README.md |
| 1fdd5c48 Merge the feedback form: a Bun+SQLite service in Docker and the page f | 3 | 0 | main.js, hw.mjs, README.md |
| b7b65842 Merge branch 'pickup-glow' | 2 | 2 | app.rs, render.rs |
| 37e8ff7a Merge country lanes, second pass: the wall's own stone, gateways, Augu | 2 | 2 | lib.rs, main.js |
| 307cf42f Merge branch 'race-routes' | 2 | 1 | lib.rs, README.md |
| 591726b8 Merge the arcade egg: three pub-yard wins on the trot bring Ben and Wh | 2 | 1 | main.js, README.md |
| 0c7999c8 Merge match gestures into real matches: the men at the start shake on  | 2 | 1 | hw.mjs, README.md |
| f7b44e5f Merge doors (T-D1, T-D2) and haunch: round a vehicle to the nearer doo | 2 | 1 | sim.rs, app.rs |
| fae76b66 Merge maint-render-edges | 2 | 0 | app.rs, render.rs |
| 59c69b9d Merge camp solids: the hide's reach, every camp prop and tethered cob  | 2 | 0 | sim.rs, director.rs |
| 05dbe0f8 Merge running people down: the police come, and it pays nothing | 1 | 1 | app.rs |
| eb9100c2 Merge the cob's tending: Ladjo's chores with bucket, mallet, brush and | 1 | 1 | render.rs |
| e3b1bdc9 Merge pickup-looks: pickups as a red heart, a black hoody and an ammun | 1 | 0 | render.rs |
| eca45487 Merge the first-ten-minutes audit (FT1-FT10, questions) and two page f | 1 | 0 | main.js |
| efae8ffc Merge branch 'arcade-fix' | 0 | 1 |  |
| a65727f8 Merge branch 'scooter-tune' | 0 | 1 |  |
| 29fdb1d0 Merge trotting matches H12–H14: two courses on the lanes, rivals, the  | 0 | 1 |  |
| 41fa4d04 Merge branch 'hit-flaky' | 0 | 0 |  |
| 1324f3da Merge maint-score-log-split-plan | 0 | 0 |  |
| 28f2c4a5 Merge maint-egg-tests | 0 | 0 |  |
| 22992a0d Merge maint-banger-rules | 0 | 0 |  |
| f50ab38b Merge the cob remodelled: one smooth form of muscle and bone, hair tha | 0 | 0 |  |
| b5f8641e Merge the horsemanship plan and questions (H6-H18) | 0 | 0 |  |

Mean: 1.8 hub files per merge, over the last 30 merges into main.


## Tests (generated by tests.py)

core #[test] functions: 806 (39 #[ignore]d: reports/pictures run by hand). 401 (50%) build the whole game state (Sim/App/Render/World) - end-to-end in process; 405 test a module through its own API.
Modules with no tests: 101 holding 20127 of 92990 code lines (22%).

| module | code LOC | tests | ignored | end-to-end | test LOC | tests per kLOC |
|---|---|---|---|---|---|---|
| town::places::allot | 1395 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::house | 832 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::edges | 651 | 0 | 0 | 0 | 0 | 0.0 |
| app::commands | 633 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::yard | 624 | 0 | 0 | 0 | 0 | 0.0 |
| town::stadium | 608 | 0 | 0 | 0 | 0 | 0.0 |
| sim::cue | 520 | 0 | 0 | 0 | 0 | 0.0 |
| town::docks | 486 | 0 | 0 | 0 | 0 | 0.0 |
| town::works | 464 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::sight | 452 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::terrain | 425 | 0 | 0 | 0 | 0 | 0.0 |
| trotting::game | 404 | 0 | 0 | 0 | 0 | 0.0 |
| town::station | 403 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::fields | 401 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::nodes | 398 | 0 | 0 | 0 | 0 | 0.0 |
| town::drystone | 372 | 0 | 0 | 0 | 0 | 0.0 |
| town::camp | 371 | 0 | 0 | 0 | 0 | 0.0 |
| town::quarry | 364 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::scrapyard | 363 | 0 | 0 | 0 | 0 | 0.0 |
| town::far | 308 | 0 | 0 | 0 | 0 | 0.0 |
| town::pubs | 306 | 0 | 0 | 0 | 0 | 0.0 |
| town::gatehouse | 304 | 0 | 0 | 0 | 0 | 0.0 |
| town::sitepave | 282 | 0 | 0 | 0 | 0 | 0.0 |
| town::clocks | 278 | 0 | 0 | 0 | 0 | 0.0 |
| beasts::hooves | 274 | 0 | 0 | 0 | 0 | 0.0 |
| boxing::tune | 253 | 0 | 0 | 0 | 0 | 0.0 |
| town::softclocks | 221 | 0 | 0 | 0 | 0 | 0.0 |
| render::moves | 216 | 0 | 0 | 0 | 0 | 0.0 |
| trotshow | 197 | 0 | 0 | 0 | 0 | 0.0 |
| trotting::rival | 193 | 0 | 0 | 0 | 0 | 0.0 |
| town::layers | 185 | 0 | 0 | 0 | 0 | 0.0 |
| roads::ground::meet | 183 | 0 | 0 | 0 | 0 | 0.0 |
| puppets | 179 | 0 | 0 | 0 | 0 | 0.0 |
| render::telly | 179 | 0 | 0 | 0 | 0 | 0.0 |
| trotting::panda | 175 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::plots | 175 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::fair | 169 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::field | 168 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::folly | 161 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::market | 161 | 0 | 0 | 0 | 0 | 0.0 |
| render::tack | 159 | 0 | 0 | 0 | 0 | 0.0 |
| sim::progress | 156 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::school | 150 | 0 | 0 | 0 | 0 | 0.0 |
| eggs | 142 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::busstation | 141 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::shore | 140 | 0 | 0 | 0 | 0 | 0.0 |
| gesture::matchday | 138 | 0 | 0 | 0 | 0 | 0.0 |
| town::newbuild::spots | 135 | 0 | 0 | 0 | 0 | 0.0 |
| render::signals | 134 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::humps | 131 | 0 | 0 | 0 | 0 | 0.0 |
| sim::known | 130 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::kit | 124 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::viaducts | 121 | 0 | 0 | 0 | 0 | 0.0 |
| onhome | 120 | 0 | 0 | 0 | 0 | 0.0 |
| sim::systems | 116 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::church | 115 | 0 | 0 | 0 | 0 | 0.0 |
| sim::verbs | 107 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::paths | 107 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::cemetery | 106 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::trig | 106 | 0 | 0 | 0 | 0 | 0.0 |
| town::dress | 105 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::enginehouse | 102 | 0 | 0 | 0 | 0 | 0.0 |
| firsts | 101 | 0 | 0 | 0 | 0 | 0.0 |
| feature | 99 | 0 | 0 | 0 | 0 | 0.0 |
| sim::mine | 99 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::grid | 98 | 0 | 0 | 0 | 0 | 0.0 |
| app::photo | 94 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::mast | 89 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::areas | 88 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::rails | 88 | 0 | 0 | 0 | 0 | 0.0 |
| render::pickglow | 87 | 0 | 0 | 0 | 0 | 0.0 |
| trotting::course | 84 | 0 | 0 | 0 | 0 | 0.0 |
| carrying | 82 | 0 | 0 | 0 | 0 | 0.0 |
| render::stealthgfx | 81 | 0 | 0 | 0 | 0 | 0.0 |
| render::strays | 81 | 0 | 0 | 0 | 0 | 0.0 |
| app::systems | 77 | 0 | 0 | 0 | 0 | 0.0 |
| sim::guest | 76 | 0 | 0 | 0 | 0 | 0.0 |
| sim::trap_feel | 75 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::shops | 75 | 0 | 0 | 0 | 0 | 0.0 |
| gfx::mirror | 74 | 0 | 0 | 0 | 0 | 0.0 |
| town::water | 69 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::walks | 68 | 0 | 0 | 0 | 0 | 0.0 |
| sim::hunt | 67 | 0 | 0 | 0 | 0 | 0.0 |
| sim::moto::thrown | 67 | 0 | 0 | 0 | 0 | 0.0 |
| sim::struck | 63 | 0 | 0 | 0 | 0 | 0.0 |
| derby::arena | 61 | 0 | 0 | 0 | 0 | 0.0 |
| render::doors | 58 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gate | 57 | 0 | 0 | 0 | 0 | 0.0 |
| derby::tally | 56 | 0 | 0 | 0 | 0 | 0.0 |
| (lib) | 56 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::viaduct | 52 | 0 | 0 | 0 | 0 | 0.0 |
| render::held | 50 | 0 | 0 | 0 | 0 | 0.0 |
| town::graph::sites | 48 | 0 | 0 | 0 | 0 | 0.0 |
| signals | 41 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::phonebox | 40 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::power | 39 | 0 | 0 | 0 | 0 | 0.0 |
| app::features | 36 | 0 | 0 | 0 | 0 | 0.0 |
| story::director::resume | 34 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::coursing | 34 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::hide | 33 | 0 | 0 | 0 | 0 | 0.0 |
| moveset | 32 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::newbuild | 29 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::prison | 29 | 0 | 0 | 0 | 0 | 0.0 |
| render::sitegfx | 26 | 0 | 0 | 0 | 0 | 0.0 |
| app::perf | 25 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::station | 24 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::camp | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::farm | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::pub | 22 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::harbour | 21 | 0 | 0 | 0 | 0 | 0.0 |
| sim::rig | 19 | 0 | 0 | 0 | 0 | 0.0 |
| (map) | 19 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::postoffice | 19 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::warehouse | 19 | 0 | 0 | 0 | 0 | 0.0 |
| sim::posing | 18 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::gasworks | 18 | 0 | 0 | 0 | 0 | 0.0 |
| sim::shown | 15 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::horses | 14 | 0 | 0 | 0 | 0 | 0.0 |
| grid | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::clocks | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::football | 13 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::chippy | 12 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::green | 12 | 0 | 0 | 0 | 0 | 0.0 |
| sun | 11 | 0 | 0 | 0 | 0 | 0.0 |
| town::places::supermarket | 10 | 0 | 0 | 0 | 0 | 0.0 |
| sim | 4234 | 37 | 2 | 35 | 1561 | 8.7 |
| render | 3750 | 19 | 0 | 10 | 797 | 5.1 |
| story::director | 2873 | 43 | 0 | 42 | 1727 | 15.0 |
| jobs | 2273 | 22 | 1 | 15 | 530 | 9.7 |
| fight | 2234 | 11 | 0 | 9 | 344 | 4.9 |
| tex | 2025 | 4 | 1 | 0 | 195 | 2.0 |
| town | 1562 | 1 | 0 | 0 | 18 | 0.6 |
| roads::ground | 1439 | 2 | 1 | 1 | 167 | 1.4 |
| strays | 1275 | 10 | 2 | 10 | 330 | 7.8 |
| town::farm | 1271 | 2 | 0 | 0 | 89 | 1.6 |
| stealth | 1206 | 8 | 0 | 4 | 149 | 6.6 |
| story::data | 1143 | 7 | 0 | 0 | 287 | 6.1 |
| meshgen | 1131 | 9 | 0 | 0 | 304 | 8.0 |
| roads::layout | 1010 | 4 | 0 | 0 | 85 | 4.0 |
| sim::moves | 946 | 15 | 1 | 15 | 442 | 15.9 |
| tex::fronts | 920 | 1 | 0 | 0 | 31 | 1.1 |
| animals | 882 | 6 | 0 | 6 | 223 | 6.8 |
| roads | 862 | 16 | 1 | 5 | 531 | 18.6 |
| story::check | 839 | 3 | 0 | 0 | 146 | 3.6 |
| gang | 830 | 6 | 0 | 5 | 186 | 7.2 |
| eggs::arcade | 823 | 4 | 0 | 4 | 149 | 4.9 |
| boxing | 808 | 9 | 0 | 0 | 311 | 11.1 |
| world | 768 | 3 | 0 | 1 | 63 | 3.9 |
| town::places::pier | 759 | 1 | 0 | 1 | 103 | 1.3 |
| scramblers | 731 | 6 | 0 | 5 | 171 | 8.2 |
| proficiency | 702 | 6 | 0 | 2 | 130 | 8.5 |
| sim::crowd | 693 | 5 | 0 | 4 | 165 | 7.2 |
| beasts | 692 | 9 | 0 | 3 | 354 | 13.0 |
| town::hedge | 688 | 2 | 0 | 0 | 41 | 2.9 |
| derby::round | 683 | 13 | 0 | 13 | 536 | 19.0 |
| gesture | 648 | 3 | 0 | 0 | 74 | 4.6 |
| fx | 602 | 2 | 0 | 0 | 68 | 3.3 |
| roads::build | 598 | 3 | 0 | 2 | 75 | 5.0 |
| roads::patterns | 592 | 5 | 0 | 0 | 175 | 8.4 |
| render::blend | 586 | 14 | 0 | 2 | 328 | 23.9 |
| app | 541 | 37 | 5 | 33 | 1883 | 68.4 |
| prejudice | 531 | 4 | 0 | 3 | 108 | 7.5 |
| town::graph::roadside | 501 | 4 | 1 | 1 | 136 | 8.0 |
| story::gen | 490 | 4 | 0 | 0 | 73 | 8.2 |
| town::places::spire | 481 | 2 | 0 | 2 | 118 | 4.2 |
| tex::newbuild | 480 | 1 | 0 | 0 | 31 | 2.1 |
| town::places | 470 | 7 | 0 | 2 | 412 | 14.9 |
| sim::carry | 447 | 6 | 0 | 5 | 291 | 13.4 |
| sim::parking | 446 | 16 | 3 | 10 | 609 | 35.9 |
| tex::hedge | 438 | 1 | 0 | 0 | 37 | 2.3 |
| face | 435 | 3 | 0 | 0 | 67 | 6.9 |
| sim::graph | 435 | 3 | 0 | 1 | 79 | 6.9 |
| record | 424 | 8 | 0 | 2 | 180 | 18.9 |
| render::motos | 420 | 3 | 0 | 0 | 53 | 7.1 |
| tex::allot | 418 | 2 | 0 | 0 | 43 | 4.8 |
| plan | 410 | 3 | 0 | 0 | 43 | 7.3 |
| town::rock | 410 | 2 | 0 | 1 | 83 | 4.9 |
| courses | 408 | 4 | 1 | 2 | 235 | 9.8 |
| tex::superstore | 408 | 1 | 0 | 0 | 32 | 2.5 |
| story::director::days | 399 | 7 | 0 | 6 | 271 | 17.5 |
| races | 397 | 3 | 0 | 2 | 78 | 7.6 |
| town::newbuild | 391 | 3 | 1 | 1 | 78 | 7.7 |
| roads::picture | 386 | 3 | 0 | 1 | 85 | 7.8 |
| town::graph | 386 | 34 | 6 | 6 | 2397 | 88.1 |
| tex::decals | 385 | 2 | 0 | 0 | 38 | 5.2 |
| site | 374 | 5 | 0 | 3 | 187 | 13.4 |
| story::director::jump | 372 | 3 | 0 | 3 | 65 | 8.1 |
| footing | 363 | 7 | 4 | 3 | 651 | 19.3 |
| tex::garage | 359 | 1 | 0 | 0 | 33 | 2.8 |
| cob | 350 | 3 | 0 | 3 | 63 | 8.6 |
| story::director::act | 346 | 4 | 0 | 4 | 131 | 11.6 |
| farmyard | 341 | 7 | 1 | 5 | 322 | 20.5 |
| town::furniture | 324 | 2 | 1 | 2 | 127 | 6.2 |
| render::derby | 320 | 8 | 0 | 5 | 236 | 25.0 |
| docks | 307 | 5 | 0 | 0 | 82 | 16.3 |
| roads::signals | 307 | 4 | 0 | 1 | 105 | 13.0 |
| render::eggs | 303 | 2 | 0 | 1 | 63 | 6.6 |
| trotting::match_tests | 293 | 6 | 1 | 6 | 0 | 20.5 |
| town::signs | 293 | 1 | 0 | 0 | 28 | 3.4 |
| ragdoll::fall | 291 | 3 | 0 | 0 | 62 | 10.3 |
| trotting | 291 | 1 | 0 | 1 | 94 | 3.4 |
| look | 287 | 2 | 0 | 0 | 44 | 7.0 |
| signfont | 271 | 2 | 0 | 0 | 29 | 7.4 |
| tex::verge | 266 | 1 | 0 | 0 | 26 | 3.8 |
| story::director::bed | 262 | 3 | 0 | 3 | 106 | 11.5 |
| gfx | 258 | 4 | 0 | 0 | 97 | 15.5 |
| town::solid_tests | 258 | 2 | 0 | 0 | 0 | 7.8 |
| tex::works | 249 | 1 | 0 | 0 | 18 | 4.0 |
| ride_on | 248 | 6 | 0 | 4 | 241 | 24.2 |
| models | 247 | 3 | 0 | 0 | 62 | 12.1 |
| js | 244 | 2 | 0 | 0 | 55 | 8.2 |
| boxing::contact | 243 | 2 | 0 | 1 | 49 | 8.2 |
| roads::hill | 243 | 3 | 0 | 2 | 43 | 12.3 |
| tex::townhall | 242 | 2 | 0 | 1 | 41 | 8.3 |
| cattle_grid | 238 | 3 | 0 | 0 | 51 | 12.6 |
| sim::moto::mount | 238 | 2 | 0 | 2 | 112 | 8.4 |
| town::places::wayside | 233 | 2 | 0 | 0 | 35 | 8.6 |
| render::animq | 227 | 6 | 0 | 6 | 317 | 26.4 |
| town::superstore | 226 | 1 | 0 | 0 | 39 | 4.4 |
| sim::horsebox | 222 | 6 | 0 | 5 | 359 | 27.0 |
| ragdoll | 216 | 7 | 0 | 0 | 168 | 32.4 |
| gesture::tend | 210 | 2 | 0 | 0 | 28 | 9.5 |
| render::folk | 208 | 1 | 0 | 1 | 33 | 4.8 |
| render::eggs::arcade | 205 | 8 | 0 | 1 | 251 | 39.0 |
| town::graph::lxing | 197 | 1 | 0 | 0 | 38 | 5.1 |
| boxing::mind | 194 | 6 | 0 | 0 | 178 | 30.9 |
| trotting::moments | 185 | 1 | 0 | 1 | 36 | 5.4 |
| sim::doors | 184 | 2 | 0 | 1 | 179 | 10.9 |
| cob::keep | 175 | 2 | 0 | 0 | 48 | 11.4 |
| sim::camp_tests | 172 | 3 | 1 | 0 | 0 | 17.4 |
| tex::limestone | 171 | 1 | 0 | 0 | 22 | 5.8 |
| town::graph::bridges | 171 | 2 | 0 | 2 | 179 | 11.7 |
| boxing::aim | 167 | 3 | 0 | 0 | 65 | 18.0 |
| driven | 167 | 2 | 0 | 2 | 78 | 12.0 |
| sim::scooter | 167 | 5 | 0 | 1 | 104 | 29.9 |
| town::places::townhall | 166 | 2 | 0 | 2 | 50 | 12.0 |
| derby | 158 | 4 | 0 | 3 | 194 | 25.3 |
| gesture::varder | 154 | 4 | 0 | 0 | 81 | 26.0 |
| render::vardergfx | 153 | 3 | 0 | 3 | 104 | 19.6 |
| render::fightgfx | 150 | 1 | 0 | 0 | 12 | 6.7 |
| story | 148 | 12 | 1 | 2 | 312 | 81.1 |
| ride | 145 | 7 | 0 | 7 | 200 | 48.3 |
| matchday | 144 | 2 | 0 | 1 | 47 | 13.9 |
| story::mouth | 139 | 4 | 0 | 0 | 84 | 28.8 |
| tex::dial | 131 | 1 | 0 | 1 | 25 | 7.6 |
| sim::moto | 127 | 12 | 2 | 5 | 262 | 94.5 |
| coats | 127 | 2 | 0 | 0 | 40 | 15.7 |
| plant | 123 | 1 | 0 | 1 | 36 | 8.1 |
| render::drive | 123 | 2 | 0 | 0 | 42 | 16.3 |
| sim::pops | 121 | 3 | 0 | 3 | 207 | 24.8 |
| town::shopfronts | 115 | 3 | 0 | 0 | 33 | 26.1 |
| eggs::genie | 109 | 7 | 0 | 7 | 189 | 64.2 |
| sim::trailer | 109 | 1 | 0 | 0 | 36 | 9.2 |
| story::director::dip | 107 | 2 | 0 | 0 | 44 | 18.7 |
| render::clocks | 106 | 1 | 0 | 1 | 18 | 9.4 |
| math | 103 | 2 | 0 | 0 | 59 | 19.4 |
| sim::way | 102 | 2 | 0 | 2 | 61 | 19.6 |
| clocks | 99 | 4 | 0 | 2 | 90 | 40.4 |
| town::graph::forks | 97 | 2 | 1 | 1 | 162 | 20.6 |
| scooters | 96 | 1 | 0 | 1 | 35 | 10.4 |
| tex::softtrees | 94 | 1 | 0 | 0 | 39 | 10.6 |
| roads::spots | 90 | 2 | 0 | 1 | 50 | 22.2 |
| beasts::tended | 88 | 1 | 0 | 0 | 12 | 11.4 |
| roads::humps | 87 | 4 | 1 | 1 | 89 | 46.0 |
| garden | 81 | 1 | 0 | 1 | 48 | 12.3 |
| render::farmgfx | 81 | 1 | 0 | 0 | 45 | 12.3 |
| roads::sites | 81 | 1 | 0 | 0 | 22 | 12.3 |
| boxing::weight | 79 | 2 | 0 | 0 | 43 | 25.3 |
| boxing::footwork | 76 | 5 | 0 | 0 | 90 | 65.8 |
| jobs::labour | 76 | 4 | 0 | 3 | 114 | 52.6 |
| boxing::ring | 75 | 8 | 0 | 3 | 228 | 106.7 |
| eggs::yardman | 73 | 2 | 0 | 1 | 53 | 27.4 |
| sim::bus | 73 | 2 | 0 | 1 | 57 | 27.4 |
| town::plant | 72 | 2 | 0 | 0 | 56 | 27.8 |
| render::scooters | 69 | 1 | 0 | 0 | 14 | 14.5 |
| json | 66 | 2 | 0 | 0 | 18 | 30.3 |
| town::places::kind | 66 | 1 | 0 | 0 | 47 | 15.2 |
| weather | 63 | 1 | 0 | 0 | 19 | 15.9 |
| roads::bus | 63 | 1 | 0 | 1 | 37 | 15.9 |
| terrain | 61 | 1 | 0 | 0 | 33 | 16.4 |
| busker | 60 | 1 | 0 | 1 | 37 | 16.7 |
| trotting::gait | 60 | 2 | 0 | 0 | 56 | 33.3 |
| varder | 60 | 1 | 0 | 0 | 23 | 16.7 |
| daytime | 59 | 2 | 0 | 0 | 36 | 33.9 |
| eggs::mushroom | 59 | 1 | 0 | 1 | 34 | 16.9 |
| compare | 58 | 1 | 0 | 0 | 16 | 17.2 |
| sim::dumper | 57 | 3 | 0 | 0 | 71 | 52.6 |
| dev | 54 | 2 | 0 | 2 | 49 | 37.0 |
| boxing::tells | 42 | 2 | 0 | 0 | 79 | 47.6 |
| sim::rngs | 42 | 1 | 0 | 0 | 18 | 23.8 |
| sim::quad | 41 | 2 | 0 | 0 | 49 | 48.8 |
| roads::named | 41 | 2 | 0 | 0 | 36 | 48.8 |
| trotting::stake | 39 | 2 | 0 | 0 | 44 | 51.3 |
| act | 38 | 1 | 0 | 0 | 17 | 26.3 |
| boxing::buffer | 37 | 6 | 0 | 0 | 131 | 162.2 |
| boxing::wear | 36 | 1 | 0 | 0 | 51 | 27.8 |
| sim::tractor | 36 | 2 | 0 | 0 | 44 | 55.6 |
| sim::parts | 34 | 1 | 0 | 0 | 21 | 29.4 |
| sim::rescue | 30 | 1 | 0 | 1 | 17 | 33.3 |
| radio | 28 | 1 | 0 | 0 | 9 | 35.7 |
| town::mushrooms | 26 | 1 | 0 | 0 | 24 | 38.5 |
| cob::card | 23 | 1 | 0 | 0 | 11 | 43.5 |
| boxing::winded | 19 | 3 | 0 | 0 | 88 | 157.9 |
| cob::feel | 19 | 1 | 0 | 0 | 18 | 52.6 |
| boxing::bottle | 8 | 1 | 0 | 0 | 27 | 125.0 |
| sim::pickup | 6 | 1 | 0 | 0 | 16 | 166.7 |

By component (a submodule may be covered by its parent's tests): no tests at all in trotshow (197 LOC), puppets (179 LOC), onhome (120 LOC), firsts (101 LOC), feature (99 LOC), carrying (82 LOC), (lib) (56 LOC), signals (41 LOC), moveset (32 LOC). Test density per component: town 3.5/kLOC, sim 12.5/kLOC, render 9.0/kLOC, story 12.0/kLOC, tex 3.0/kLOC, roads 8.4/kLOC, jobs 11.1/kLOC, fight 4.9/kLOC, boxing 23.6/kLOC, trotting 7.0/kLOC, app 26.3/kLOC, strays 7.8/kLOC, eggs 11.6/kLOC, stealth 6.6/kLOC, gesture 7.8/kLOC, meshgen 8.0/kLOC, beasts 9.5/kLOC, derby 17.7/kLOC, animals 6.8/kLOC, gang 7.2/kLOC, world 3.9/kLOC, scramblers 8.2/kLOC, proficiency 8.5/kLOC, fx 3.3/kLOC, cob 12.3/kLOC, prejudice 7.5/kLOC, ragdoll 19.7/kLOC, face 6.9/kLOC, record 18.9/kLOC, plan 7.3/kLOC, courses 9.8/kLOC, races 7.6/kLOC, site 13.4/kLOC, footing 19.3/kLOC, farmyard 20.5/kLOC, gfx 12.0/kLOC, docks 16.3/kLOC

### Harness scenarios

225 scenarios; 40 assert nothing (pure screenshot/looking); 3327 expect/until checks in all; 2900 shot/burst steps.

Scenarios with at least one assertion, by system touched:

| system | scenarios | which |
|---|---|---|
| sim (core loop) | 105 | arcade, backyards, border, boundaries, boxing, bus, bypass-bridge, camp-solid, cattle-grid, cob-tend ... |
| animals | 46 | border, boundaries, bypass-bridge, cattle-grid, cobs, coursing, follow-camera, front, gang, green-horse ... |
| world/town | 42 | beck, blendswap, border, boxing, bus, clocks, docks, eggs, estate, farm-vehicles ... |
| story | 42 | clock, days-clock, days-job-night, days, devmenu, eggs, ending-camp, first-ten-nohints, first-ten, gazette-chaotic ... |
| jobs | 33 | boards, days-job-night, days, devmenu, fair-fight, fight-feel, gamepad-calibrate, gamepad, hit-reactions, job-boot ... |
| fight | 15 | arcade, boxing, fair-fight, fight-feel, fight-range, hit-reactions, small-faults, story-05-crossing-over, story-06-the-horse-fair, story-10-the-warehouse ... |
| fx | 9 | fire, job-lift, job-lost-repeat, moor-ground, parked, quay-edge, small-faults, trap, vehicles |
| gang | 4 | gang, stealth, story-05-crossing-over, story-11-the-road-back |
| bus | 2 | bus, townsfolk |
| sim::moves | 2 | front, moves |
| prejudice | 2 | gazette-chaotic, gazette-peaceful |
| radio | 2 | radio-story, radio |

Screenshot-only scenarios: anim-look, crag, districts, farms, garages, gestures, jet-street, mapfix, newbuild, patrol-alley-slab, patrol-author-junctions, patrol-beck-no-bridge, patrol-bypass-underbridge, patrol-corner-facets, patrol-fields-above, patrol-flat-boxes, patrol-flat-roofs, patrol-harbour-steps, patrol-ings-lane-stub, patrol-junction-step, patrol-mine, patrol-night-roads, patrol-rail-underbridge, patrol-slip-blob, patrol-staithe-steps, patrol-station, patrol-supermarket, patrol-turning-head, patrol-van-floor, patrol-wall-float, patrol-wet-puddles, player, quarry, shopfronts, sitepave, skeleton, supermarket-doors, title-still, walkcycle, water

## Change history (generated by history.py)

Non-merge commits: 940 (history spans 2026-11-21 .. 2026-12-11); merges: 289.
Files per non-merge commit (code+docs, generated excluded): median 5, p75 10, p90 18, max 219.
Areas per commit (core, webgpu, page, harness-code, scenarios, docs, tasks, blender, story, map-data ...): median 2, p90 5.

### Of 684 commits that touch core/src, the share that also touch ...

| area | commits | share |
|---|---|---|
| docs | 181 | 26% |
| tasks | 167 | 24% |
| harness-code | 165 | 24% |
| scenarios | 162 | 24% |
| tools | 161 | 24% |
| page | 85 | 12% |
| other | 73 | 11% |
| story | 50 | 7% |
| webgpu | 44 | 6% |
| blender | 41 | 6% |
| map-data | 25 | 4% |
| baked-assets | 12 | 2% |
| executor | 2 | 0% |

### Churn hotspots (commits x current lines)

| file | commits | lines churned | lines now | commits x lines |
|---|---|---|---|---|
| core/src/sim.rs | 146 | 8965 | 1846 | 269516 |
| core/src/fight.rs | 65 | 6783 | 3171 | 206115 |
| core/src/render.rs | 107 | 7853 | 1806 | 193242 |
| executor-wasm/main.js | 75 | 2774 | 2190 | 164250 |
| core/src/story/director/tests.rs | 61 | 2843 | 2034 | 124074 |
| core/src/story/director.rs | 80 | 4815 | 1480 | 118400 |
| core/src/render/people.rs | 48 | 3114 | 2146 | 103008 |
| core/src/sim/cars.rs | 62 | 2852 | 1609 | 99758 |
| core/src/app.rs | 125 | 3886 | 740 | 92500 |
| core/src/jobs.rs | 53 | 7509 | 1543 | 81779 |
| core/src/sim/people.rs | 47 | 2238 | 1471 | 69137 |
| core/src/gang.rs | 51 | 2627 | 1247 | 63597 |
| core/src/story/data.rs | 34 | 2400 | 1778 | 60452 |
| core/src/animals.rs | 44 | 2304 | 1346 | 59224 |
| core/src/sim/moves.rs | 32 | 2502 | 1683 | 53856 |
| core/src/stealth.rs | 31 | 3336 | 1644 | 50964 |
| core/src/app/tests.rs | 71 | 1456 | 705 | 50055 |
| core/src/story/director/stage.rs | 53 | 1988 | 859 | 45527 |
| map/src/town.rs | 21 | 110 | 1950 | 40950 |
| map/src/tex.rs | 15 | 290 | 2643 | 39645 |

### Temporal coupling: code files changed together in >= 4 commits (confidence = share of each file's commits)

| file A | file B | together | of A | of B |
|---|---|---|---|---|
| core/src/app.rs | core/src/sim.rs | 46 | 37% | 32% |
| core/src/app.rs | core/src/render.rs | 41 | 33% | 38% |
| core/src/sim.rs | core/src/sim/cars.rs | 38 | 26% | 61% |
| core/src/sim.rs | core/src/story/director.rs | 37 | 25% | 46% |
| core/src/story/director.rs | core/src/story/director/stage.rs | 35 | 44% | 66% |
| core/src/app.rs | executor-wasm/main.js | 34 | 27% | 45% |
| core/src/story/director.rs | core/src/story/director/tests.rs | 32 | 40% | 52% |
| core/src/render.rs | core/src/sim.rs | 30 | 28% | 21% |
| core/src/sim.rs | core/src/sim/people.rs | 29 | 20% | 62% |
| core/src/gang.rs | core/src/sim.rs | 29 | 57% | 20% |
| core/src/sim.rs | core/src/story/director/stage.rs | 28 | 19% | 53% |
| core/src/story/director/stage.rs | core/src/story/director/tests.rs | 27 | 51% | 44% |
| core/src/compare.rs | executor-wasm/dev.js | 26 | 96% | 81% |
| core/src/fight.rs | core/src/gang.rs | 25 | 38% | 49% |
| core/src/animals.rs | core/src/sim.rs | 24 | 55% | 16% |
| core/src/app.rs | core/src/js.rs | 22 | 18% | 88% |
| core/src/app.rs | core/src/app/commands.rs | 22 | 18% | 50% |
| core/src/jobs.rs | core/src/sim.rs | 22 | 42% | 15% |
| core/src/fight.rs | core/src/sim.rs | 22 | 34% | 15% |
| core/src/app.rs | core/src/app/tests.rs | 22 | 18% | 31% |
| core/src/lib.rs | core/src/sim.rs | 21 | 40% | 14% |
| core/src/sim.rs | core/src/sim/cue.rs | 20 | 14% | 69% |
| core/src/story/director/cut.rs | core/src/story/director/stage.rs | 20 | 62% | 38% |
| core/src/sim.rs | core/src/story/director/sight.rs | 20 | 14% | 61% |
| core/src/app.rs | harness/hw.mjs | 20 | 16% | 48% |
| core/src/app/commands.rs | core/src/sim.rs | 20 | 45% | 14% |
| core/src/sim/cars.rs | core/src/sim/people.rs | 20 | 32% | 43% |
| core/src/lib.rs | executor-wasm/main.js | 20 | 38% | 27% |
| core/src/app.rs | core/src/lib.rs | 20 | 16% | 38% |
| core/src/sim.rs | core/src/story/director/tests.rs | 20 | 14% | 33% |

Cross-area pairs among them (the change crossed a boundary): core/src/app.rs + executor-wasm/main.js (34); core/src/compare.rs + executor-wasm/dev.js (26); core/src/app.rs + harness/hw.mjs (20); core/src/lib.rs + executor-wasm/main.js (20); core/src/sim.rs + executor-wasm/main.js (20); executor-wasm/main.js + harness/hw.mjs (18); core/src/js.rs + executor-wasm/main.js (17); core/src/render.rs + executor-wasm/main.js (16); core/src/story/director.rs + executor-wasm/main.js (15); core/src/sim.rs + harness/hw.mjs (14); core/src/app/tests.rs + executor-wasm/main.js (14); core/src/lib.rs + harness/hw.mjs (13); core/src/render.rs + harness/hw.mjs (13); core/src/app.rs + tools/maint/contracts.py (12); core/src/render.rs + webgpu/src/lib.rs (12)

### Merge-conflict hotspots: files changed on both sides of a merge (289 merges)

| file | merges where both sides changed it |
|---|---|
| harness/README.md | 57 |
| core/src/render.rs | 47 |
| core/src/app/tests.rs | 47 |
| core/src/app.rs | 41 |
| core/src/sim.rs | 39 |
| executor-wasm/main.js | 36 |
| core/src/town/graph.rs | 33 |
| core/src/town.rs | 30 |
| harness/tasks/visual.md | 28 |
| core/src/town/graph/tests.rs | 27 |
| core/src/town/places/tests.rs | 27 |
| core/src/tex.rs | 25 |
| core/src/story/director.rs | 24 |
| core/src/lib.rs | 23 |
| core/src/sim/cars.rs | 23 |
| harness/docs/game.md | 22 |
| harness/hw.mjs | 21 |
| core/src/story/director/tests.rs | 19 |
| harness/tasks/playthrough.md | 19 |
| core/src/meshgen.rs | 19 |
| docs/STORY_PIPELINE.md | 18 |
| core/src/render/people.rs | 17 |
| tools/maint/REPORT.md | 15 |
| harness/TASKS.md | 15 |
| core/src/story/director/stage.rs | 14 |

## Duplication (generated by dup.py)

Window: 6 consecutive non-trivial lines, at least 120 normalised characters.

### exact: 2306 of 120958 lines (1.9%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| assets/person_kit.py | 216 | 1947 | 11% |
| assets/player.py | 196 | 802 | 24% |
| assets/hwm.py | 189 | 2074 | 9% |
| assets/carkit.py | 104 | 1234 | 8% |
| core/src/story/director/tests.rs | 102 | 1480 | 7% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| core/src/story/gen.rs | 59 | 381 | 15% |
| map/src/town/graph/tests.rs | 45 | 1413 | 3% |
| map/src/world.rs | 37 | 593 | 6% |
| assets/moto.py | 35 | 286 | 12% |
| webgpu/src/fire.rs | 32 | 268 | 12% |
| core/src/jobs/catalog.rs | 30 | 730 | 4% |
| core/src/trotting/match_tests.rs | 30 | 252 | 12% |
| core/src/story/data.rs | 27 | 899 | 3% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (99); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (40); assets/farm_parts.py ~ assets/moto.py (16); core/src/derby/round/tests.rs ~ core/src/derby/tests.rs (9); harness/firstvisit.mjs ~ harness/title.mjs (9); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (9); assets/horsebox.py ~ assets/plant.py (8); assets/quad.py ~ assets/tractor.py (8); assets/blendswap.py ~ assets/hwm.py (5); core/src/app/tests.rs ~ core/src/app/tests/told.rs (5); core/src/derby/round/tests.rs ~ core/src/render/derby/tests.rs (5); core/src/derby/tests.rs ~ core/src/render/derby/tests.rs (5); assets/quad.py ~ assets/scooter.py (4); assets/scooter.py ~ assets/tractor.py (4)

### renamed: 4865 of 120958 lines (4.0%) are inside a repeated window

| file | duplicated lines | lines | share |
|---|---|---|---|
| core/src/story/director/tests.rs | 225 | 1480 | 15% |
| assets/person_kit.py | 210 | 1947 | 11% |
| assets/player.py | 198 | 802 | 25% |
| assets/hwm.py | 151 | 2074 | 7% |
| map/src/tex/works.rs | 88 | 216 | 41% |
| map/src/tex.rs | 87 | 1654 | 5% |
| core/src/story/data.rs | 83 | 899 | 9% |
| tools/maint/tohtml.mjs | 76 | 84 | 90% |
| tools/signoff/tohtml.mjs | 76 | 86 | 88% |
| assets/carkit.py | 74 | 1234 | 6% |
| map/src/town/graph/tests.rs | 73 | 1413 | 5% |
| core/src/jobs/catalog.rs | 72 | 730 | 10% |
| map/src/tex/newbuild.rs | 69 | 386 | 18% |
| map/src/meshgen.rs | 67 | 816 | 8% |
| assets/horse.py | 66 | 732 | 9% |

Cross-file clone pairs (shared windows): assets/person_kit.py ~ assets/player.py (85); tools/maint/tohtml.mjs ~ tools/signoff/tohtml.mjs (56); assets/carkit.py ~ assets/hwm.py (29); map/src/tex/allot.rs ~ map/src/tex/hedge.rs (23); core/src/sim/dumper.rs ~ core/src/sim/tractor.rs (20); assets/farm_parts.py ~ assets/moto.py (16); assets/moto.py ~ assets/quad.py (13); assets/quad.py ~ assets/scooter.py (11); harness/firstvisit.mjs ~ harness/title.mjs (11); assets/moto.py ~ assets/scooter.py (8); assets/quad.py ~ assets/tractor.py (8); assets/scooter.py ~ assets/tractor.py (8); assets/shapes.py ~ assets/sheep.py (7); assets/moto.py ~ assets/tractor.py (7); assets/plant.py ~ assets/tractor.py (7)


## Docs, dead code, coupling to files (generated by docs.py)

### Do the docs' code references resolve?

| doc | path refs | resolve | symbol / test refs | resolve | unresolved (sample) |
|---|---|---|---|---|---|
| CLAUDE.md | 31 | 31 | 18 | 18 |  |
| map/MAP.md | 23 | 22 | 151 | 151 | harness/out/roads/town.png |
| harness/README.md | 90 | 88 | 33 | 32 | meshgen::embedded_png, story/*.rs, docs/pad.md |
| docs/STORY_PIPELINE.md | 57 | 56 | 20 | 20 | story/scenes/NN-name.txt |
| README.md | 30 | 30 | 0 | 0 |  |
| assets/CARS.md | 32 | 32 | 19 | 19 |  |
| assets/PEOPLE.md | 27 | 27 | 14 | 14 |  |
| harness/docs/animals.md | 18 | 18 | 14 | 13 | Sim::ride_snapshot |
| harness/docs/animq.md | 8 | 8 | 0 | 0 |  |
| harness/docs/blend.md | 16 | 16 | 1 | 1 |  |
| harness/docs/cob.md | 6 | 6 | 5 | 5 |  |
| harness/docs/derby.md | 6 | 6 | 3 | 3 |  |
| harness/docs/dev.md | 10 | 10 | 2 | 2 |  |
| harness/docs/eggs.md | 7 | 7 | 11 | 11 |  |
| harness/docs/farm.md | 10 | 10 | 6 | 5 | town::farm_kit |
| harness/docs/fight.md | 21 | 21 | 6 | 6 |  |
| harness/docs/firsts.md | 5 | 5 | 1 | 1 |  |
| harness/docs/game.md | 47 | 47 | 31 | 31 |  |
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
| harness/docs/proficiency.md | 5 | 5 | 2 | 2 |  |
| harness/docs/races.md | 5 | 4 | 8 | 7 | harness/out/roads/races.png, cargo test courses |
| harness/docs/record.md | 5 | 5 | 1 | 1 |  |
| harness/docs/scooters.md | 6 | 6 | 8 | 8 |  |
| harness/docs/site.md | 8 | 8 | 2 | 1 | town::site_spots |
| harness/docs/stealth.md | 6 | 6 | 4 | 4 |  |
| harness/docs/story.md | 18 | 18 | 0 | 0 |  |
| harness/docs/telemetry.md | 5 | 5 | 0 | 0 |  |
| harness/docs/trot.md | 7 | 7 | 18 | 18 |  |
| docs/story/actions.md | 15 | 13 | 22 | 22 | story/director/bed.rs, story/director/camera.rs |
| docs/story/cuts.md | 1 | 1 | 0 | 0 |  |
| docs/story/days.md | 6 | 6 | 2 | 2 |  |
| docs/story/narrators.md | 3 | 3 | 2 | 2 |  |
| docs/story/performance.md | 4 | 4 | 0 | 0 |  |
| docs/story/runtime.md | 6 | 6 | 6 | 6 |  |
| docs/story/sight.md | 3 | 3 | 0 | 0 |  |

Overall: 590/597 path refs and 427/432 symbol refs resolve (98.8%). Symbol checks are by name only (an item of that name exists somewhere), so this is an upper bound on accuracy.

### Markers

TODO/FIXME/XXX/HACK in 513 code files (200547 lines): 0. `#[allow(dead_code|unused)]`: 2 (core/src/render.rs 1, map/src/footing.rs 1).
"<NAME> HOOK" comments marking where a feature is wired into shared files: 172 in 34 files (render/people.rs 26, fight.rs 13, sim.rs 12, animals.rs 11, app.rs 11, render.rs 9, sim/people.rs 8, sim/cars.rs 7, gang.rs 6, story/director/stage.rs 6).

### include_bytes!/include_str! (compile-time coupling to data files)

79 includes; by top directory of the target: {'harness/': 3, 'core/': 4, 'executor-wasm/': 3, 'map/': 14, 'story/': 33, 'voice/': 2, 'game/': 20}. Files including: {'core/src/app/tests.rs': 5, 'core/src/js.rs': 4, 'core/src/prejudice.rs': 1, 'core/src/story/check.rs': 1, 'core/src/story/data.rs': 31, 'core/src/story/mouth.rs': 4, 'map/src/meshgen.rs': 17, 'map/src/plan.rs': 10, 'map/src/roads.rs': 1, 'map/src/roads/hill.rs': 1, 'map/src/roads/tests.rs': 1, 'webgpu/src/character.rs': 1, 'webgpu/src/grade.rs': 2}

### cfg switches

test: 233, feature="embed-models": 6, target_arch="wasm32": 3
