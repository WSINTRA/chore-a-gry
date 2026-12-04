# Maintenance review, 2026-11-28

Main at `0cf9068` (the varder sleeping merge). Baseline: `f3c13cd`, M19, where the 6.7 was
measured (2026-11-27 02:38). In the 17 hours between them, 46 merges and 44 other commits landed:
PF1-PF19 (far chunks, tile streaming, slabs, clusters, baked textures, quality presets), the
running clock, sleeping at the varder, story actions, the blend facility, bike mounts, ride-along,
the scramblers, the dev menu, the gamepad and beta page, the pier and spire, Duck Pond Meadow, the
Jet Street ground sink and the junction work. Most of it was written by agents working in parallel.

Analysis only: no game code changed. Three measuring tools were stale and got small fixes (see
"The tools"). Every number below comes from a script named beside it. The baseline was measured
again with the fixed tools, in a scratch worktree of `f3c13cd`, so each "before → now" pair
compares like with like.

## In plain English (for the author)

1. The score holds at **6.7 out of 10**. It was 5.9 two days ago and 6.7 after the M tasks. The
   exact figures are 6.73 at M19 and 6.67 now, a slight slip. The code grew 12% in 17 hours and
   the score held. The parallel work mostly followed the rules M1-M20 set up.
2. It held partly because the score cannot fall any further in four places. Those four parts
   are already at zero, and they got worse:
   - the simulation's central object (`Sim`), now 62 fields and 365 methods;
   - other files writing into `Sim`, up from 755 places to 883;
   - pairs of modules that depend on each other, up from 34 to 41;
   - functions over 100 lines, up from 54 to 60.

   The headline number hides that.
3. **The knot is growing by one module for each new feature.** The simulation, the features and
   the story form one tangle: none of them can change or be tested alone. It was 21 modules and
   is now 24. The new members are the scramblers, the ride-along and the dev menu. Each new
   feature keeps its state inside `Sim` and works by editing `Sim`, so each one joins the
   tangle. The clock, the varder and the story actions kept their state outside `Sim`, and
   they stayed out of the tangle. That proves it can be done. The redesign recommended before
   (option A, "cues from the director") needs your decision. Until then, the cheap rule is to
   keep new features out of `Sim`.
4. **Most merge clashes are now in the golden files.** 14 of the 46 merges really conflicted
   (replayed with git to check). 8 of those 14 were in the golden "told" files. The cause is
   mechanical:
   - each golden file begins with a hash line, so any two branches that re-bless the same file
     always collide on line 1;
   - two channels are "everything else" buckets: `shell_town` and `page`;
   - 11 of the 13 re-blesses of `shell_town` came from one number, the count of scene objects
     (`nodes`), which changes whenever anything visible is added.

   About a day's work fixes most of this (M21).
5. **The map's layering slipped.** M12 had made the base map layer (`world`) independent of the
   town builders. The pier and the spire, and the "feet on roads as drawn" work, made it reach
   back up. A new 4-module tangle (`world`, `roads`, `town`, `docks`) is the result. There are
   now seven different "how high is the ground here" functions. A single "footing" module would
   fix both problems (M23).
6. **The web page's JavaScript doubled, to 3,260 lines, and none of it has tests.** `main.js`
   is a merge hotspot again: one line lists everything the harness snapshot gathers, and the
   input sources are added up by hand in six lines. The mobile-layout agent working now will
   edit those same lines. M22 turns both into one-entry-per-line lists.
7. **The story is now interpreted in two places.** The dev menu's "jump to scene" replays
   story effects with its own copy of the rules, which quietly ignores any effect it does not
   know. Make the two share one function (M24, small).
8. **The tests are still the safety net.** New modules mostly came with tests (blend 9, moto 8,
   ride 7, scramblers 6). Three new files have none: `story/director/act.rs`,
   `gesture/varder.rs` and `render/vardergfx.rs`. The core tests take longer: 144 s for
   `cargo test --workspace` on a loaded Studio, against 116 s at M19.
9. **The abandoned start bike left nothing behind.** Its revert undid every line, but it shows
   that 13 scenarios assume he starts next to a car.
10. The cheapest first batch can run in parallel, about two days in all:
    - M21, the goldens;
    - M22, the page lists;
    - M24, one story-effects function;
    - M27, the busy task files;
    - M29, tools that complain when they go stale.

## Executive summary

**Overall: 6.7 / 10 (6.67), against 6.7 (6.73) at M19 and 5.9 on 2026-11-26** (`score.py`, same
formulas; the 5.9 would read about 6.0 with the fixed determinism check). Without the tool fixes
today's run read 6.4: that 0.3 drop was the tools going stale, not the code getting worse.

| Dimension (weight) | M19 `f3c13cd` | now `0cf9068` | what moved |
|---|---|---|---|
| 1 Module dependencies (15) | 4.9 | 5.0 | largest cycle 21/47 → 24/53 (ratio flat, more modules); mutual pairs 34 → 41 (sub-score already 0) |
| 2 Cohesion (12) | 4.8 | 4.7 | `Sim` methods 332 → 365 (sub-score 0); largest file 1,901 → 1,998 code lines (`tex.rs`) |
| 3 API surface (15) | 7.2 | 7.0 | outside writes to `Sim` 755 → 883 from 53 → 63 files (0.6 → 0) |
| 4 Change coupling (15) | 6.9 | 6.9 | hub files per feature 7.2 (fixed list of old features: stale, see below) |
| 5 Client contract (10) | 9.2 | 9.1 | client imports 37 → 41 core items |
| 6 Complexity (8) | 5.2 | 5.0 | fns >100 lines 54 → 60 (sub-score 1.1 → 0); >50 decision points 20 → 22 |
| 7 Tests (12) | 7.7 | 7.7 | tests 432 → 497; untested code 18% → 18%; harness checks 1,380 → 1,761 |
| 8 Duplication (5) | 8.8 | 8.9 | exact clones 2.1% → 2.0% |
| 9 Docs and hygiene (5) | 9.0 | 9.1 | doc references resolving 97.5% → 97.3% |
| 10 Build factors (3) | 5.2 | 4.5 | `chore_core` 32,309 → 37,271 code lines |

**Trend: 4.4 (first report) → 6.3 (after the epics) → 5.9 (2026-11-26) → 6.7 (M1-M20) → 6.7
(now).** The structural gains from M1-M20 held: features registered, steps and poses declared,
place kinds in their own files, textures by name, the map in its own crate. The new work used
those mechanisms (`feature::all`, `STEPS`, `POSES`, `places::KINDS`, `textures!`). What it did not
have was a mechanism for feature state outside `Sim`, a golden channel for new shell fields, a
home for raised surfaces, or a page-side registry. Each gap became a growing number or a merge
clash.

| Area | Grade | Trend since M19 | Key numbers (M19 → now) |
|---|---|---|---|
| Size and complexity | C+ | ↓ | core+map `.rs` 93,566 → 104,797 lines (+12%); fns >100 lines 54 → 60, >150 15 → 19, >200 3 → 3 (the longest 279 → 289) |
| Layering and dependencies | C | ↓ | largest cycle 21 → 24; new 4-cycle `docks/roads/town/world`; mutual pairs 34 → 41; upward edges 16 → 19 (`layers.py`, fixed list) |
| Module depth (`Sim`) | D+ | ↓ | fields 56 → 62, methods 332 → 365 in 29 files; outside writes 755 → 883; the story's writes into `Sim` 129 → 165 |
| Merge friction | C | ↔ | 14 of 46 merges conflicted; 8 of them in told goldens; `main.js` 3; `performance.md` 2 |
| Goldens | C+ | ↓ | told files touched by 17 of 44 commits; 22 of 44 commit messages mention a re-bless; `shell_town` in 13 |
| Unit tests | B | ↑ | 476 pass + 21 ignored (414 at M19); new modules mostly tested; 3 new files untested (632 code lines) |
| Page JS | D+ | ↓ | 1,538 → 3,260 lines (+112%) in 8 files; 0 tests; `main.js` 1,524 → 1,780 |
| Docs | B+ | ↔ | references 97.3%; new harness docs (`blend`, `dev`, `moto`, `pad`) indexed; CLAUDE.md and the page README list 3 of 9 page files |
| Build and test time | C | ↓ | test build 38 → 45 s; test run 116 → 144 s; incremental after `town.rs` 31 → 41 s (load 7-15) |

## Top risks, ranked by cost to future work

| # | Risk | Evidence | Cost if left |
|---|---|---|---|
| 1 | **The sim/feature/story knot grows with every feature.** A feature's state is a `Sim` field and its behaviour is `impl Sim`, so it depends on `sim` and `sim` on it. | Cycle 21 → 24: `scramblers`, `ride` and `dev` joined (`modgraph.py`); new mutual pairs `sim`↔`scramblers`, `sim`↔`ride`, `sim`↔`dev`, `feature`↔`scramblers`, `feature`↔`dev`. New `Sim` fields: `dev` (`sim.rs:111`), `tiles_each_step` (`:119`), `dispatch_t` (`:150`), `ride` (`:186`), `scram` (`:192`), `bark_ask` (`:195`). `Sim` methods +33 (ride 13, scramblers 14, mount 3). `RIDE HOOK` comments in 8 files besides `ride.rs` (`sim.rs`, `sim/people.rs` ×4, `sim/cars.rs`, `gang.rs`, `jobs/run.rs` ×4, `render/cars.rs`, `render/people.rs`, `render/traps.rs` ×4); `MOTO`/`SCRAMBLERS HOOK` in `sim/people.rs` ×7. The counter-example: `daytime.rs`, `act.rs` and `varder.rs` keep their state outside `Sim` and are not in the cycle. | Linear growth: each feature adds one module to the cycle and about 8 hook sites. It blocks `chore_sim`/`chore_story` (M19's remainder), and every "is he driving?" question needs another special case. |
| 2 | **Golden files built to conflict.** Each `.told` file starts with its hash, and the hash changes on every re-bless. Shell fields without a group fall into `shell_town`, and page calls into `page`. `nodes` (the count of scene nodes) moves with any visual addition. | Replayed merges (`git merge-tree`): `shell_town.told` conflicted in 5 merges, `page.told` 3, `feature_carry`/`feature_strays` 1 each. The hunk is line 1 (the hash) plus `nodes` (e.g. `5fb5977`). 11 of the 13 commits re-blessing `shell_town` changed `nodes`; the rest were new unassigned fields (`clock_*`, `ride_*`, `lamps_on`, `day_hint`). `page.told` moved for map data sent once (`lm`, `areas`, `names`, `net`), `motos` and `save`. Map changes (Duck Pond Meadow, kerb corners) re-blessed 4-6 channels each (`hubs.py` below). Default channel: `core/src/app/tests/told.rs:11`, `:95`. | Every pair of parallel branches that both add something visible clashes, however unrelated. The by-hand resolution step is where re-blessing becomes reflexive. |
| 3 | **Raised surfaces reopened the map's layering.** | `world::level_under` calls `crate::town::spire_level` (`map/src/world.rs:91-93`, from `0381f98`); `world::surface_y` calls `crate::town::road_top` (`world.rs:198`, from `cb06f5f`, P63); `roads/ground.rs:623,806,809` reads `world::PAVE_Y` (from `dda931b`, the ground sink). The result is a new 4-cycle `docks/roads/town/world` and new mutual pairs `town`↔`world`, `roads`↔`world`. `world.rs` now holds the pier's geometry (`PIER_*`, `pier_deck`, `pier_half`, `world.rs:137-180`), which `town/places/pier.rs` "builds to these numbers". There are seven height queries (`terrain`, `ground_y` with 363 callers, `road_y`, `floor_y`, `surface_y` with 41, `level_under`, `pier_deck`). `roads/ground.rs` grew 1,519 → 1,989 lines (+31%), with `sink` 98 lines. | M12's `world` → `town` cut is undone, and M10's "a kind is one file" is broken for anything you can stand on. The next pier-like place (a bandstand, a fire escape, a jetty) means editing `world.rs`, picking among seven height functions, and widening the cycle again. |
| 4 | **The page grew without structure or tests.** | Page JS 1,538 → 3,260 lines (`growth.py`): `gamepad.js` 479, `beta.js` 454, `dev.js` 373, `quality.js` 79, `controls.js` 55, `config.js` 22, `main.js` 1,780. `main.js:666`: one line spreads 8 `state()`s (it conflicted in 2 replayed merges, with the appended imports at `main.js:10`). `main.js:695-704`: keyboard, auto, test and pad input summed by hand in six lines, which the mobile agent's touch input will also edit. HTML escaping is written 4 times (`dev.js:26`, `beta.js:14`, `gamepad.js:349`, `main.js:406`). Capture-phase `keydown` handlers in 5 files (`beta.js:383` stops Escape). `quality.js:18` (`plainWater`) duplicates what `webgpu/src/quality.rs` decides. 0 JS tests; `contracts.py` did not even see the new modules' snapshot fields (fixed today). | `main.js` stays a top-3 hotspot (47 commits, 6 both-side merges). Key-order bugs between the menus will only be found by playing. |
| 5 | **The story's rules interpreted twice.** | `story/director/jump.rs:194-226` (`effects`) re-implements `Director::apply` (`director.rs:623`) for the story state, with `_ => {}` at `:224`; `jump.rs` has 5 more wildcard arms (`:148`, `:161`, `:340`, `:376`, `:415`). | A new state-changing effect works in play but is silently skipped by `story jump`. Dev jumps then start scenes in states a player never sees, and that kind of bug costs a whole playthrough to find. |
| 6 | **Long functions creep back towards the limits.** | `complexity.py`: `node_surface` 279 → 289 (`town/graph/nodes.rs:6`), `edge_surface` 242 → 251 (`edges.rs:304`), `update_animals` 178 → 199 (`animals.rs:413`), `sync_player` 94 → 146 (`render/people.rs:1756`), `load_step` 129 → 167 (`webgpu/src/lib.rs:185`); new: `scramblers::ride_tick` 159 (`scramblers.rs:484`), `render::blend::settle` 116, `render/people.rs::pose_figure` 113. Lines over 300 characters: `scramblers.rs:787` (523), `:820` (367), `main.js:1302` (515). | The same shape as before M16: agents append another arm to the function nearest the change. |
| 7 | **Append-at-the-end lists came back.** | `render::POSING` is one line of 11 lists (`render.rs:190`), and `feature::PROMPTS` is one line (`feature.rs:158`). `mod` declarations appended at the end conflicted (`render.rs`, merge `275a418`: `vardergfx` against `blend`); so did `places/kind.rs` (`2ecf425`) and the page's imports. | Every two features that pose something collide, as `feature::all` did before M3. |
| 8 | **Hot plan files.** | `harness/tasks/performance.md` is 885 lines, changed by 18 branches, with 2 real conflicts; `building-site.md` is 539. `harness/README.md` had both sides changed in 7 merges (no real conflict this time). | A repeat of `visual.md` before M18. |
| 9 | **Test time.** | `cargo test --workspace --release`: 144 s (core 106.7 s, map 35 s), against 116 s at M19; clean test build 45 s (38). A one-line change in `town.rs` takes 41 s to rebuild (31). Load 7.5-15 from the playthrough batch, so ±30%. The core binary's 107 s is probably set by a few end-to-end tests (`jump`'s "every scene and stage" test replays the story). | Every agent pays it on every change, and it grows with each scene. |
| 10 | **Two texture paths and three clocks.** | Baked KTX2 and runtime `tex::generate` both live (`webgpu/src/lib.rs:93-101,157`; `mats.rs:747`; `?tex=png`). "Clock" now means 3 things: the harness's `clock` field (`App::clock`, seconds of frames), the day's `DayClock`/`clock_*` (`daytime.rs`), and the soft clocks feature (`clocks.rs`, `clocks_*`), plus `CLOCK_MINUTES` (`config.js`). | Baked and generated can drift with only a freshness check between them. Readers and agents mistake one clock for another; `until clock` steps are easy to misread. |

## Size and growth (`tools/metrics/growth.py f3c13cd HEAD`)

| module | lines at M19 | now | change |
|---|---|---|---|
| core+map src/render | 5,735 | 8,469 | **+48%** (`blend.rs` 892, `motos.rs` 517, `far.rs` +589/-, `vardergfx.rs` 197, `people.rs` +546) |
| core+map src/(top-level files) | 23,784 | 26,549 | +12% (`scramblers.rs` 859, `ride.rs` 511, `varder.rs` 138, `daytime.rs` 134, `dev.rs` 83, `act.rs` 79) |
| core+map src/town | 21,493 | 23,393 | +9% (`places/pier.rs` +533, `places/spire.rs` 361) |
| core+map src/story | 10,691 | 12,508 | +17% (`director/jump.rs` 565, `bed.rs` 485, `act.rs` 403) |
| core+map src/sim | 10,557 | 11,624 | +10% (`sim/moto.rs` 371, `moto/mount.rs` 433) |
| core+map src/roads | 8,007 | 8,521 | +6% (`ground.rs` +494) |
| executor-wasm (JS) | 1,538 | 3,260 | **+112%** |
| harness/tasks | 4,099 | 5,939 | +45% |
| webgpu/src | 5,933 | 6,400 | +8% |
| **core+map `.rs` total** | **93,566** | **104,797** | **+12%** |

`complexity.py`: 3,038 → 3,377 functions; median 9 and p90 47 lines, unchanged; p99 128 → 131;
max 279 → 289. Files over 1,000 code lines 11 → 12 (`roads/ground.rs` joined at 1,400). The
biggest by code lines: `tex.rs` 1,998, `fight.rs` 1,901, `town.rs` 1,544, `render/people.rs`
1,472, `roads/ground.rs` 1,400, `town/farm.rs` 1,383.

Literal density (literals in function bodies per code line) is highest in the new geometry:
`town/places/pier.rs` 429 literals in 349 lines with 5 named consts; `gesture/varder.rs` 168 in
154; `render/motos.rs` 183 in 377. `spire.rs` (22 consts) and `blend.rs` (16 consts, 24 literals)
are the good examples. Overall 21:1 → 18:1 literals per named const.

## Dependencies (`modgraph.py`, `tools/metrics/layers.py`)

Cycles of top-level modules (M19 → now): `[gfx look meshgen models tex]` 5 → 5; **`[docks roads
town world]` new**; the large cycle 21 → 24 (+`dev`, `ride`, `scramblers`); `[beasts render]` 2 →
2. Upward edges against the layer plan: 16 → 19 (`world` → `town`, `dev` → `feature`, `scramblers`
→ `feature` new). `chore_map` → `chore_core`: 0 (the compiler holds that line). All the new
slippage is inside one crate.

What stayed out of the knot, and how:

- `daytime.rs`: the day's clock is an `App` field (`app.rs:411`), read by the sim.
- `act.rs`: data, read by the director.
- `varder.rs`: a place's geometry and a `Home` record.
- `render/blend.rs`: posing only, no `Sim` field.

What joined it:

- `scramblers`, `ride` and `dev`: a `Sim` field, `impl Sim` methods, and (for scramblers and
  dev) `impl Feature`.

So the knot's growth is a convention, not a necessity. The `Sim`'s outside writes by new files:
`scramblers.rs` 41, `ride.rs` 30, `story/director/act.rs` 15 (`cohesion.md`).

## Coupling and merge friction

**Real conflicts**, found by replaying every merge since M19 with `git merge-tree --write-tree`
(a scratch script, not committed): 14 of 46 merges conflicted.

| file | real conflicts | both sides changed (`merges.py`) | the conflicting lines |
|---|---|---|---|
| `core/src/app/golden/shell_town.told` | 5 | 4 | line 1 (the hash), `nodes` |
| `core/src/app/golden/page.told` | 3 | 3 | the hash, `lm`/`motos` |
| `executor-wasm/main.js` | 3 | 6 | the imports (appended), `snapshot()` (`:666`), the perf hooks |
| `harness/tasks/performance.md` | 2 | 4 | PF entries appended |
| `feature_carry.told`, `feature_strays.told` | 1 each | | the hash |
| `render.rs`, `places/kind.rs`, `story/director.rs`, `story/cast.txt`, `index.html`, `styles.css`, `browsers.mjs`, `tools/serve/serve.mjs` | 1 each | | appended `mod`s, table rows, imports |

**Hub files per feature merge** (scratch `hubs.py`; the 9 hubs `contracts.py` uses):

| merge | hubs (of 9) | told channels re-blessed |
|---|---|---|
| scramblers | 7 | 5 |
| dev menu | 6 | 1 |
| scene 02 actions | 5 | 1 |
| PF5 perf overlay | 5 | 0 |
| running clock | 4 | 3 |
| varder sleeping | 4 | 2 |
| ride-along | 4 | 1 |
| gamepad | 4 | 0 |
| PF11 quality | 4 | 0 |
| pier and spire | 2 | 1 |
| Duck Pond Meadow (map) | 0 | **6** |
| kerb corners (map) | 0 | 4 |

The mean over all 31 merges is 2.1. Gameplay features still touch 4-7 hubs: `sim.rs`, `app.rs`,
`lib.rs`, `director.rs`, `main.js`, the README. `contracts.py`'s 7.2 is computed over the 8 old
features only, so it no longer moves (see "The tools").

## The golden tests

| golden | commits touching it since M19 (of 44) | what it caught | notes |
|---|---|---|---|
| told, by channel (36 files, 184 KB) | 17 | no commit message names a catch | `shell_town` 13, `page` 5, `feature_scramblers` 5, `hud` 4, `feature_strays` 4, `feature_carry` 3, 9 others once |
| tile layers | 5 | | |
| textures | 1 | | the baked path (PF16) is pinned by the freshness test instead |

**Does the per-channel split still contain changes?** For features with their own channel, yes:
the blend facility re-blessed only `shell_blend`, the dev menu only `feature_dev`, and the varder
`feature_story` plus `shell_town`. Two leaks remain:

1. **Catch-all channels.** `shell_town` takes every shell field without a group
   (`told.rs:95`), so the day clock's 5 `clock_*` fields (with `lamps_on`, `day_hint`) and the ride's 7 landed there. It also holds `nodes`,
   `props`, `humans` and `cars` counts that any visual or map change moves.
2. **The hash line.** The dump below it already determines the hash. Keeping both means two
   branches that change different fields of one channel still conflict, on line 1.

Map changes ripple through 4-6 channels (strays, scramblers, carry, animals, audio, page), because
behaviour depends on where things stand. That is expected, and per-subsystem RNG (M7) cannot stop
it. Such re-blesses should name "map moved" in one line.

Re-bless frequency: 22 of 44 commit messages mention a re-bless (13 of 144 in the previous
window). The goldens have become a cost on every other commit, and no commit records them
catching anything.

## Tests and tooling

- **Unit tests.** `tests.py`: 432 → 497 `#[test]`; on the Studio, 476 pass (333 core + 143 map)
  and 21 are ignored. The share of code in untested modules is 18% → 18% (12,023 of 68,305
  lines). New modules with tests:
  - `render::blend` 9;
  - `sim::moto` 8;
  - `ride` 7 (all end-to-end);
  - `scramblers` 6;
  - `jump` 3;
  - `bed` 3;
  - `pier` 1;
  - `spire` 1;
  - `daytime` 2.

  New and untested: `story::director::act` (326 code lines), `gesture::varder` (154),
  `render::vardergfx` (152).
- **Harness.** 165 → 179 scenarios; 1,380 → 1,761 checks.
- **Client and tools.** `webgpu/` and `tools/maps` still have no tests (`tools/maps` grew a
  baker for the generated textures, `gen.rs` +124).
- **Global state.** 59 statics, `OnceLock`s or atomics. New: `webgpu/src/quality.rs:27` (`WANT`)
  and `world::pier_z`'s `OnceLock`.

**Times** (Mac Studio, slot `maint`, `CAG_SLOT=maint harness/remote.sh sh ...`). The load was
7.5-9 at the start and 12-15 at the end, with the playthrough's `--perf` batch running. M19's
numbers were taken at load 7-8.

| measure | M19 | now |
|---|---|---|
| clean test build (release) | 38 s | 45 s |
| `cargo test --workspace --release` (binaries one after the other) | 116 s | 144 s (core 106.7 s, map 35.0 s) |
| test build after a line in `sim.rs` | 13 s | 17 s |
| test build after a line in `town.rs` | 31 s | 41 s |
| client builds, wasm size | 170 s clean, 68 s after a `sim.rs` line, 31.5 MB | **not measured**: a clean client build would have overlapped the playthrough's `--perf` timings; re-run `studio_times.sh` when the Studio is idle (M31) |

## Duplication and dead code

- **The start bike** (`2487a09`, merged `e5d7b76`, reverted `df829a8`). The revert is exact: the
  same 25 files, +62/-149 against +149/-62, and nothing named for it remains (`grep` for
  start-bike words finds nothing). What it showed: 13 scenarios and `jobs.rs` assume the start
  car (`smoke`, `driving`, `enter-car`, `job-*`, `radio`, `t-junction` ...). A
  `spawn start-ride` step those scenarios share would make the next trial a one-line change.
- **Superseded paths.**
  - Two texture paths, baked and generated (risk 10).
  - The far map's old square is kept only until the new chunks are whole: deliberate and
    tested (`render/far.rs`).
  - No WebGL residue came back.
  - One `#[allow(dead_code)]` (`render.rs`), as before.
- **Copies.** Rust clones are at 2.0% exact and 3.6% renamed. Note `story/director/tests.rs`
  (17% renamed clones) and `world.rs` (37 lines, the pier's shape checks). The page's helpers are
  copied (risk 4). `jump.rs` duplicates the director's effect rules (risk 5).
- **`pub` named nowhere outside its file:** 122 → 137 (`pubcheck.py`). The new ones are
  `varder.rs`'s 11 geometry consts, `scramblers.rs` (6) and `world.rs`'s pier consts.
- **`HOOK` comments:** 167 → 179 (`docs.py`); by grep, `render/people.rs` 31, `sim/people.rs` 28,
  `sim.rs` 26.

## Data versus code

The new content follows the existing split. Scenes, actions (`story/scenes/*`, `act` lines) and
the gold (`story/cast.txt`) are data. Geometry is code: pier, spire, varder, bike. Placement
comes from `network.txt`: the pier is found by the kind `pier` (`world.rs:162`), and Duck Pond
Meadow's roads are `unadopted` lines.

Two places to move toward data:

1. The pier's dimensions live as `world.rs` consts that `pier.rs` must match by hand. They
   should be one record both read (M23).
2. The quality presets are described in prose twice (`quality.rs:1-18`, `quality.js:1-8`) and
   decided in Rust, apart from `plainWater`. A preset table that the client exports
   (`quality_levels()`) would leave the page nothing to repeat.

## Docs drift

- **CLAUDE.md**:
  - It names the page as `index.html`, `main.js`, `styles.css` (`CLAUDE.md:54`). There are now
    9 page files: `gamepad.js`, `beta.js`, `dev.js`, `quality.js`, `controls.js`, `config.js`,
    `beta.css`. `executor-wasm/README.md:3` says the same and mentions only `dev.js`.
  - "A new kind of place is a new file ... one line in `places::KINDS` and one in
    `roads::sites::SITES`" is no longer true for a place you stand on (pier, spire: `world.rs`).
  - Nothing says where a new feature's state should live (risk 1).
- **map/MAP.md** covers the pier, spire, `floor_y`, `level_under`, newbuild and unadopted roads.
  It does not mention `town::road_top` behind `surface_y`, or that `world` now reads `town`.
  CLAUDE.md's layering statement (the map "below the simulation ... the compiler holds the line")
  covers only the line between the crates, not the layers inside `chore_map`.
- **Harness docs:**
  - `harness/docs/{blend,dev,moto,pad}.md` exist and are indexed;
  - the README's command and field tables are current (`contracts.py`: 0 undocumented
    commands or fields).
- **docs/story/**: `actions.md` is new and linked from `STORY_PIPELINE.md`. Its one stale path,
  `story/director/bed.rs`, is the known relative-path style (it means `core/src/...`).

## The tools (what was changed and how it shifts the comparison)

Three checks had gone stale. Without fixing them, the run read 6.4.

1. **`score.py`, deterministic stepping.** It looked for `fixed_step: js::fixed_step()` in
   `app.rs` and for `call('after'` in `hw.mjs`. The first is now a local
   (`let fixed_step = js::fixed_step();`, `app.rs:410`) and the second moved to
   `harness/lib/snap.mjs` in M2. So the check had read "no" since M2, and **the 6.7 at M19 was
   itself low by about 0.08**. The fix looks for `js::fixed_step()` and reads both files. Fixed
   tools at M19: 6.73. (On 2026-11-26 the same fix would have given about 6.0 instead of 5.9.)
2. **`contracts.py`, the page's snapshot fields.** It read `state()` only from objects defined
   in `main.js`. It now follows `import { x } from './f.js'` and `import * as x` to the module's
   `state()`. Before the fix it reported 23 "asserted but never produced" fields (`dev_*`,
   `pad_*`, `quality`, `menu_open`, `more_open`) that the page does produce: worth -0.19 overall.
3. **`history.py`, the page area.** It counted only `main.js`, `index.html` and `styles.css` as
   page files. It now counts all of `executor-wasm/` (no change to today's 19%).
4. **`tools/metrics/layers.py`**: placed the 9 modules added since M19 (`look` in layer 1; `act`,
   `clocks`, `daytime`, `dev`, `ride`, `scramblers`, `signals`, `varder` in layer 3), which were
   silently skipped.

Not changed, but stale: `contracts.py`'s "hub files per feature" uses a fixed list of 8 features
from the epics (gang, prejudice, boxing, moves, fx, story, jobs, radio). It cannot see a new
feature's footprint. The table above (from `hubs.py`) is the replacement measure. M29 makes the
tools fail loudly instead of drifting.

## Prioritised tasks (M21 onwards)

Style as M1-M20. **QW** = quick win (S, low risk, no behaviour change). **∥** = can run in
parallel with the other ∥ tasks of its batch (separate files).

- [x] **M21 Golden files that merge.** *QW* ∥ Done 2026-11-28. Before → after:
  - a told file is its dump and nothing else: no hash line. The dump was not the whole of
    what the hash pinned (it did not say which frames a field is told in, so a toast shown
    twice read as once), so a field that is not told every frame now begins with the frames it
    is told in (`@0-639/3`, `@0,40,200`); every frame's fields and values read back from the
    file (`told::parse`; a long value still as 32 bits of its hash), and the test compares that;
  - catch-alls 2 → 0: a shell snapshot field in no group, or a page call with no channel, fails
    the test, which names it (`told::SHELL`, `told::call_channel`);
  - channels 38 → 43: `shell_counts` (`nodes`, `cells`, `props`, `humans`, `cars`),
    `shell_clock`, `shell_ride`, `shell_animq` (`aq`, where the animation work will add) out
    of `shell_town` (30 fields → 8); `page_map` (the nine fields of `places`) out of `page`;
    the bikes' engine call (`motos`) to `feature_scramblers` as `motos_engine`;
  - the pinned content is the same: all 500 field lines of the old files are in the new ones
    to the byte (135 with the `@frames` entry before them, 31 in another file), and nothing
    else is (a script over both sets; the old files held their hashes on the same run);
  - two of the conflicting merges replayed, their three commits each re-blessed in the new
    format (old format → new): `996929c` (main into the running clock) `page` and `shell_town`
    in conflict → none; `5fb5977` (bike mounts) `shell_town` in conflict on the hash and
    `nodes` → `shell_counts` in conflict on `nodes` alone. Both branches of `5fb5977` moved the
    count of scene nodes, which no format can merge: it is now by itself, in a file to take
    either side of and re-bless (question 2 below, whether to pin the counts at all, is what
    would end it).
  The entry as it was written:
  - Problem: told files conflict on their hash line and in catch-all channels; `nodes` makes
    `shell_town` move with every visual change (risk 2).
  - Evidence: 8 of 14 real conflicts; 11 of 13 `shell_town` re-blesses moved `nodes`;
    `told.rs:11,95`.
  - Change:
    - Drop the hash line: the dump is the golden, compared field by field. Keep a hash only if
      the dump is truncated.
    - Make an unassigned shell field a test failure that names the field and asks for a group,
      instead of filing it under `shell_town`.
    - Add groups `shell_clock` (`clock_*`, `lamps_on`, `day_hint`, `hour`) and `shell_ride`
      (`ride_*`, `riding`, `rides`).
    - Move `nodes`, `cells`, `props`, `humans` and `cars` to `shell_counts`.
    - Split `page` into `page_map` (`lm`, `areas`, `names`, `net`, `districts`, `roads`, `rail`,
      `water`, `coast`) and `page`.
    - Move `motos` to `feature_scramblers`.
  - Files: `core/src/app/tests/told.rs`, `core/src/app/golden/*`.
  - Done when: the content of every field's history is unchanged at introduction (one
    format-only re-bless); replaying 2 of today's conflicting merges with the new format (e.g.
    `5fb5977`'s parents, re-blessed on each side) merges cleanly; the new test fails on a
    deliberately unassigned field.
  - Size S. Risk low.
- [ ] **M22 Page registries and a shared helper module.** *QW* ∥ (after the mobile agent lands)
  - Problem: `main.js:666` spreads every `state()` on one line; `main.js:695-704` sums the input
    sources by hand; helpers are copied 4 times; key handlers sit in 5 files (risk 4).
  - Change:
    - `const STATES = [radio, media, busker, garden, clocks, gp, quality, dev]`, one per line,
      and `snapshot()` folds them;
    - `const INPUTS = [input, auto, test, gp]` (touch joins as one line), each with
      `keys/pressed/mdx/mdy/wheel`;
    - `executor-wasm/util.js` (`$`, `esc`, `shown`);
    - imports sorted;
    - one comment in `main.js` listing the order of capture-phase key handlers.
    - Update CLAUDE.md:54 and the page README with the page's files.
  - Files: `executor-wasm/*.js`, CLAUDE.md, `executor-wasm/README.md`.
  - Done when: `contracts.py` shows the same page fields; `js::tests` bridge test passes;
    `smoke`, the pad scenarios and `beta` scenarios pass; a new state provider or input source
    is a one-line change.
  - Size S. Risk low.
- [x] **M23 One footing module for raised surfaces.** Done 2026-11-28, as a deep module over
  the builders rather than the records under them this entry proposed (the author's choice):
  `map/src/footing.rs`, one question `footing::at(x, z, who, hint)` answered from a list of
  surface providers (`map/MAP.md`, "What stands on it"). Before → after:
  - public height functions 21 → 4 (`world` 12, `town` 3, `roads::ground` 6 → `footing::at`,
    `footing::east_limit`, `world::ground_y` and `ground::land`, the bare land for builders and
    the rescue; 11 more are now `pub(crate)`, what the providers are made from);
  - cycles of modules 4 → 3: `docks/roads/town/world` is gone and no new one made
    (`modgraph.py`); mutual pairs 41 → 39 (`town`↔`world`, `roads`↔`world` gone); upward edges
    19 → 18 (`world` → `town` gone; `layers.py`, with `footing` its own layer over the builders).
    (Measured before main's eggs and farm vehicles were merged in: with them the large cycle is
    28, `render` and `beasts` drawn into it by `eggs` → `render`, the pairs 42, the upward edges
    19; none of that is the map's.)
  - `world` asks `town` nothing: the pier's numbers are `places/pier.rs`'s, the spire's keep is
    a `Keep` its tile holds (`Cell::keeps`), `PAVE_Y` is `roads`';
  - the core asks `footing::at` in 164 places (22 of them a vehicle's own, `Car::footing`);
    `ground_y` in the core 211 → 113 (tests, effects and comparisons against the bare land);
  - no golden moved; the answers are the old functions' to the bit at 33 million points
    (`footing::tests::every_asker_stands_where_the_surfaces_put_him_densely`, kept as the guard);
  - one bug fixed by it: on foot on a bridge the player stands on the deck.
  (`tools/maint/common.py` now counts `town::graph::wheels` and `invariants`, both
  `#[cfg(test)]`, as the test files they are.) The entry as it was written:
  - Problem: `world` → `town` is back, and there is a 4-cycle. There are seven height queries,
    and the pier's numbers live in `world.rs` (risk 3).
  - Change:
    - A `footing` module below `town` (in `roads` or beside `terrain`), holding the raised
      surfaces as data: decks (pier), stairs and levels (spire), site rises.
    - Each place kind's file registers its footing record (the `PlaceKind` table or
      `roads::sites::SITES` gets a `footing` entry); the builder and `world` read the same
      record.
    - `road_top`'s band heights handed to `World` the way the tile source is (`World::new`),
      not called up.
    - `world` keeps `ground_y` (terrain plus roads), `floor_y` and `surface_y` (feet). The
      others go or become private.
    - `PAVE_Y` moves below `roads`.
  - Files: `map/src/world.rs`, `map/src/roads/{ground,sites}.rs`, `map/src/town/places/{pier,spire}.rs`,
    `map/src/town.rs`, MAP.md.
  - Done when: `modgraph.py` shows no `docks/roads/town/world` cycle, and `layers.py` no
    `world` → `town`; tile, told and texture goldens are unchanged; `pier`, `spire`, `newbuild`
    and `districts` scenarios pass; CLAUDE.md's place rule is true again.
  - Size M. Risk medium (feet heights everywhere: the goldens are the check).
- [x] **M24 One story-state rule set; tests for the new untested story code.** *QW* ∥ Done
  2026-11-28.
  - `State::apply(&Effect, pages) -> bool` (`story/director.rs`) is the one set of rules on the
    story's state: every effect named, no `_` arm. `Director::apply` calls it and then does
    what is outside the state (`apply_outside`, also without a `_` arm); the dev jump's
    `effects` calls it and keeps only his money, his name and the scene's `goto` (27 lines →
    10; its copy of the flag, word, standing, item, unlock and Gazette rules is gone, with
    `jump::hear`).
  - A new `Effect` variant fails to compile in two places, not one: the state's rules and the
    director's world side (it has to be said in both what it does). The jump then follows the
    state's rules by itself.
  - Tests 0 → 11 in the three files that had none (`tests.py`: none of them listed as untested;
    code in modules without tests 12,146 → 11,512 lines, 17% → 16%): `act.rs` 4 (each action
    of a stage walked up to, done and ended; what each leaves and when; skipped the same; `bed`
    and `rise`), `gesture/varder.rs` 4 (the doors between shut and wide open without a jump; he
    is hidden once, and only when through the doorway; up and in, out and down, every moment
    a body that can be posed), `render/vardergfx.rs` 3 (the leaves within their hinges whatever
    is asked, mirrored; the lamp up and out; hidden, the marker, built and taken away), and one
    of the rules themselves in the director's tests.
  - No golden moved; the jump's tests pass.
  The entry as it was written:
  - Problem: `jump.rs:194-226` re-implements `Director::apply` for the story state, with
    wildcards (risk 5); `act.rs` (326 lines), `gesture/varder.rs` and `render/vardergfx.rs` have
    no tests.
  - Change:
    - `State::apply(&Effect) -> bool` (true if the effect also acts on the world), called by
      both. An exhaustive `match` with no `_` arm, so a new `Effect` fails to compile until both
      sides decide.
    - Tests: each `act` verb on a minimal stage; the varder's doors and lamp pose sane (finite,
      within hinge limits).
  - Files: `core/src/story/director{,/jump,/act}.rs`, `core/src/story/data.rs`,
    `core/src/gesture/varder.rs`, `core/src/render/vardergfx.rs`.
  - Done when: the jump tests pass; adding a dummy `Effect` variant fails to compile in one
    place, not zero; `tests.py` lists none of the three as untested.
  - Size S. Risk low.
- [x] **M25 What he is on: one `Mount` for car, trap, ride-along and bike.** Done 2026-12-02,
  measured on `ffae0af0` (main had moved: the hooks were 41, not 34). Before → after:
  - `Sim::mount() -> Mount { Foot, Mounting(car), Driving(car), Astride(bike), Riding(trap),
    Driven(car), Aboard(car) }` (`sim/people.rs`), and three questions asked of it:
    `seated()` (the vehicle he is sat in or on, whoever drives), `drives()` (the one that counts
    as his: any but a stranger's trap he rides along on) and `steers()` (the one his keys work:
    not `Riding`, not `Driven`). It is the simulation's, not `Player`'s as this entry had it:
    the answer takes the vehicle's driver and kind, the ride (`ride.rs`) and the story's driver
    (`driven.rs`). Two states the entry did not name were already in the game and are variants:
    `Driven` (beside one of the story's people) and `Aboard` (sat in something not his by a
    scene's `board`: the bus). The tractor, the quad and the dumper are `Driving`: they differ
    by `CarKind`, not in what he is to them.
  - who asks it now: the prompt for F and the player's controls (`sim.rs`, `sim/people.rs`),
    the gang's boxing in (`gang.rs`), the jobs (`jobs/run.rs` four places, `jobs/labour.rs`),
    the Genie's rule (`eggs/genie.rs`: `steers()`), the eggs' "on foot" (`eggs.rs`), the
    renderer's seats (`render/cars.rs`, the trap's and the car's; `render/motos.rs`, astride)
    and the ride's own snapshot. `Sim::riding` and `Sim::driving_car` are deleted.
  - getting on and off is one `How { Door, Step, Beside, Bike(way) }` on `Board`, for the three
    flags `trap`, `ride`, `moto` (two of them hooks); the bike's own `moto::Mount` is now
    `moto::Way`, so that `Mount` means one thing. What differs by the kind of vehicle is the
    kind's: `CarKind::steer_rate`, `CarKind::blast` (a `match` in `update_player`, an `if` in
    `explode_car`).
  - `RIDE HOOK` / `MOTO HOOK` / `SCRAMBLERS HOOK` comments 41 (26 / 10 / 5) → 10 (5 / 2 / 3).
    Of the 31 gone: 15 were special cases now asked of `Mount`, `How` or `CarKind`; 13 were
    labels on `ride.rs`'s own functions (6) and on the renderer's seat, leg and pose data (7),
    which are not special cases in shared code (the words stay, the tag goes); 3 were second
    and third labels on one special case (the trap's driver making room). The 10 left are
    where shared code still decides for itself that one feature applies: `Sim::ride` and
    `Sim::scram` (state in `Sim`: M26), the prompt and `try_enter` at a trap with its driver
    on it, `try_enter` and `exit_car` at a bike, the traffic's driver pulling up for him, the
    trap's driver making room (render), and the lads on bikes in `hurt_car` and `bail_out`.
  - `Sim` methods 371 → 370 (`riding`, `driving_car` out, `mount` in); score 6.77 → 6.77.
  - behaviour unchanged, measured: the full tests (map 159, core 430 passed: 428 at the start,
    one added with `dev`, one here), with every told, tile and texture golden and the feel
    tests (`app/tests/feel.rs`) as they were (no golden file touched). 28 of 29 scenarios
    pass on the Studio: ride-along, moto-mount, moto-ride, scramblers, mount-trap, trap,
    traffic-traps, the fifteen job ones, days-job-night, eggs, farm-vehicles, newbuild-dumper,
    smoke, devmenu. `gang` fails 2 of its 19 checks (`gang chase 2` brings no motors:
    `gang_cars >= 2`, then `in_car == false`) and fails the same two on `ffae0af0` built
    untouched: it was broken before this work and is not mended here.
    animq, `--batch vehicles,bike`, this build beside `ffae0af0` built on the same machine:
    car 85 / 85, trap 88 / 88, ride-along 91 / 91, bike-front 68 / 68, bike-left 72 / 72,
    bike-right 82 / 82, bike-ride 92 / 92; do no harm passes. (ride-along has two outcomes
    by where the traffic is: one batch run in two on this build read 80; run alone three
    times on each build it read 82 every time, the 709 numbers under it differing between
    the builds by no more than between two runs of one.)
  - one thing is not as it was, on purpose, in a state play does not reach: with the story's
    driver set (`Sim::driven`) while he sits in a different vehicle from hers, the old prompt
    (`driven.is_some() && car.is_some()`) showed nothing and the Genie's rule did not count
    him as at the wheel, though the controls (`driven.car == car`) were already his; all three
    now go by the one answer (`Driving`).
  - not done: the 74 `player_car()` and 170 `player.car` uses that ask only which vehicle, not
    how he is on it, are as they were (they are `seated()` by another name; the next vehicle
    feature should ask `mount()`); `scramblers.rs`'s own five "is it a bike he is on" tests
    read the vehicle's kind, as before.
  The entry as it was written:
  - Problem: "is he driving / is he on something / can he be boxed in" is answered by hook
    sites: 20 `RIDE HOOK`s in 8 files outside `ride.rs`, 14 `MOTO`/`SCRAMBLERS HOOK`s in 4 (risk 1).
  - Change: `Player::mount() -> Mount { Foot, Driving(car), Riding(trap, driver), Astride(bike),
    Mounting(..) }` in `sim/people.rs`, with predicates (`drives()`, `steers()`, `seated()`) that
    gang, jobs, police, render and the story ask. The `RIDE`/`MOTO HOOK` special cases fold into
    the predicates.
  - Files: `core/src/sim/people.rs`, `ride.rs`, `sim/moto{,/mount}.rs`, `gang.rs`, `jobs/run.rs`,
    `render/{cars,people,traps}.rs`, `sim.rs`.
  - Done when: those 34 hook comments fall to 10 or fewer; told goldens are unchanged; `ride`, `moto`, `mount`, `job-*` and `gang` scenarios pass.
  - Size M. Risk medium. Do before the next vehicle-like feature.
- [x] **M26 Feature state outside `Sim`, then the knot (author's decision).** **(a) done
  2026-12-02; (b) done 2026-12-02 (below (a)).** (a), measured on `ffae0af0` before → after
  (`run_all.sh`; main had moved since this review, so 30 was the start, not 24):
  - the check: `tools/maint/knot.py`, run by `run_all.sh` after `modgraph.py`. The modules of
    the large cycle are named in `tools/maint/knot.txt`; a module not on the list in the cycle
    stops the run, naming it and what ties it in; so does anything it reads having moved (no
    graph, no cycle round `sim`, a listed name that is no module, one that has left: its line
    is then taken out, so the list only shrinks). Each was tried against a broken input (7
    cases). `layers.py` had been stopping the run on three unplaced modules (`compare`,
    `plant`, `site`): placed; the upward edges read 25, not 22.
  - `dev` out of `Sim`: `Dev` (`dev.rs`) keeps its three switches; `Sim` has no `dev` field,
    no `DevHold`, no method for it. The simulation has to know three things wherever it is
    (`hurt_player`, `end_run` and `crime` are called from 65 places, some outside the step, so
    a parameter of the step cannot carry them): they are three plain asks (`unhurt`,
    `no_police`, `cops_fly_grass`) beside the story's in the record it already keeps of what is
    asked of it from outside (`sim::StoryHold`), which `Dev` hands in when a switch is thrown
    and before every step (`Feature::input`), as the day's clock hands in `Sim::hour`. So the
    state is `Dev`'s and the simulation's copy is three booleans it does not know the source
    of: narrower than the field, but not nothing (the record's name, `StoryHold`, is now too
    narrow for it; renaming it touches 72 places).
  - **a finding: the rule alone does not keep a feature out of the cycle.** `feature.rs` holds
    both the list of every feature (`feature::all`) and the step's lists that `Sim::step` reads
    (`STEPS`, `PROMPTS`), so `sim` → `feature` → every feature → `sim`: `eggs`, `farmyard`,
    `plant` and `site` keep their own state and are in the cycle all the same. `dev` left it
    only because the shell now adds it (`App::new`, still last) rather than `feature::all`
    naming it. Asked of `modgraph.json`: with `feature::all` in a module the simulation does
    not read, the cycle is 27, not 29 (`farmyard` and `radio` leave; the rest are held by
    other edges: the renderer naming them, `jobs` using `plant`). That move is small, but
    CLAUDE.md names `feature::all` twice: the author's to make.
  - the large cycle 30 → 29 of 59 (`dev` out); mutual pairs 45 → 43; `Sim` fields 62 → 61;
    `Sim` methods 373 in 31 files → 371 in 30; outside writes 936 → 935; score 6.76 → 6.77.
    No golden moved.
  - what main added to `Sim` since this review, against the rule: **no field** (62 then, 62
    before this work). The building site (`site.rs`), the farm's vehicles (`farmyard.rs`,
    `sim/tractor.rs`, `quad.rs`, `trailer.rs`, `dumper.rs`, `pickup.rs`) and the eggs keep
    their own state and add no `impl Sim` method. Two did: `plant.rs` (`park_dumper`,
    `tip_lever`: moved now, plain functions of `plant.rs`) and `jobs/labour.rs` (below).
  - what could move next, largest last (lines of the file; `impl Sim` methods; writes into
    `Sim` from the file, `cohesion.py`). **All six moved 2026-12-02: M33, which has the next
    table.**

    | what | in `Sim` | size | how hard |
    |---|---|---|---|
    | `bark_ask` | 1 field | written in 4 files (`ride`, `scramblers`, `eggs/yardman`, `days`), taken by the director | a line asked for in passing: a cue in all but name, so it goes with (b) |
    | `garden` | field `garden: garden::State`, 1 method | 413 lines, 1 write | small; the feature (`Garden`) could hold it |
    | `jobs/labour.rs` | 2 methods (`labour_begin`, `labour_tick`) | 235 lines, 0 writes | the site's job, written as `jobs/run.rs` is (jobs are `Sim` state: 23 + 19 methods); moves with the jobs or not at all |
    | `driven` | field `driven`, 7 methods | 302 lines, 12 writes | medium: `Sim::mount` and the traffic's driver read it |
    | `ride` | field `ride: Rides`, 11 methods | 510 lines, 30 writes | medium: after M25 the rest reaches it at three calls (`ride_ask`, `ride_on`, `ride_halt`) and `Sim::mount` |
    | `scramblers` | field `scram`, 14 methods, and 3 in `sim/moto/mount.rs` | 874 + 433 lines, 41 + 8 writes | large: the lads are `humans` and `cars` of the simulation, and getting on a bike writes `scram.mount` |

    (`tiles_each_step` and `dispatch_t`, named in risk 1, are the simulation's own: tile
    streaming and the police's timer.) `ride`, `driven` and `scramblers` stay in the cycle
    whatever they keep while they are in `STEPS`, read by `sim` through `feature.rs`: the
    same cut as the finding above.
  **(b) done 2026-12-02**, measured on `296af02d` before → after (`run_all.sh`; a scratch
  count of calls beside it). The story no longer writes the simulation: it asks, by a cue.
  - measured first, and every write classed before any code:

    | what the story did to `Sim` | field writes and `&mut` calls | the cue it is now |
    |---|---|---|
    | told him something: a toast, a sound, flames and smoke, the use key's line, "my state moved" (`jobs.dirty`) | 36 | `Cue::Show(Fx)`, `Prompt`, `StoryMoved`; a dev jump's `Hush` |
    | his purse and his work: cash, reputation, a job begun, called, dropped, forgotten, its marker moved | 26 | `Pay`, `Rep`, `Purse`, `Cue::Job(JobCue)` (7) |
    | the town round a scene: the hold on the police and the shield, where the horses keep out, roads shut and a cut's set, kerbs kept free, the town's cars, people and strays cleared | 30 | `Cue::Town(TownCue)` (11) |
    | the horses: cob and mare away, settled, led, fed | 8 | `Cue::Horse(HorseCue)` (4) |
    | fights and Mallone's lot: a bout, a street fight, its men, the chase and its motors | 27 | `Cue::Fight(FightCue)` (10) |
    | a driver beside him: started, ended, her face | 3 | `Cue::Driver(DriverCue)` (3) |
    | props put down and taken up; the ground made before something is put on it; a line in passing asked for and taken (`bark_ask`) | 21 | `Cue::Prop(PropCue)` (2), `Ground`, `Bark`, `Barks` |
    | the scene's vehicles: brought out, adopted, released, parked, driven by a timeline, doors, burnt | 32 | `NewCar` (with `CarRole`), `Cue::Car(id, CarCue)` (9) |
    | the scene's people: brought out, put on a point, walked, posed, a face, taken back from a fight | 33 | `NewCast`, `Cue::Cast(id, CastCue)` (7) |
    | the player staged: teleported, sat in a vehicle or beside a driver, walked by a scene or an action, turned, his face and gesture, played as one of the cast | 95 (lines: the blocks wrote him a field a line) | `Cue::Him(HimCue)` (16) |
    | play's camera: swung round him, handed back | 4 | `CameraYaw`, `CameraBack` |

    One commit a group, in that order (the camera last, after the staging), then the
    compiler's hold (below), the rename, the `feature.rs` split, a tidy and this entry.
  - **the cue** (`core/src/sim/cue.rs`, the simulation's own, so that it does not depend on
    the story): `enum Cue`, 83 things that can be asked in 10 groups (14 plain and nine
    sub-enums, `HimCue`, `CastCue`, `CarCue`, `PropCue`, `FightCue`, `DriverCue`, `TownCue`,
    `HorseCue`, `JobCue`), in the scene's terms, not the records': "put her on this point, up
    off the floor" (`CastCue::Put { on: Put::Up }`), not `rag`, `y`, `vy`, `kx`, `kz`. One
    entry point, `Cued::cue(Cue) -> Reply`; a reply is the id of whom or what was brought out
    (`Reply::Id`), whether it could be done (`Yes`: a horse to lead, a way by road for the
    driver), or the line in passing taken (`Bark`). The story's 156 field writes (`cohesion.py`)
    and 70 calls of 31 `&mut self` methods of `Sim` became 184 cues: things it had
    written out more than once are asked in one place (the teleport; a prop given its id and
    height; the kerb cleared for a vehicle; "the ground there is made", five times; Mallone's
    motors and lads gone, twice; he goes with the vehicle he is in, four times). The story no
    longer asks the ground for a height to stand anybody at: `footing` is used in
    `story/director` only by its camera.
  - **the read view, and who owns it**: `sim::Cued<'a>`, which the simulation exposes. It is
    a `&Sim` to read (`Deref`, no `DerefMut`) and `cue` to change, so a write to a field of
    `Sim` from `story/`, or a call of a method of it that takes `&mut self`, does not compile
    (the tenth commit changed the type the director's 96 functions take and nothing else:
    the nine before it had left no write). The simulation's, not the story's: a view the
    story owned would be a trait the simulation implements, and the simulation would depend
    on the story again; and the dev menu, the eggs or a second director can be given the same
    thing. **It is read-only, not yet small**: the story reads 13 of `Sim`'s 61 fields at 251
    places (`player` 122, `cam` 28, `cars` 25, `humans` 23, `jobs` 22, `world`, `boxing`,
    `props`, `record`, `horses`, `driven`, `heat`, `closed`) and asks it 11 questions at 37
    (`in_sight` 17, `player_car` 7, `down_fade`, `driven_car`, `closed_between_to`, ...).
    Narrowing that to "where he is, who is where, what he is on (`Sim::mount`), what the
    camera sees" is the next step, and the one a crate split waits on (below).
  - **when a cue is applied, which is not what this entry's brief said**: at once, as it is
    given, in the order given, at the director's turn in the frame (`App::frame`:
    `Sim::step`, then `Director::update`), not queued for one point of the next step. The
    director reads back what it has staged in the same turn (the id of whom it put out, where
    he stands after a teleport, whether the camera can see a mark it has just cleared), and
    the scene is posed and the snapshot written before the next step: a queue would move
    every staging by a frame, and the goldens with it. The order is therefore exactly the old
    order of writes, which is why nothing moved.
  - `StoryHold` is `sim::Asked` and `Sim`'s field of it `asked` (its own commit: the type in
    13 places, the field in 59, four task notes): what is asked of the town's answer to him
    and stays asked (the story's three by `TownCue::Hold`, the dev menu's three), where a cue
    is asked once.
  - **the knot**: `feature.rs` held what every feature uses and the step lists the
    simulation reads, and also the list of every feature and the director's type (in `Cx`).
    The list is now the shell's (`app::features::all`, `core/src/app/features.rs`: the same
    list and order; CLAUDE.md names it), `Cx` holds the story as the `StoryView` it already
    offered (the story's own feature has its director back through `StoryView::any`), and
    `prejudice.rs` finds places by `roads::named`. **The large cycle 29 → 26 of 60: `story`,
    `radio` and `farmyard` left** (`knot.txt`, three lines out); mutual pairs 43 → 31.
    `story` is now used by `app` and `radio` only, and uses the simulation one way.
  - numbers (`run_all.sh`): the story's field writes into `Sim` 156 → 0 (`cohesion.py` still
    shows 2 for `story/data.rs`: a `Scene` it calls `s`, as before) and its `&mut` calls
    70 → 0; outside writes to `Sim` 935 → 781 with `sim/cue.rs` counted as the simulation's
    own (it is the simulation doing what it was asked; `cohesion.py` `SIM_OWN`), 843 with
    it counted outside; `Sim` fields 61 → 61; `Sim` methods 377 in 30 files → 378 in 31
    (`cued`); the cycle and pairs as above; score 6.81 → 6.82 (dependencies 4.9 → 5.1; the
    two sub-scores this moved most, mutual pairs and outside writes, are at zero already).
  - **behaviour unchanged**: the full tests after commits 1, 4, 6, 8, 10, 12 and the last (map
    159, core 430 passed each time, as at the start; 2, 3, 5, 7, 9 and 11 were type-checked
    with the tests and are covered by the next run, not run one by one), with every told, tile and texture
    golden, the director's tests, M24's rule tests and the feel tests as they were: no golden
    file is in the diff.
    The client built from the last commit; every `story-*` scenario (21, `story-actions`
    among them), `days`, `days-clock`, `days-job-night`, `sleep`, `clock`, `transitions`,
    `eggs`, `ride-along` and `smoke` pass every check (30 scenarios, 683 checks, no page
    error, `story_errors` 0 wherever it is reported). `gang` was not run (2 of 19 fail on
    main already).
  - nothing is deliberately different in play. In code: a cue to somebody or something that
    has gone is a no-op where the story's `if let Some(h) = ...find(...)` was; and a step
    the scene gives him at no pace adds nothing to his stride where three of the old blocks
    did not touch it.
  - writes that are not cues, and why: the story's tests (`director/tests.rs` and the
    `#[cfg(test)]` modules of `act.rs`, `bed.rs`, `days.rs`, `jump.rs`, `story.rs`) make the
    `Sim` they test against, step it and set it up by hand (about 190 writes, 210 places
    that hand it to the director with `sim.cued()`): test set-up, behind `#[cfg(test)]`. The
    dev jump (`story jump`, `jump.rs`) needed four cues of its own that play does not use
    (`Purse`, `Hush`, `HimCue::Mend`, `CarRole::Plain`): kept as cues, named for what they
    are, rather than a second way in.
  - not done: the read view narrowed (above); `bark_ask` is still a field the features set
    directly (`ride.rs`, `scramblers.rs`, `eggs/yardman.rs`: they are `impl Sim` or hold
    `&mut Sim`), the story's side of it is the two cues; a CLAUDE.md line for agents ("a
    scene needs something new of the town: a new `Cue` in `sim/cue.rs`") is the author's to
    add.
  - **before `story` and `sim` could be two crates**: (1) the read view: `Cued` derefs to
    `Sim`, whose fields are `pub(crate)`; across a crate line the story needs the 13 fields
    and 11 questions above as a real interface (the records it reads, `Player`, `Car`,
    `Human`, have `pub(crate)` fields too). (2) the cue types are `pub(crate)` and name
    `boxing::Style`, `jobs::{JobKind, Mode}`, `gesture::Perform`, `Fx`, `Look`: public types
    of a `chore_sim`. (3) `story` also uses `jobs`, `bus`, `gesture`, `record`, `boxing`,
    `act`, `varder`, `face`, `look` directly (one way; they would be in `chore_sim` or
    below it) and `feature`, `js`, `json` (the shell's side: `story::Scenes` and its
    snapshot would stay with the shell or go behind `Feature`). (4) `radio` reads
    `story::data` (the music list). (5) the story's tests step a real `Sim`: they go with
    whichever crate can see both.
  The entry as it was written:
  - Problem: the cycle grows by one module per feature (risk 1).
  - Change:
    - (a) Now: a CLAUDE.md rule plus a `modgraph` check that fails when the largest cycle
      grows. New feature state lives in its own struct held by the feature (`Box<dyn Feature>`
      or an `App`/`Features` field, as `daytime` does), reading `Sim` through `Cx`. Move `dev`
      (`DevHold`) out first as the pilot, since it is small.
    - (b) Then option A ("cues from the director"): the director emits cues that features and
      the sim consume, instead of writing `Sim` (165 writes from `story/`). This lets
      `chore_story` and `chore_sim` split (M19's remainder).
  - Size (a) S, (b) L. Risk (a) low, (b) medium-high. **(b) needs the author's decision.**
  - Done when: (a) the cycle is no larger than 23 with `dev` out, and the check is in
    `run_all.sh`; (b) `story` is out of the large cycle.
- [x] **M27 Plan files out of the merge path.** *QW* ∥ Done 2026-11-28 (last of the batch,
  being a move). `harness/tasks/performance.md` (885 lines) → `performance/`: a README (the
  decisions, the index, the lanes, the first batch, the questions), `report.md` and five files
  of tasks, the largest 233 lines; `building-site.md` (539) → `building-site/`: a README,
  `research.md` and a file per lane, the largest 81 lines of tasks. Every line went to one
  file unchanged and the ids are the same (PF1–PF19, NB1–NB13: the splitting script checks
  both); four pointers that said "above" or "below" across a split now name the file. The rule
  "append a new task as a new file" is in `harness/tasks/README.md`. References to the two
  files point at the folders (`docs.py`: 97.4% → 97.5% resolving, none of them to a task
  file), except in three files other agents were in that day, left alone: `webgpu/src/sky.rs`,
  `map/src/town/places/newbuild.rs`, `map/data/network.txt` (a comment each).
  The entry as it was written:
  - Problem: `harness/tasks/performance.md` (885 lines, 18 branches, 2 conflicts) and
    `building-site.md` (539).
  - Change: folders `harness/tasks/performance/` and `harness/tasks/building-site/`, one file per
    PF / NB group, each with a README index (as M18 did for `visual/`). Add the rule "append a new
    task as a new file" to `harness/tasks/README.md`.
  - Done when: `docs.py` resolves every reference; ids unchanged.
  - Size S. Risk none.
- [x] **M28 Break the near-limit functions.** ∥ (by file) Done 2026-12-02, in two goes: first
  everything but the five functions in files M25 and M26(a) were changing that day, then those
  five and the last long lines once both had landed (on `296af02d`). Moves only: no told, tile
  or texture golden moved, and the tests pass as before (430 core, 159 map, run after each
  commit).
  Measured on `ffae0af`, after the first go, and at the end (`complexity.py`, every crate's
  non-test functions; the long lines by a scratch count over the `.rs` of core, map, webgpu and
  `tools/maps` and the page's `.js`, since `complexity.py` counts only those over 160):

  | | before | after the first go | at the end |
  |---|---|---|---|
  | functions over 150 lines | 24 | 10 | 5 |
  | of them outside `tex` painters and building geometry | 19 | 5 | 0 |
  | functions over 100 lines | 77 | 66 | 62 |
  | the longest | 299 (`node_surface`) | 280 (`spire`); outside the exempt, 179 (`sync_cars`) | 280 (`spire`, building geometry); outside the exempt, 149 (`crowd::stay_update`) |
  | lines over 300 characters | 76 | 17 | 9 (a story test's text and 8 of the page's: below) |

  - Split, each along the seam named (main had moved since the review, so the list is the one
    measured, not only the review's names):
    - `node_surface` 299, by junction kind: `roundabout`, and `crossing` (plain, mini, signals)
      with `corners` (the outline and each corner, no drawing), `corner_paving` and
      `reservation_through`; a small `Junction` holds what they share.
    - `edge_surface` 251, by part: `kerbed_stretch` (an ordinary road's bands and lines),
      `give_way_lines`, `bus_stops`, `lights`, `bins`; a small `RoadEdge` with `sec_at`.
    - `station` 233, by part: `line`, `building`, `canopy`, `foot_crossing`,
      `boards_and_lamps`; the shared closures and numbers became methods of its `Plan`.
    - `update_animals` 200, by animal: `update_horses`, with `second_cob`, `horse_roam` (a free
      function) and `horses_keep_clear`.
    - `fighter_update` 185, by phase: `fighter_stood_down`, `fighter_turn`, `fighter_decide` (a
      free function of the fighter, the player's state and the dice); `box_command` 156, by
      subcommand: `box_venue`, `box_foe`.
    - `webgpu::load_step` 167, by stage: `begin`, `receive`, and the frame's heavy work.
    - Found by the measurement: `picture::render` 183 (`land_colour`, `draw_roads`,
      `draw_labels`), `Render::new` 180 (`sea_node`, `heli_nodes`), `Director::enter` 175
      (`enter_cut`, `enter_fight`, `enter_passenger`), `crowd::place_spots` 163 (`market_spots`,
      `pub_spots`, `fair_spots`, `pier_spots`), `Director::cut_advance` 162 (`cast_event`),
      `App::frame` 155 (`read_input`, `step_world`, `tell_page`), `Ground::new` 155
      (`long_profiles`, `lift_over_decks`, `pitch_levels`); and `layout::build` 128, which
      wrapping its six long lines would have taken past 150 (`district_streets`).
    - The long lines: 59 wrapped, 51 of Rust by a script that changes no token (it compares the
      tokens before and after; a long string is broken with a `\` continuation after a comma)
      and 4 of `main.js`, 2 of `beta.js` and 2 of `dev.js` broken by hand at spaces of code.
  - The second go (after M25 and M26(a)), a commit a function, each split where the code
    already changed subject; the new functions are free ones that take what they need, or
    methods of `Render`, none of `Sim` (377 methods before and after; the knot check passes):
    - `render/cars.rs::sync_cars` 179 → 71, by phase: `doors_in_use` (whose doors are open,
      of the sim, the boarding and the passenger), `rebuild_car`, `traffic_driver`,
      `roll_wheels`, `swing_doors`, `Lights::pose` (the flash and the lamps are the frame's,
      held once) and `drop_gone`.
    - `jobs/run.rs::job_tick` 165 → 80, by phase: `cargo_wear` (of the job alone: says why it
      is lost), `shed_scrap`, `stage_reached` (reads the sim: which target he is at, whether
      it waits for the police to lose him, whether he has pulled up) and `leave_stage`.
    - `scramblers.rs::ride_tick` 159 → 98, by phase: `next_mode` and `make_for` (of the lad
      and plain numbers) and `keep_clear` (reads the sim: other bikes, what stands on the
      rec, people).
    - `render/people.rs::sync_player` 152 → 95: it chooses by where he is, and the on-foot
      pose, half of it, is `player_on_foot`, which says where his hands are.
    - `sim/cars.rs::car_physics` 164 → 104, by kind of vehicle and phase: `trap_paces`
      (called as `moto::ride`, `tractor::drive`, `quad::ride` and `dumper::drive` already
      were) and `hit_world` (the walls, a bridge's parapets and the east limit; says the
      hardest blow).
    - The eight long lines (`gang.rs`, `jobs/run.rs`, `render/people.rs` two,
      `scramblers.rs` two, `sim.rs`, the `App` literal in `app.rs`) wrapped by the same
      script, the tokens of each file compared before and after.
    - Checked in play on the Studio (`806d23e6`): scenarios smoke, trap, mount-trap,
      ride-along, scramblers, moto-mount, moto-ride, farm-vehicles, newbuild-dumper,
      job-scrap, job-labour, job-lift, job-fair, job-hay and job-tarmac pass (292 checks of
      292); `animq --batch vehicles,bike` scores as M25 recorded (car 85, trap 88,
      ride-along 91, bike-front 68, bike-left 72, bike-right 82, bike-ride 92), do-no-harm
      all pass.
    - Seen and left (not a move): `sync_cars` looked for the cars that are gone twice, the
      second time finding none; `drop_gone` has both loops as they were.
  - Left as they are: `spire` 280, `scrapyard` 205, `fair` 158 (building geometry),
    `paint_door` 176, `hoarding_atlas` 155 (`tex` painters); a story test's text
    (`story/data.rs:1467`); and 8 lines of the page that are text, not code (the debug-info
    templates of `beta.js`, `dev.js` and `mobile.js`, two lines of HTML and one of CSS), where
    a wrap changes the string or reads worse than the line.

  The entry as it was written:
  - Problem: risk 6.
  - Change: `node_surface` and `edge_surface` (left over from M16) by junction and edge kind;
    `station` by part; `update_animals` by animal; `fighter_update`, `scramblers::ride_tick` and
    `sync_player` by phase; `webgpu::load_step` by stage. Wrap the 300+ character lines.
  - Done when: `complexity.py` shows no function over 150 lines outside `tex` painters and
    building geometry; told, tile and texture goldens unchanged (moves only).
  - Size M. Risk low.
- [x] **M29 Tools that fail when they go stale.** *QW* ∥ Done 2026-11-28. Each check below
  was run against a deliberately broken anchor (10 of them, by a script) and stopped, saying
  what moved and where to fix the check; unbroken, all run.
  - `score.py` stops if a line it looks for is gone (the two contract lists, the bridge test,
    `js::fixed_step()`, the harness's `call('after'`, the module `gfx`), instead of scoring "no".
  - `layers.py` exits non-zero on a module in no layer, and `run_all.sh` runs it. It found four
    at once that had been skipped without a word: `coats` and `signfont` (leaves), `eggs` and
    `farmyard` (features). Placed, **the upward edges read 22, not 19**: `eggs` → `feature`,
    `eggs` → `render` and `farmyard` → `feature` had not been counted.
  - `contracts.py` stops on a `snapshot()` or a `...x.state()` it cannot follow to its fields.
  - "Hub files per feature" (a fixed list of eight old features, stuck at 7.2) is deleted.
    The measure is now **hub files per merge** over the last 30 merges into main, from git:
    `tools/metrics/hubs.py` (which `contracts.py` calls; it stops if a hub file is gone). It
    reproduces this review's table: 2.1 over the 31 merges `f3c13cd..0cf9068`; 2.5 over the
    last 30 today. **This moves the score by a change of measure, not of code:** the
    sub-score goes 2.5 → 9.2, dimension 4 6.9 → 8.2, the overall 6.62 → 6.82 at the same
    commit. Compare scores across this line with that 0.2 in mind.
  - `tools/metrics/conflicts.py` is the merge replay (`git merge-tree`): it gives this review's
    14 of 46 and the same files.
  - `score.md` (so `run_all.sh` and `REPORT.md`) ends with a "Beyond the floor" line: each
    sub-score at 0 with its number and where its scale ends. Today: mutual pairs 42 (0 from
    25); `Sim` methods 365 (from 250); outside writes to `Sim` 905 (from 800); functions over
    100 lines 60 (from 60).
  The entry as it was written:
  - Problem: three checks drifted silently this time (see "The tools").
  - Change:
    - `score.py` raises if an anchor string it relies on is missing;
    - `layers.py` exits non-zero on an unplaced module;
    - `contracts.py` errors on a `...x.state()` it cannot resolve;
    - `contracts.py`'s "hub files per feature" measured per merge, as `hubs.py` does;
    - `hubs.py` and the `merge-tree` conflict replay committed to `tools/metrics/`;
    - `run_all.sh` prints the four saturated sub-scores' raw numbers in a "beyond the floor" line,
      so a worsening at 0 still shows.
  - Done when: each check fails on a deliberately broken anchor.
  - Size S. Risk none.
- [x] **M30 Sorted registries again.** *QW* ∥ Done 2026-11-28. `render::POSING` one line of 12
  lists → a line a list, each under its file's name with what it must come after beside it, and
  `render::tests::posing_runs_in_the_order_registered` pins the names in order;
  `feature::PROMPTS` one line → a line a list; the `mod` lines of `core/src/lib.rs` (21 out of
  place) and `render.rs` (all 20) in alphabetical order, each file saying so (a new one goes in
  its place, not at the end). Told, tile and texture goldens unchanged. Not touched: `STEPS` and
  `feature::all` (already a line an entry, with the rule), `places/kind.rs` and the director's
  and the sim's `mod` lists (other agents' files today; the same rule fits them).
  The entry as it was written:
  - Problem: `render::POSING` is one line (`render.rs:190`), `feature::PROMPTS` one line
    (`feature.rs:158`); `mod` lists are appended (risk 7).
  - Change: one entry per line. `mod` declarations sorted where order does not matter (it does
    not, for `mod`). `POSING`/`STEPS` keep their order but say why each new entry goes where it
    does.
  - Done when: told unchanged; a test asserts `POSING`'s order against a named list, as
    `feature::all`'s does.
  - Size S. Risk very low.
- [ ] **M31 Re-measure build times and wasm size on an idle Studio.** *QW*
  - `CAG_SLOT=maint harness/remote.sh sh 'bash tools/metrics/studio_times.sh'` when no batch runs.
  - Find the slowest core tests: run the test binary with `--test-threads 1 --list`, then time
    them singly, or use `-Z unstable-options --report-time` on nightly. Mark the minute-long
    end-to-end ones for `hw.mjs test`'s parallel run, or share a built world.
  - Done when: a table here and an AGILE.md row; core test run under 80 s again, or the reason
    written down.
  - Size S. Risk none.
- [ ] **M32 One texture path; one meaning of "clock".**
  - Problem: risk 10.
  - Change:
    - Either drop runtime generation in the client (baked only; `?tex=png` reads the PNGs `tools/maps`
      writes) or add a test that a baked texture decodes to the generated one within a tolerance.
    - Rename the harness's `clock` field to `game_t` (or document the three clocks in
      `harness/docs/game.md` if the rename is too wide: 1,761 checks, many `until clock`).
  - Size S-M. Risk low. **Whether to keep runtime generation is the author's call.**
- [x] **M33 Features out of `Sim`.** Done 2026-12-02: step 3 of the route away from the `Sim`
  god object (after M25, M26(a) and M26(b)): the state and methods of the smallest features
  moved out of `Sim`, one at a time, smallest first, a commit or two each; all six of M26's
  table, and the fight's shared blow (task F2 of `harness/tasks/fight.md`). Moves only.
  Measured on `7f3592d2` before → after each (`cohesion.py` and `modgraph.py` on each commit's
  tree; `run_all.sh` at the start and the end):

  | after | `Sim` fields | `Sim` methods (files with an `impl Sim`) | outside writes to `Sim` |
  |---|---|---|---|
  | the start (`7f3592d2`) | 61 | 378 (31) | 781 |
  | `garden` | 60 | 377 (30) | 781 |
  | `bark_ask` | 60 | 377 (30) | 777 |
  | the fight's blow (F2) | 60 | 374 (30) | 772 |
  | `driven` | 59 | 367 (29) | 770 |
  | `ride` | 59 | 356 (28) | 760 |
  | `jobs/labour.rs` | 59 | 354 (27) | 760 |
  | `scramblers` (and `sim/moto/mount.rs`) | 58 | 337 (25) | 730 |

  Fields 61 → 58 (four out: `garden`, `driven`, `ride`, `scram`; one in: `parts`), methods
  378 → 337, files that extend `Sim` 31 → 25, outside writes 781 → 730; mutual pairs 31 → 30;
  functions over 100 lines 59 → 59; score 6.86 → 6.89 (cohesion and encapsulation; the
  `Sim` methods sub-score is still at its floor, 337 from 250). **The large cycle is 26 of 59
  before and after, and no module left it**: `knot.txt` has the same 26 lines. `garden`,
  `driven`, `ride` and `scramblers` use the simulation and the simulation reaches each of
  them through `feature.rs` (`STEPS`) or calls it by name, exactly as M26(a) found: taking
  state out of `Sim` does not cut that.
  - **Tidy first**: the second "gone cars" loop of `render/cars.rs::drop_gone` (M28's note),
    which found none, is deleted.
  - **`garden`** (1 field, 1 method): the goal the harness asks for (`garden goal`) is the
    `Garden` feature's own field. The simulation needs it (its drinkers cheer: `crowd.rs`,
    inside the step), so it is handed in as `dev`'s switches are: one more entry in
    `sim::Asked` (`goal`), when it is asked and before every step (`Feature::input`). The
    crowd, the screens' posing and the feature read the match with `garden::showing(&Sim)`.
    Narrower than a field with a method, not nothing: the simulation's copy is one
    `Option<f32>` it does not know the source of.
  - **`bark_ask`** (1 field): `ride.rs`, `scramblers.rs` and `eggs/yardman.rs` ask for a
    line in passing as the story does, by `Cue::Bark`; the yard man takes his back with a new
    `Cue::BarkBack`. **The field stays**: the trap's driver and the lads ask from inside the
    step, where only the simulation can be reached, and the director takes it afterwards
    (`Cue::Barks`); it is the town's letter box, and nothing but `sim/cue.rs` writes it now
    (three tests read it).
  - **The fight's shared blow (F2)**: `Sim::player_punch_lands` and `npc_punch_lands`, two
    near-copies of about 100 lines, and `box_say` are gone. `boxing/contact.rs` has the
    rules (`resolve`, moved from `fight.rs`) and `land(att, vic, mv, edge, side) -> Landed`:
    what a blow does to the two fighters and what follows (the knock, the sounds, what the
    harness is told, whether it counts and shakes the camera), with no `Sim`.
    `fight::punch_lands(sim, Thrower, mv)`, a free function, finds who is in front and puts
    a `Landed` into the world for either side (`man_in_front`, `blow_shows`, `on_a_man`,
    `on_him`: the longest is 60 lines). `boxing/tune.rs` has the one table, `TUNE`: the
    numbers of `Move::spec` and `Style::spec`, of `resolve` (`Rules`: 23, the 1.45, 1.2, 0.7,
    1.4 and the 0.09, 0.14, 0.18 among them), of reach, knock, the hit pause and nudge, and
    of each side's sounds and shake (`Blow`: the two copies differed in seven numbers, which
    are now two rows). Values unchanged; the order of everything as it was. Two fight tests
    that called `player_punch_lands` call `punch_lands`; no other test touched.
  - **`driven`** (1 field, 7 methods, 12 writes): what a ride beside one of the story's
    people keeps is `driven::Driven`, held by the vehicle she drives (`Car::driven`: a flag
    on the entity, with its data). The traffic's driver asks its own car which turning is
    next and whether to pull up (`Driven::next`, `arrived`); `Sim::mount` asks the car he
    sits in; the renderer asks the car who is at the wheel. `sim/cars.rs` and
    `sim/people.rs` no longer call into `driven.rs`, which is free functions (`start`, `end`,
    `face`: the story's `DriverCue`; `car`, `done`; its step). `DRIVEN HOOK` comments
    10 → 8.
  - **`ride`** (1 field, 11 methods, 30 writes) and **`scramblers`** (1 field, 14 methods,
    41 writes) run inside the step and are called by it in the middle of itself (F at a
    trap, the end of climbing up, the traffic's driver; a lad's bike hit or taken), so their
    state cannot be held by the shell as the eggs' is. **`sim::Parts`** (`sim/parts.rs`,
    `Sim::parts`) keeps it for them: one value of each type, the feature's own private
    struct, made when first asked for; the simulation has no field or method named for the
    feature and cannot see into what it keeps. `ride.rs` is free functions over it
    (`offered`, `prompt`, `ask`, `up`, `use_key`, `halt`, `view`, `off`, `riding`,
    `snapshot`, `meet`); the simulation calls it by name at the same five places as before
    (`try_enter`, `update_board`, `update_player`, the traffic's driver, `Sim::mount`).
    `scramblers.rs` takes its state out for as long as its code runs (`Parts::lend` /
    `back`, `scramblers::with`): the fourteen are methods of `Scram` that are handed the
    simulation, and a part asked for while it is out stops with a message. The simulation
    calls in at one place, `scramblers::rider_off` (`hurt_car`, `bail_out`), as it did. The
    three methods of `sim/moto/mount.rs` (getting on and off a bike: the simulation's own)
    are free functions (`moto::board_on`, `board_off`, `board_step`), and the note of the
    last mount they wrote into `Sim::scram` for the harness is that file's own part.
  - **`jobs/labour.rs`** (2 methods): they took the job as a parameter and kept nothing in
    `Sim`, so they move without the rest of the jobs: `labour::begin(sim, job)`,
    `labour::tick(&Sim, job)`.
  - **How `sim/` now learns what it needs**, in one place: `garden`, an entry in `Asked`;
    `bark_ask`, a cue; `driven`, data on the `Car`; `ride` and `scramblers`, a call by name
    into the feature's file (five places and one), which reads its own part.
  - **What this did not do, said plainly.** (1) The knot is as it was (above). (2) `Parts` is
    a place to keep state, not an interface: `ride` and `scramblers` still read and write
    `player`, `cars`, `humans` directly (their writes into `Sim` fell only by their own
    field's), and the simulation still names them. It makes the *type* `Sim` smaller and the
    features' state private to their files; the dependency is the same. The cut that would
    change it is the step taking its systems from outside (`Sim::step` handed the features,
    not reading `feature::STEPS`), with what the step calls in the middle of itself turned
    into data the feature reads (as `Car::driven` is): then the state can be the shell's,
    and `Parts` can go. (3) `Asked` now carries a thing that is not about the police
    (`goal`); it is "what is asked of the town from outside", and should be split or
    renamed when a third such thing arrives.
  - **Behaviour unchanged**: the full tests after every commit, run on the Studio (map 159,
    core 431 passed each time until `Parts` added a test of itself: 432), with every told,
    tile and texture golden and the feel tests as they were: no golden file is in the diff
    (`ride` and `jobs/labour.rs` were run together, being disjoint files).
    In play, on the Studio's WebGPU build: after the first four moves the features' scenarios
    (16, 312 of 312 checks), and on the last commit those again with every `story-*`
    scenario: 34 scenarios, **640 of 640 checks**, no errors (`people-places` for the garden's
    screens, there being no garden scenario; `ride-along`, `story-06-market-day` (the
    passenger), `story-06-the-horse-fair`, `story-09-the-horsebox`, `fair-fight`, `boxing`,
    `viaduct-fight`, `fight-feel`, `job-labour`, `scramblers`, `moto-mount`, `moto-ride`,
    `eggs`, `gang`, `smoke`). Movement quality (`animq`, the whole suite on the last commit):
    do-no-harm all pass, and the vehicles are M25's numbers to the point: car 85, trap 88,
    ride-along 91, bike-front 68, bike-left 72, bike-right 82, bike-ride 92. The fight's
    movements against the start's own build (`--batch combat` on each): knockdown 92 → 92,
    guard-punch 87 → 87, npc-knockdown 89 → 89, be-hit 84 → 83.
  - **One thing found and not explained**: `be-hit`'s `hand_off_cm` has two values, 0.89 and
    3.47 (`hands_meant_pct` 99.5 and 100: a frame or two of a hand's goal), steady from run to
    run of one build (three runs of the start, two of the end) and different between builds
    with no pattern in the changes: the start 0.89, after `bark_ask` 3.47, after F2 0.89,
    after `driven` 0.89, the end 3.47. A two-line cue change moved it and the fight's move
    moved it back, so it is not a rule of the fight that changed; something in that movement
    depends on the build itself. Worth a look under the animation tasks before `be-hit`'s
    pose score is used to judge anything.
  - Two things are not as they were, in states play does not reach: with the story's
    driver's vehicle taken out of the world from under him he is `Mount::Aboard` at once
    (he was `Driven` until the feature's next step noticed, the same step); and a second
    `driven::start` clears any other vehicle's driver (there was only ever one).
  - **What could move next**, measured the same way (`cohesion.py`), smallest first:

    | what | in `Sim` | size | how |
    |---|---|---|---|
    | the traps' pop counter | 5 fields (`force_trap`, `trap_seen`, `trap_max`, `trap_cam`, `trap_pops`), `watch_traps` | 9 uses in `animals.rs`, 16 in `sim.rs` | a harness measure: beside `pops` in `sim/pops.rs`, or a part of its own |
    | `pops` | 1 field, 3 methods | `sim/pops.rs`, 29 uses | a harness measure the step ends with: a part |
    | `finds` | 1 field | written by `clocks.rs` and `eggs/mushroom.rs`, saved (`fd=`) | the secrets' own, once a feature can add to the save |
    | `acting` | 1 field | `gesture.rs`, 2 cues | the story's: data on the `Human` it has act, as `Car::driven` |
    | `closings` | 1 field | `signals.rs` 3, `sim/graph.rs` 1 | the traffic asks it (a level crossing shut): stays the simulation's, or `Asked` |
    | `bus.rs` | 3 methods, no field (the route is `Ai::bus`) | 7 functions | free functions of a car and its `Ai` |
    | `crowd` | 1 field, 5 methods | 48 uses in `crowd.rs` | medium: `site.rs` and `garden.rs` read who stays where |
    | `record` | 1 field | 7 files write what he did | medium: a cue or an event, read by the Gazette |
    | `prej`, `gang`, `stealth`, `strays`, `boxing`, `jobs` | 14, 20, 24, 40, 46, 42 methods | 152 to 456 uses each | large: each is a part with methods of its own type (as `Scram`) once the step can hand it the world |
- [x] **M34 `Sim` is handed its systems.** Begun 2026-12-02, done 2026-12-03: step 4 of the
  route away from the `Sim` god object, and the end of it. **The knot is gone (26 modules to
  none: the simulation is in no dependency cycle); the core's interface is built; the
  simulation's people, vehicles, player, map and camera are private to `sim/`, by the
  compiler** ("As built", "(c) as built", "(f) and (g) as built", "(h) as built", "(i) as
  built", "(j) ... the design", "(j) as built", "(j) the third part and (c5), as built",
  "What `Sim` is now", "What the route achieved" and "What a later person should do next",
  at the end).
  The design first, as measured on `f65fcc6d` before any code.
  - **What holds the knot, asked of the graph** (`modgraph.py`'s edges with the items that
    make them, and the cycle again with an edge taken out). 26 modules, 30 mutual pairs. Three
    kinds of edge hold it, and only the first two are about the step:
    1. *the step's lists*: `feature` → nine features (`STEPS`, `PROMPTS`), `sim` → `feature`
       (it reads them). Taking these alone leaves 26: every module that implements `Feature`
       still reaches the renderer through it (`Feature::pose(&mut Render)`), and the renderer
       reads everything.
    2. *calls by name in the middle of the step*: `sim` → `ride` (nine items at five places),
       `sim` → `scramblers` (`rider_off`), `sim` → `driven` (the type on `Car`, three cues).
       With 1, `feature` ↛ `render` and `sim` ↛ `ride`, `scramblers`: **18** (out: `beasts`,
       `busker`, `clocks`, `eggs`, `render`, `ride`, `scramblers`, `site`).
    3. *small things by name*: `sim` → `driven`, `fx` (three constants), `bus` (five functions
       of the traffic), `signals` (two tests, in a test file the tool reads as code), `jobs` →
       `plant` (one function). With these too: **14**.
    The 14 left are `sim`, `feature` and the twelve whose state is a typed field of `Sim` with
    `impl Sim` methods (`animals`, `crowd`, `fight`, `gang`, `garden` by `crowd`, `gesture`,
    `jobs`, `prejudice`, `record`, `stealth`, `strays`, `bus` until it is cut): M33's "large"
    row. They leave one at a time as each becomes a system with its own state; not this task.
  - **The system list.** `sim::Systems` (`sim/systems.rs`): plain data the shell builds and
    the simulation is made with (`Sim::with(seed, &'static Systems)`; the tests' `Sim::new`
    is the whole game's list, in test code only). Function pointers, as now, so the step
    costs what it did and allocates nothing:
    - `steps: &[&[(Phase, Step)]]`: today's `feature::STEPS`, the same lists in the same
      order, each still in its own file; `Phase` and its fifteen values unchanged. The list
      of lists is the shell's (`app/systems.rs`), with the simulation's own (`sim::STEPS`)
      first as now.
    - `prompts: &[&[Prompt]]`: today's `feature::PROMPTS`, the same.
    - `hears: &[Hear]`, `Hear = fn(&mut Sim, &Event)`: who is told, at once and in this
      order, what the step cannot settle itself (`Sim::tell(Event)`).
    Trait objects with their own state were weighed and not taken: an event is raised from
    methods that run outside the step too (a cue, a harness command, a test calling
    `bail_out`), so the listeners must be reachable from `&mut Sim` at any time; systems
    with state would have to live in the simulation, which is `Parts` under another name.
    `Parts` therefore shrinks by state becoming data on entities, and stays for what is
    left (below).
  - **The events and data, with the call each replaces** (`sim::Event`, three):

    | old call by name | where | it becomes |
    |---|---|---|
    | `ride::offered(s, i)` ×3 | `step_prompts`, `try_enter`, (`ride::meet`) | the simulation's own question of a car, `Car::gives_rides()`: a trap with its own driver on it |
    | `ride::prompt` | `step_prompts` | the simulation's own words, by the driver's look, as "Get on the trap" is |
    | `ride::ask` | `try_enter` | the simulation's own: boarding `How::Beside` is its `Board`; no one stops with the police about |
    | `ride::up(s, i)` | `update_board`, the end of `How::Beside` | `Event::SatBeside(i)` |
    | `ride::use_key` | `update_player`, F while `Mount::Riding` | `Event::GuestUse` |
    | `ride::riding(s)` | `Sim::mount` | data on the car, `Car::guest: Option<Guest>` (as `Car::driven`): he is up beside its driver |
    | `ride::halt(s, i)` | the traffic's driver (`car_ai`) | the car's own: `guest` asked down, or he is climbing up or down it (`Board`) |
    | `ride::snapshot` | `animals_snapshot` | the shell adds the ride's fields after the animals' (`App::snapshot`), in the same place in the line |
    | `scramblers::rider_off(s, i, thrown, by)` ×2 | `hurt_car`, `bail_out` | `Event::RiderOff { car, thrown, by_player }` |
    | `driven::start`, `end`, `face` | `sim/cue.rs`, `DriverCue` | the cue handed on to whoever the shell listed to answer it, with its reply (`Systems::driver`, a fourth entry of the list: an event has no reply); `Driven` the type is beside `Car` |
    | `feature::STEPS`, `PROMPTS` | `Sim::step`, `step_prompts` | `self.systems.steps`, `.prompts` |
    | `Feature::pose(&mut Render)` | `eggs.rs`, `site.rs` | `pose(&mut dyn Any)`, as `StoryView::any`: `feature.rs` names no renderer |

    The 10 `RIDE`/`MOTO`/`SCRAMBLERS HOOK` comments: the five `RIDE` and three `SCRAMBLERS`
    go with the calls above; the two `MOTO` (`try_enter`, `exit_car` at a bike) are the
    simulation's own vehicle (`sim/moto`), a kind of `How`, and keep their words without
    the tag.
  - **The core's interface** (end state 2), designed here, built field by field after the
    cut. Outside files touching each (`cohesion.py`): `player` 60, `cars` 41, `world` 37,
    `cam` 37, `humans` 29. Features get the same handle as the story, `sim::Cued`, which
    stops being "all of `Sim`, read-only": its reads become methods, by question:
    - *who is where*: `him() -> Him` (place, heading, pace, alive, armed: a copy, not
      `&Player`), `person(id)`, `people_near(x, z, r)`, `car(id)`, `cars_near(x, z, r)`;
    - *what he is on*: `mount()` (M25), with `seated()`, `drives()`, `steers()`;
    - *nearest, in sight*: `in_sight` (17 uses in the story alone), `nearest_car`,
      `nearest_person`, the camera's place and aim (`view()`);
    - *the ground and the town*: `footing::at` and `roads::` already (the map is below the
      simulation and is no part of the knot): `world` is asked for collision only
      (`blocked`, `collide`, `los`), three questions.
    - *changes*: `Cue`, and for what a feature does every step to its own people and
      vehicles (the lads, the gang's motors, the guards) a handle on the entity it brought
      out, by id, in its terms (`walk to`, `face`, `say`, `drive to`), as `CastCue` and
      `CarCue` are for the story's.
    Order: a field with few outside files first to prove it (`fx`: 104 pushes from 16 files
    become one verb, `show`), then `humans`, `cars`, `player`; `cam` and `world` last.
  - **`Parts` and `Asked`.** `Rides`' ride under way becomes `Car::guest`; what is left in
    `Parts` is what the harness is told of the last ride, `Scram`, and the last mount.
    `Asked::goal` is not about the police: it goes to the crowd it is for (`Crowd::goal`).
  - **Order of work**, a commit each, everything green after each: (a) the step handed its
    systems; the plain moves M33 listed (the traps' five pop counters into `Pops`, `bus.rs`'s
    three methods); (b1) `ride`; (b2) `scramblers`, and `pose`; (b3) the small edges by name
    (`fx`, `bus`, `signals`' tests, `plant`, `driven`); (c) the interface, `fx` first.
  - **As built**, measured after each commit (`run_all.sh`; the full tests on the Studio
    after each: map 159, core 432 passed every time, as at the start, no golden file in any
    diff):

    | after | `Sim` fields | `Sim` methods (files) | outside writes (files) | the knot | mutual pairs |
    |---|---|---|---|---|---|
    | the start (`f65fcc6d`) | 58 | 337 (25) | 730 (74) | 26 | 30 |
    | (a) the step handed its systems | 59 | 337 (25) | 730 (74) | 26 | 24 |
    | the traps' pop counters, `force_trap` | 54 | 337 (25) | 730 | 26 | 24 |
    | (b1) `ride` and (b2) `scramblers`, `pose` | 54 | 339 (26) | 729 (75) | **18** | 22 |
    | (b3) `fx`, `plant`, `bus`, the test files, `Crowd::goal` | 54 | 339 (26) | 717 (73) | **14** | 19 |
    | (b3) `driven` | 54 | 339 (26) | 717 (73) | **13** | 18 |
    | (c1) `fx`: `Sim::show` | 54 | 343 (27) | 616 (75) | 13 | 18 |
    | (c2a) `sim::Known`; `Cued` is its questions | 54 | 343 (27) | 616 (64) | 13 | 18 |
    | (d1) `record` out of `Sim` | 53 | 345 (27) | 615 (64) | **12** | 17 |
    | (d2a) the features' save is the list | 53 | 343 (27) | 615 (64) | 12 | 17 |
    | (d2b) `prejudice` out of `Sim` | 52 | 331 (26) | 584 (64) | **11** | 16 |
    | (d3) `gesture` under the simulation | 52 | 331 (26) | 584 (64) | **10** | 15 |
    | (e) `sim` names no `feature` | 52 | 331 (26) | 584 (65) | 10 | 14 |
    | (f) a feature's cue is handed on | 52 | 331 (26) | 596 (65) | 10 | 14 |
    | (g1) `strays` out of `Sim` | 51 | 293 (25) | 586 (65) | **9** | 13 |
    | (g2) `stealth` out of `Sim` | 50 | 270 (24) | 548 (65) | **8** | 12 |
    | (g3) `gang` out of `Sim` | 49 | 254 (24) | 524 (66) | **7** | 11 |
    | (h0) a part asked for while it is out does not stop the shipped game | 49 | 254 (24) | 524 (66) | 7 | 11 |
    | (h1) `crowd` is the simulation's own, `garden` a feature over it | 49 | 254 (24) | 524 (66) | **5** | 9 |
    | (h2) `fight` out of `Sim` | 48 | 208 (23) | 447 (66) | **4** | 8 |
    | (h3) `animals` out of `Sim` | 45 | 195 (22) | 427 (66) | **3** | 7 |
    | (i0) the save pinned to the byte | 45 | 195 (22) | 427 (66) | 3 | 7 |
    | (i1) his standing and belongings: `sim/progress.rs`, `Car::own` | 46 | 196 (23) | 415 (67) | 3 | 7 |
    | (i2) `cob_away`, `mare_away` the animals' | 46 | 196 (23) | 415 (67) | 3 | 7 |
    | (i3) the work out of `Sim` | 45 | 162 (21) | 384 (67) | **0** | 6 |
    | `Stealth::clear` takes its own guards only (a fix, not a slice) | 45 | 162 (21) | 384 (67) | 0 | 6 |

    (g3)'s commit message says 252 methods in 23 files and a score of 7.4: it was measured
    before the new file `sim/hunt.rs` (`Sim::hunt`, `Sim::box_in`) was in git's index, which
    is where the tool lists files from. With it the methods are 254 in 24 files and the
    score is 7.3, as at (e): the fields gone are worth less to it than a rounding.

    Score 6.9 → 7.2 at the last commit (dependencies and encapsulation; 7.1 before the docs that named `bus.rs` were mended). Fields: `systems` in; `force_trap`,
    `trap_seen`, `trap_max`, `trap_cam`, `trap_pops` out (`Pops::traps`; `force_trap` a
    parameter). Methods +2: `Sim::tell`, `Sim::halts_for_guest`.
    - **Who left the knot and why** (`knot.txt`, 13 lines out): `scramblers` and `ride`
      (nothing in the simulation names them: events and `Car::guest`); `render`, `beasts`,
      `eggs`, `site`, `clocks`, `busker` (the renderer was reached from every module that
      implements `Feature`, through `pose(&mut Render)`, and from the simulation through
      the two above; `eggs` and `site` use the renderer, `clocks` and `busker` were held by
      it); `fx` (three constants that were the simulation's), `plant` (one function that
      was the simulation's vehicle), `signals` (a test file the tool read as code),
      `driven` (its cue handed on, its data beside `Car`); and `bus`, **which left by being
      counted as what it is, not by a cut**: `bus.rs` is `sim/bus.rs`, the traffic's (three
      `impl Sim` methods called by the traffic's spawner and driver, no feature, no state).
    - **The 13 left**: `sim`, `feature`, and eleven whose state is a typed field of `Sim`
      with `impl Sim` methods: `animals`, `crowd` (and `garden` by it), `fight`, `gang`,
      `gesture`, `jobs`, `prejudice`, `record`, `stealth`, `strays`. `feature` stays while
      the simulation uses any module that implements `Feature` (and `sim/carry.rs`,
      `sim/moves.rs` implement it themselves).
    - **The step's time** (`sim::tests::step_bench`, ignored: 3,000 steps of the town as it
      starts, the best of seven, release, on the Studio, this build and `f65fcc6d` turn
      about): 539.7 and 535.1 µs a step after, 542.5 and 539.3 before: no slower (-0.6%,
      inside the noise). The bench's check (his place and every car's, summed over the
      seven runs) is the same number to the last digit on both, -49785.258: the same
      simulation. The list is static data and function pointers, an event is a value passed
      to at most two functions: nothing is allocated for either.
    - **Not as it was, in states play does not reach**: the trap he rides taken out of the
      world from under him is `Mount::Aboard` at once (it was `Riding` until the ride's next
      step noticed), as M33 found of `driven`. One line of one ride test reads
      `Guest::down` where it read the ride's own flag. Nothing else in a test changed.
    - **`Parts`** is not gone: it keeps what the harness is told of the last ride and the
      ride's own clock (`Rides`), `Scram`, and the note of the last bike mount. Systems
      that keep their own state as trait objects would not remove it (the design, above).
    - **Behaviour unchanged, in play**: the client built from the last code commit; the
      eighteen scenarios of the features touched (`smoke`, `gang`, `ride-along`,
      `scramblers`, `moto-mount`, `moto-ride`, `trap`, `mount-trap`, `traffic-traps`,
      `farm-vehicles`, `eggs`, `boxing`, `fair-fight`, `job-scrap`, `job-labour`, three
      stories) and then every `story-*`: 36 scenarios, **724 of 724 checks**, no page
      error (`gang` passes all its checks now). Movement quality, the whole suite under
      the mended harness (next point): do-no-harm all pass; car 85, trap 88, bike-front
      68, bike-left 72, bike-right 82, bike-ride 92, knockdown 92, guard-punch 87; and
      **every one of its 31,643 numbers, for all 46 movements, is the same as `f65fcc6d`'s
      run under the same harness** (`results.json` beside `results.json`: only the run's
      name and time differ).
    - **M33's wobble (`be-hit`'s `hand_off_cm`, 0.89 or 3.47) was the harness's, not the
      game's.** The movement-quality harness plays each movement on exact frames, but
      between two movements (while node measured the last one), and before the first, the
      game ran on by itself for as many frames as the wall clock allowed: about 26 or 33
      before `be-hit`, by two runs of one build with every frame kept. In `combat` the
      brawler of `guard-punch` is still fighting him through that gap, so `be-hit` began
      at a different moment of a leftover fight. Ruled out by the same frames: hash order
      (std on wasm does seed a `HashMap` from addresses, but with the gap closed two
      different builds are identical in every number of every frame), time in the step,
      tile streaming. The fix is in the harness only (`harness/animq/page.mjs`: the page's
      frames are held from the game being ready until a script starts and from a script's
      last frame until the next; a node test of it, `animq/page.test.mjs`, in `--selftest`):
      no Rust, no golden. `be-hit` now reads 93 with `hand_off_cm` 0.88 on every run of
      two differing builds. **Numbers that depended on the gap have new fixed values**
      (`npc-knockdown` 89 → 93; `ride-along` 80, which M25 had found to be one of its two
      outcomes), and the stored baselines were taken with the gaps: retake
      `animq/baselines/reference.json` (the author's to do).
  - **(c) as built**, a commit a slice, on main at `ea1aaf22` (the full tests on the Studio
    after each: map 164, core 437 passed, no golden file in any diff):
    - **(c1) `fx`**: what the town asks to be shown and heard is `sim/shown.rs`: `Sim::show`
      (107 calls from 16 files outside `sim/`; the 51 pushes inside `sim/` are the
      simulation's own and stay), `shown` (the renderer and the tests read what was asked),
      `take_shown` (the shell at the frame's end, a test starting from nothing) and `unshow`
      (the Genie's footsteps, `Cue::Hush`). The field is private to `sim`: no file outside
      it can name the list (the compiler holds it). One call site needed its borrow moved
      (the Genie's puff of smoke read `&sim.player` across the calls: his place is copied
      first); nothing is pushed in another order. Outside writes 717 to 616 (the tool
      counts `sim/shown.rs`'s own two as outside: it is not in its list of `Sim`'s files).
    - **(c2a) the questions, and the story held to them**: `sim::Known` (`sim/known.rs`), a
      trait the simulation implements: what may be read of it from outside, by question.
      `Cued` no longer derefs to `Sim` but to `dyn Known`, so **the director cannot name a
      field of `Sim`** (the compiler holds it; before, it read 16 of them at about 320
      places). Taken by consumer, not field by field as the order above had it, because a
      field cannot be closed until its last reader is converted (the fight alone reads
      `humans` at 94 places, by index), while a consumer can be closed now: the story is
      the one the rule was written for, and its reads are what the questions were designed
      from. The questions, with the places in the story, `ride_on.rs` and `driven.rs` that
      ask each:
      - *him*: `him() -> Him` (122: a copy of what an onlooker could say: place, heading,
        pace, dead, down, the vehicle he is in, boarding, carrying, played as whom, his
        gesture, his cash; not `&Player`), `mount()` (2), `his_car()` (7), `down_fade()` (3);
      - *who and what is about*: `person(id)` (19) and `car(id)` (11), found by id and never
        by a place in a list; `people()` (4), `cars()` (11), `props()` (5), in the order
        they came;
      - *the picture*: `shot()` (28: play's camera, a copy), `fov_scale()` (1),
        `in_sight(x, z, r)` (17);
      - *the town*: `world()` (8: what is solid, the map's own questions; (c5) narrows it),
        `wanted()` (3), `shielded()`, `any_closed()`, `in_closed_to` (2),
        `closed_between_to` (2);
      - *what the features still keep in `Sim`*, read whole and each to go from the trait
        when its feature's state leaves: `job()` (15), `jobs()` (8), `nearest_board()`,
        `boxing()` (8), `police_broke_it_up()`, `gang()`, `record()` (4), `horses()` (2).
      Twenty-six in all for some 290 places; `in_sight`, `mount`, `down_fade` and the three
      of the roads kept clear hand on to the simulation's own methods of the same name, the
      rest are the trait's own. The records answered with (`Human`, `Car`, `Prop`) are the
      simulation's, to read: who it is, where, how it stands. **Deep where it counts**:
      what is hidden is how the simulation keeps things (which list, what order, which
      index: `player_car()`'s index and `cars[i]` are gone from the story, as is every
      `iter().find(|h| h.id == id)`), and the player's workings; what is not hidden is
      what a person or a vehicle is.
      **Whether features and the story share the handle: the read side yes, the write side
      no.** A feature asks the same questions (`ride_on.rs`'s three readers and
      `driven::car`, `done` take `&dyn Known` now; the trait is in scope with `sim::*`), so
      "who is that" has one answer and one place to change. The story's one way in, `cue`,
      stays the story's and the shell's features' (it acts at its turn in the frame, after
      the step, in a scene's terms); a feature in the step works on its own cast by
      `&mut`, by the ids it brought out (the author's decision: option B), and that is not
      a cue. A reader handed a `Cued` passes `&**sim` (47 places): the questions alone.
      Reads from outside `Sim`'s files 2,866 to 2,606, files touching its fields 75 to 64.
      The tool does not count the trait's 26 methods among `Sim`'s 343.
      **Not done here**: the features (`fight.rs`, `gang.rs`, `stealth.rs` and the rest)
      still name `humans`, `cars` and `player`; those fields stay `pub(crate)`.
  - **(d) the typed fields, as built**, smallest first, a commit each:
    - **(d1) `record`** (1 field; written at 7 places in `sim/`, `fight.rs` and
      `jobs/run.rs`, saved by `gang.rs`): the run record is `record.rs`'s own, kept with
      the world (`sim::Parts`), and **`record` has left the knot (13 to 12)**. The
      simulation says what happened and does not know who counts it: five more of
      `sim::Event` (`Harmed`, `Nicked`, `Wrecked`, `Wanted`, `Paid`) at the same places the
      field was written, heard by `record::hear` (third of `app::systems::HEARS`).
      `Harm` (what hurt somebody) is the simulation's, where `hurt_human` takes it. Others
      read it with `record::of(&dyn Known)` (the story's four places; `Known::record()` is
      gone and `Known::parts()` is there for this), and only `record.rs` can write it.
      **A feature can add to the save**: `sim::Kept` (`key`, `save`, `load`), listed in
      `app::systems::KEPT`. `Parts` stays for this kind of state, as the design said: an
      event is heard from `&mut Sim` at any time, so what hears it is kept where
      `&mut Sim` reaches.
    - **(d2a) the features' part of the save is that list**: `Sim::extra_save` and
      `extra_load` were two methods in `gang.rs` that named the gang's, the fights', the
      prejudice's, the record's and the secrets' fields. They are the simulation's
      (`sim/systems.rs`) and name nobody: each `key=value` is its feature's `Kept`
      (`gang::KEPT` `gk`; `fight::KEPT_WON`, `_LOST`, `_KEYS`, `_GAP` `bw bl bk bg`;
      `prejudice::KEPT` `pm`; `record::KEPT` `rr`; `clocks::KEPT` `fd`, only once he has
      found one), in `app::systems::KEPT` in the order the line has always had, so a save
      is the same bytes. A game taken in is said (`Event::Loaded`), which is how Mallone's
      panel is told again (`gang::hear`).
    - **(d2b) `prejudice`** (1 field, 14 methods, 61 uses in its file and 6 outside):
      stop and search, the shopkeepers and the Gazette's headline are `Prejudice`, the
      file's own part: its fourteen `impl Sim` methods are methods of `Prejudice` handed
      the simulation (taken out while they run, `with`, as the lads' is), others read it
      with `prejudice::of(&dyn Known)` (the renderer's billboards, the record), and
      **`prejudice` has left the knot (12 to 11)**. What the simulation called by name is
      three things it is handed, none of them the prejudice's alone:
      - **the use key's takers**, `Systems::uses` (`app::systems::USES`, each file's
        `USES`): `update_player` asked `box_use() || shop_use() || stealth_use()` by name;
        it asks the list, in that order, the first that takes it (`Sim::use_taken`). The
        fight's and the warehouse's entries are there too, so those two calls by name are
        gone as well.
      - **what an act counts for when it is his**, `Systems::weigh` (`prejudice::weigh`):
        `Sim::crime` asked `prej_heat` by name. How long until the HUD says so again is a
        part of its own (`Bias`), because a crime can be the constable's own doing while
        the rest is taken out (walking off from a search).
      - **two more events**, `FairWon` and `Mayhem`, told by `fight.rs` where it wrote
        `prej.fair_wins` and `prej.mayhem`, heard by `prejudice::hear`.
      Its constable and shopkeeper are its own cast, held as before (option B). Tests:
      its own four name `of`, `mine` and `with` where they named the field and the
      methods.
    - **(d3) `gesture`** was in the knot for one thing: the harness's `act` command
      (`Puppets`, 200 lines that walk the people and set the camera) lived in the file
      whose data the simulation carries (`Perform`, `Acting`). It is `puppets.rs`, the
      shell's; `gesture.rs` names nothing of the simulation now, is under it as `face.rs`
      is, and **has left the knot (11 to 10)**. A move of code, no line changed.
    - **(e) `sim` does not name `feature`**: the two `Feature` impls that lived in `sim/`
      (the harness's handles: `folkwalk` and the `gear_*` fields in `sim/carry.rs`, `rush`,
      `way` and the moves' fields in `sim/moves.rs`) are `carrying.rs` and `moveset.rs`,
      the shell's, listed in `app::features` where they were. The pair `feature`/`sim` is
      gone (15 to 14 mutual pairs); `feature` itself stays in the knot until no member of
      it is a `Feature` (fight, gang, garden, jobs, stealth and strays name it, and it
      names `Sim`). The ride's test of the drive over the moor is beside the ride
      (`ride_on/moor_ride_tests.rs`): no test in `sim/` names a feature. Moves of code.
  - **Proof that nothing in play changed** (2026-12-03, the Studio, on `27c952bd` against
    `ea1aaf22`, where these slices began): the full tests after every commit (map 164,
    core 437), no told, tile or texture golden in any diff. The step: `step_bench` three
    times each, turn about, 520.1 us before and 521.4 us after (+0.3%), the checksum the
    same (-53447.119). The animq, all 46 movements: every measured number the same as the
    retaken reference (23,164 compared; the three that differ are one check's limit and
    its words, `guard-punch` "no slower than the build before", which is worked out from
    whichever reference it is run against); do no harm: all pass. Scenarios on the built
    client: `smoke gang ride-along scramblers moto-mount moto-ride trap mount-trap
    traffic-traps farm-vehicles eggs boxing fair-fight stealth job-scrap job-labour
    townsfolk people-places ride-on humps` and all 21 `story-*` pass; `warehouse` fails
    one check, `fps > 50` (41 and 47 in two runs), and fails the same check on a client
    built from `ea1aaf22` (47): a frame-rate limit of that scenario on that machine, not
    of this work.
  - **(f) and (g) as built** (2026-12-03, from main `17dde4f1`; a commit a slice, the full
    tests on the Studio after each: map 164, core 437 passed, no golden file in any diff):
    - **(f) a feature's cue** (the author's decision: one entry, not events, because some
      cues answer). The cues that are a feature's to do are `sim::Handed`, a group each (the
      jobs', the horses', the fights', Mallone's lot's, a driver beside him, the strays sent
      off), and go out by one entry of `Systems`, `cue`, which took the place of `driver`:
      `app::systems::cue` says whose each group is (`jobs::cue`, `animals::cue`,
      `fight::cue`, `gang::cue`, `driven::cue`, `strays::cue`) and the feature does it and
      answers (`Reply`). The bodies moved as they were out of `sim/cue.rs`. `FightCue`'s three
      for Mallone's lot are `GangCue` (five places in the director); what the story's own
      words asked of the jobs' state (`StoryMoved`, `Rep`, `Purse`) goes the same way
      (`JobCue::Stale`, `JobCue::Rep`). Outside writes rose by 12: the bodies count as
      outside now that they are in the features' files, and fall again as each field goes.
      **Still in `sim/cue.rs` by name**: the kerb and the tow asking the jobs whose a car is
      (`jobs.own_of`), and `CastCue::Mine` clearing the fight's mark on somebody
      (`boxing.set_fighter`); they go with `jobs` and `fight`.
    - **(g1) `strays`** (1 field, 40 methods): the dogs are `strays.rs`'s own in `Parts`, its
      methods its own functions handed the simulation, read with `strays::of`. Handed:
      **who else stands about** beside the simulation's people and vehicles,
      `Systems::stood` (`app::systems::STOOD`: each says where its own are, by a call each),
      which the traffic's driver waits for (`Sim::others_in`, was `stray_in`) and the watch
      for things coming and going in view lists (`Sim::others`); the dogs' step is their own
      entry of `STEPS` (it was the last line of `update_animals`; no other system has that
      phase, so the order is the same); their dice are thrown when the seed is told
      (`Event::Seeded`, at `Sim::reseed`). `on_carriageway` is the roads'
      (`chore_map::roads`).
    - **(g2) `stealth`** (1 field, 24 methods): `Stealth`'s own methods handed the
      simulation, read with `stealth::of`. Handed: `Event::Shot` (everybody in the warehouse
      hears it); **what else is solid to a walker**, `Systems::solid`
      (`app::systems::SOLID`: the store room's door), asked by `Sim::kept_out` where
      `stealth_doors` was; and **`Human::posted`**, who the pavements' AI leaves alone,
      set by whoever posts somebody (the warehouse's guards, the building site's watchman).
      *This puts back on `Human` what Epic 10.4f took off it* (`guard`, to a table of ids
      in `Stealth` that the people's step asked for every person): it is two features' and
      the step's, and a table asked from the step is what tied the step to the feature.
      `CROUCH_V` is the moves' own. The gang no longer asks the warehouse whether he is held
      there: the warehouse says so after each change (`gang::watched_elsewhere`, in
      `stealth::with`), so `stealth` names `gang` and not the other way about.
    - **(g3) `gang`** (1 field, 17 methods): `Gang`'s own methods handed the simulation, read
      with `gang::of`; `Known::gang()` is gone; the warehouse uses three verbs
      (`gang::alert`, `chase`, `call_off`). Handed: **whose a vehicle after him is when it
      is not the police's**, `Systems::hunt` (`gang::hunt`): whether this one is after him
      and from how near it boxes him in; asked by the traffic's driver only of a car that
      chases at all (it asked `gang.motor` of every car). The boxing-in has nothing of
      Mallone's in it and is the driver's own (`sim/hunt.rs`, `Sim::box_in`: `gang_drive`
      as it was). Four more events at the places of the calls and writes they replace:
      `HuntOut` (the lads get out), `ManDown` and `LeftOnFloor` (told by `fight.rs`),
      `CastTaken` (`CastCue::Mine`).
    - **The rule that came out of these three**: what the step asks of a feature in its
      middle is one of four things, and each has its list or entry: something *told*
      (`Event`), something *asked of everybody listed* (`stood`, `solid`, `uses`,
      `prompts`), a *single answer by whoever was listed* (`hunt`, `weigh`, `cue`), or
      *data on the person or vehicle* when it is asked for every one of them every step
      (`Human::posted`, as `Car::guest` and `Car::driven`): a table kept by the feature
      and asked through `Parts` costs a hash every time, which is nothing for a cue and
      too much per person per step.
    - **`Parts` and being taken out**: a part is out while its feature works on it
      (`with`), and asking for it then stops the game (`Parts::kept`; since (h0), below,
      the tests and a debug build only), where
      `mem::take` used to hand back an empty one silently. Nothing in the tests, the
      scenarios or the movement runs asks for one that is out; it is the thing to look at
      first if a new call from inside a feature's step ends in that message.
  - **Proof that nothing in play changed, (f) to (g3)** (2026-12-03, the Studio, on
    `c141c2ea` against `17dde4f1`, where these slices began): the full tests after every
    commit (map 164, core 437), no told, tile or texture golden and no baseline in any
    diff. The step: `step_bench` three times each, turn about (slot `simcore-base` holds
    `17dde4f1`'s sources): before 535.0, 532.9, 520.8 us, after 521.5, 520.4, 520.1 us
    (another agent's build had the machine for the first two pairs: load 16); best against
    best -0.1%, the checksum the same on all six (-53447.119). The handed lists cost
    nothing that shows: the dogs are asked for through `Parts` once for a car's look
    ahead as they were through the field, and `hunt` only of a car that chases. The
    animq, all 46 movements: every measured number the same as the reference (23,164
    compared; the three that differ are one check's limit and its words, `guard-punch`
    "no slower than the build before", worked out from whichever reference it is run
    against, as before); nothing worse, nothing better, do no harm: all pass. Scenarios on
    the client built from `c141c2ea`: `smoke gang boxing fair-fight job-scrap eggs trap
    ride-along moor-ride ride-on humps strays stealth` pass every check (281 of 281) and
    all 21 `story-*` (387 of 387), no page error in any; `warehouse` fails one check of
    seven, `fps > 50` (50 this run; 41 and 47 before, and 47 on a client built from
    `ea1aaf22`): that scenario's frame-rate limit on that machine, as recorded above.
  - **(h) as built** (2026-12-03, from main `f0a2d4dd`; a commit a slice, the full tests on the
    Studio after each: map 164, core 437 passed, no golden file in any diff; score 7.3, 7.4,
    7.5, 7.6):
    - **(h0) a part that is out** (`b656cfe6`): `Parts::kept` stopped the game when a feature's
      state was asked for while its feature had it out. It stops the tests and a debug build
      only (`cfg!(any(test, debug_assertions))`: the tests are built for release, so a
      `debug_assert!` alone would never check them); the shipped game gives the asker what
      `mem::take` used to, an empty one that the real one is put back over. No wrapper
      (`with`) has a stop of its own or a way out between taking and putting back.
    - **(h1) `crowd` with `garden`** (`c8cf45ed`; the author's decision: option A). `crowd.rs`
      is `sim/crowd.rs`, counted as what it is, as `bus` went; `Stay` stays off `Human`. The
      ten places it named `garden.rs`: the beer garden's plan (`TABLES`, `BENCH_OFF`, `SCREEN`,
      `has_screen`) was the map's all along and is read there; who drinks (`drinker_look`) is
      the crowd's dressing of a spot and moved to it; and **the match on the screens is
      `matchday.rs`**, under the simulation (its clock, goals and sides worked out from the
      time, where the screens stand from the map, what a goal does to a drinker by who they
      are: it names nothing of the simulation). The crowd, the feature and
      `render/telly.rs` ask it; what the screens show now is `Crowd::showing(time)`.
      `garden.rs` is the feature that is left (the harness's command, the snapshot, the
      sound's panel). Nothing was added to `Systems` or `Known`. **`crowd` and `garden` have
      left the knot (7 to 5).**
    - **(h2) `fight`** (`166db48c`; 1 field, 46 methods): `Boxing` is `fight.rs`'s own in
      `Parts`, its methods its own handed the simulation, read with `fight::of`, a plain fact
      of it written with `fight::mine`, anything that moves people done with `fight::with`
      (the gang's and the warehouse's `spawn_fighter`, `make_hostile`). `Known::boxing()` and
      `police_broke_it_up()` are gone. Handed: **the fighting with fists as the step meets
      it**, `Systems::fight`, one entry that is an interface the simulation declares
      (`sim::Fighting`) and the fights implement (`fight::Hands`): `keys` (pressed for him by
      the harness), `hands` (what the keys ask of his hands; whether fire is his fists'),
      `frame` and `top` (squared up, which way is forward and how fast he may go), `gun` (one
      found is one carried), `moves` (one step of a person who is a fighter in a fight, asked
      of every person, the table looked in before anything is taken out). An interface and
      not six entries or a cue's enum, because the six answer with different things and are
      all one module's. Told: `Event::Slipped` (squared up, a roll is a slip) and the
      `CastTaken` there already, heard by `fight::hear`. **What the fights tell while they
      are out is told with them put back** (`Boxing::tell`): `ManDown` is heard by Mallone's
      lot, who then read who of theirs still stands; left out, they would read an empty
      table (the tests stop on it, the shipped game would not). **`fight` has left the knot
      (5 to 4).** `tools/maint/knot.py` took the simulation's cycle having become smaller
      than the drawing modules' (`gfx`, `look`, `meshgen`, `models`, `tex`: 5, as it has
      been) for a new knot: the other cycles are held a line each in
      `tools/maint/cycles.txt`, and it stops if one grows or one appears.
    - **(h3) `animals`** (`3ef279f3`; 3 fields, 15 methods; taken before `jobs`, below):
      `Animals` (horses, sheep, coursing) is `animals.rs`'s own in `Parts`, read with
      `animals::of`. `Known::horses()` is gone. Told: `Event::Fresh(cell)`, a tile of the map
      come in, where `animals_absorb` was called. Handed: the horses and the sheep are two
      more of `Systems::stood`, before the dogs; a `Stood` now says what its own are called
      (`kind`: the pops take their kinds from the list, not an array of six) and whether a
      driver waits for one (`halts`: the dogs only, as it was). `Sim::in_sight` was written
      in `animals.rs` and is the camera's (`sim/camera.rs`); `Sim::animals_snapshot` is
      `Animals::snapshot`, the same line. **`animals` has left the knot (4 to 3).**
    - **`Systems` and `Known` after these**: `Systems` has one entry more (`fight`), `Known`
      three questions fewer (`boxing`, `police_broke_it_up`, `horses`); `Event` two more
      (`Slipped`, `Fresh`).
  - **Proof that nothing in play changed, (h0) to (h3)** (2026-12-03, the Studio, on
    `3ef279f3` against `f0a2d4dd`, where these slices began): the full tests after every
    commit (map 164, core 437), no told, tile or texture golden and no baseline in any
    diff. The step: `step_bench` three times each, turn about (slot `simcore-base` holds
    `f0a2d4dd`'s sources, put there by hand: `remote.sh` with that slot would send this
    checkout over them), load 2.8 falling to 1.6: before 520.7, 520.8, 521.9 us, after
    522.2, 522.6, 521.9 us; best against best +0.2%, the checksum the same on all six
    (-53447.119). The animq, all 46 movements: every measured number the same as the
    reference (23,167 compared; the three that differ are one check's limit and its
    words, worked out from whichever reference it is run against, as before); nothing
    worse, nothing better, do no harm: all pass. Scenarios on the client built from
    `3ef279f3`: `smoke gang strays stealth boxing fair-fight job-scrap eggs trap
    ride-along moor-ride ride-on humps` pass every check (281 of 281) and all 21
    `story-*` (407 of 407), no page error in any; `warehouse` fails `fps > 50` (two of
    its seven checks in the long run, 50 and 43; one, 50, run again on its own): that
    scenario's frame-rate limit on that machine, as recorded above.
  - **`Human::posted`, looked at as asked** (it puts back on `Human` what Epic 10.4f took
    off, a mark that somebody else moves this person): **it should stay.** What 10.4 was for
    is a feature's *state* off the person (`Stay`, a fighter, a guard's round), and `posted`
    is none: one bit that says the pavements' AI leaves him be, set by whoever posts him,
    the same thing `actor` says for a scene's people, and the step reading it names nobody.
    The other way (the step asks a list who has each person) was measured by making the
    people's step ask two features through `Parts` for every person where it reads the bit
    (a throwaway change, not committed): 523.5, 523.7, 524.3 us a step against 522.7 as committed, about 1 us (0.2%), at the edge of what the bench can tell apart, for two features; it would grow by as much again for each feature that posts people, and buys nothing the bit does not give. `Systems::fight.moves` is that other way
    in use, because a fighter is moved in the middle of the loop and a bit cannot do that;
    it costs what the table in `Sim` did (the bench above). **One thing found on the way,
    not changed** (it was so before the bit, when the site's watchman was put in the
    warehouse's table of guards): `Stealth::clear` removes everybody posted, whoever posted
    them, so the warehouse being reset while the site's watchman is at his post takes the
    watchman out of the world. It should remove its own guards (it has their ids); that
    changes what happens in a state the scenarios do not reach, so it is the author's to say.
    (Decided and done, "(i) as built".)
  - **Looked at and left** (M33's small candidates): `finds` is one number two features
    share (the clocks and the mushroom) and the save keeps: it has no better home than the
    world. `acting` is what the story's cues write and the renderer reads, the simulation's
    to carry. `closings` is read by the traffic itself (`sim/graph.rs`), so it is the
    simulation's, and `signals.rs` is its one writer.
  - **(i) as built** (2026-12-03, from main `8c60926a`; the author's decision on the split:
    the work to `jobs.rs`'s own part, his belongings and standing the simulation's data, the
    two flags the animals'. A commit a slice, the full tests on the Studio after each: map
    164, core 439 passed (437 and the two of (i0)), no golden file in any diff; score 7.6,
    7.6, 7.6, 7.7):
    - **(i0) the save pinned** (`06e1b10e`): `app/tests/save.rs`, two tests through the
      shell's commands only: the save's string after a known run of buying and earning is
      these bytes and comes back the same, and old saves (shorter, older fields) are taken
      in as they were. Written before anything moved; they passed unchanged through (i1) to
      (i3).
    - **(i1) his standing and belongings** (`29bc7b3e`): `sim::Progress`
      (`sim/progress.rs`): `rep`, `done`, `owned`, `upgrades`, `kit` and the save's clock
      (`stale()`, `due()`), with the save's string written and read there
      (`Sim::save_string`, `load_progress`, `reset_progress`, `grant`, `apply_tune`). The
      table `own` of his vehicles is `Car::own` (0 not his, else the `OWN_*` bit), read
      where the tidy-up, the kerb and the tow read it, with no table to keep in step. The
      trap's wind reads `progress.kit` beside the car. One step of the simulation's own
      (`watch_progress`, in `Phase::Jobs` where the jobs' did it) keeps the save's clock.
      `Known::progress()` is the one question added; `JobCue::Stale` and `JobCue::Rep` are
      gone (`Cue::StoryMoved`, `Rep`, `Purse` are answered by the simulation). **One thing
      dropped, on purpose:** `load_progress` used to forget which board's offers were made
      (`offers_key`), so the list was made again after a load; it is the jobs' state and
      the offers are a function of the board and his tier, which `refresh_offers` checks
      when a board is opened, so nothing read the difference (no test or golden moved).
    - **(i2) the two flags** (`72230b8e`): `cob_away` and `mare_away` are fields of
      `Animals`, set by `animals::cue` where they were; `Jobs::gry_chored` no longer folds
      the cob's in (the animals ask both). `animals` names `jobs` for `gry_chored` only.
    - **(i3) the work** (`6e9197a2`): `Jobs` is `jobs.rs`'s own part in `Parts`: `jobs::of`,
      `jobs::on` (the job he is on), `jobs::with`. The 35 `impl Sim` methods of `jobs.rs`
      and `jobs/run.rs` are 23 methods of `Jobs` handed the simulation and 12 functions of
      the file. What the simulation did by name:

      | by name in `sim/` | it is now |
      |---|---|
      | `board_open()` in the player's step | `Systems::keys` (`app::systems::KEYS`: the jobs' board, then the fights' `box auto`): whoever has a say in his keys before he is stepped. `Fighting::keys` was that and is gone |
      | `job_fail` in `end_run` | `Event::Out { nicked }`, which takes the place of `Event::Nicked` told on the line before: the record hears it, then the jobs |
      | `board_spawn` in `absorb_fresh_cells` | `Event::Fresh`; `jobs::hear` is listed before `animals::hear`, so a tile's board takes its ids before its horses, as it did |
      | the car a job wants, in `try_enter` | `Systems::sought`, one answer (`jobs::sought`); `Car::job` does not say it, a scene's vehicles carry the mark too |
      | `JobKind`, `Mode` in `JobCue` | `JobCue::Start` takes the kind by its name; `Mode` is the cue's own word (`sim::Mode`), which the jobs use for their targets |
      | `Known::job()`, `jobs()`, `nearest_board()` | gone: the story asks `jobs::on`, `jobs::of`, `jobs::nearest_board` |

      `jobs::hear` for `Event::Fresh` does not touch `Parts` (`board_spawn` is a function of
      the file): `job_goto` brings tiles in while the jobs' state is out.
      **Tally of the interface** over (i): `Known` -3 +1 (`progress`), `Systems` +2 (`keys`,
      `sought`), `Fighting` -1, `Event` 0 (`Out` for `Nicked`), `JobCue` -2.
    - **The knot is gone.** `sim` uses `boxing`, `coats`, `compare`, `docks`, `footing`,
      `gesture`, `grid`, `look`, `matchday`, `math`, `meshgen`, `plan`, `roads`, `sun`,
      `town`, `world`, none of which uses it. `feature` (uses `js`, `json`, `sim`) left with
      `jobs`, as said: nothing else held it. `tools/maint/knot.txt` is deleted and `knot.py`
      now stops the run if any cycle has `sim` in it again, naming who uses whom. The two
      cycles left are not the simulation's and are as they were (`cycles.txt`): the drawing
      modules (`models`, `look`, `gfx`, `meshgen`, `tex`) and the renderer with `eggs`,
      `beasts`, `site`.
    - **`Stealth::clear`** (`22785c35`, the author's decision; a fix, the one change of
      behaviour here): it removes the warehouse's own guards (their ids) and nobody else
      posted. Test `a_reset_takes_the_warehouses_guards_and_leaves_the_others_posted`; core
      440 passed; no golden moved.
    - **The proof** (at `22785c35`, against `8c60926a`, on the Studio): the step's time
      (`step_bench`, three each, turn about, started with the load at 2.0): 569.7, 552.6,
      569.8 us a step before, 555.1, 566.7, 565.1 after (means 564.0 and 562.3: -0.3%, inside
      the noise; a first set taken while the Studio was busy, load 10, read 548.1, 548.0,
      567.7 before and 550.2, 565.3, 565.1 after, +1.0%), the same checksum (-53447.119) in
      all twelve. The WebGPU client builds. `animq`: all 56 checks equal the reference, none
      better, none worse, do-no-harm all pass. Scenarios, all ok with 0 errors: `smoke`,
      `gang`, `strays`, `stealth`, `boxing`, `fair-fight`, `job-scrap`, `eggs`, `trap`,
      `ride-along`, `moor-ride`, `ride-on`, `humps`, `warehouse` (7/7: its `fps > 50` limit
      held this time), the fourteen other `job-*` and all twenty-one `story-*` (49
      scenarios).
  - **(j) the people, the vehicles and him: the design** (2026-12-03, on `d90f51d6`, before any
    code; the rule is the author's, option B: *a feature keeps direct hold of the people and
    vehicles it itself brings in; everything else it reads by question and changes by a verb*).
    - **The count, and what holds it.** `tools/maint/direct.py` counts, file by file, the
      places outside `sim/` (tests apart) that name `.humans`, `.cars` or `.player` on anything
      but `self` (the renderer's own figures have those names): **1,049 in 42 files** (the
      1,056 in 47 of "What is left" was another pattern: it took the director's
      `known.cars()`-style reads and missed some of the renderer's). The tool keeps a line a
      file in `tools/maint/direct.txt` and stops `run_all.sh` if a file has more than its
      line; a line that has fallen is lowered. The fields go `pub(in crate::sim)` when the
      file is empty.
    - **The survey: what the 1,049 are doing** (sorted by a script, by what follows the
      field and whether it is written; the split of own and others' is by reading):

      | what the place does | places | where most are | it becomes |
      |---|---|---|---|
      | *where he is*: `player.x`, `.z`, `.y`, `.heading` read | 244 | every feature (scramblers 28, strays 28, stealth 21, gang 18) | `Known::him()` (there already) |
      | *how he stands*: `.car`, `.dead`, `.rag`, `.board`, `.speed`, `.cash`, `.carry`, `.look` read | 95 | jobs 27, stealth 11, prejudice 10 | `him()` (`car`, `dead`, `down`, `boarding`, `cash`, `look`); `mount()`, `board_view()` for how he is getting on |
      | his moves read (crouched, swimming) | 6 | stealth | two more fields of `Him` (`crouch`, `swim`): what an onlooker sees |
      | him whole, `&player`, off the renderer | 10 | the shell's snapshot and HUD (`app.rs`), `photo.rs`, `radio.rs` | `him()` where it is place and state; the posing view (below) for the snapshot |
      | every vehicle looked through (`cars.iter()`, `.len()`) | 61 | scramblers 9, app 7, strays 6 | `Known::cars()` (there already) |
      | everybody looked through | 41 | gang 7, puppets 5, site 5, stealth 5 | `Known::people()` |
      | one vehicle read by its place in the list (`cars[i]`) | 124 | scramblers 36, farmyard 19, gang 19, jobs 16, ride 15 | `his_car()` where `i` is `player_car()` (about 30); `car(id)`; the feature's own by its `Mine` |
      | one person read by place | 17 | prejudice 6, site 5 | `person(id)`; its own by `Mine` |
      | the renderer: him whole to pose, every frame | 13 (and 44 of the reads above) | `render/people.rs` | **left open, and said so**: the posing view (below) |
      | *he is put, sat, set down, thrown*: `player.x`/`.car`/`.board`/`.rag` written | 55 | stealth 16, ride 13, driven 6, scramblers 5, animals 4, app 4, jobs 4 | verbs (below); the harness's commands by the rig |
      | his purse written | 6 | jobs 4, prejudice 2 | `Sim::pay` |
      | his health and kit written | 5 | dev 2, stealth 2, prejudice 1 | `Sim::mend` |
      | whom he is played as, his gesture | 4 | the Genie 2, puppets 2 | `Sim::played_as`; the rig |
      | his crouch written | 2 | stealth | `Sim::crouch` |
      | people and vehicles brought in or taken out (`push`, `retain`, `dead`, `remove`) | 12 | jobs 4, gang 3, site 3 | `Sim::bring`/`send_off` of a `Mine`; `Sim::clear_cars(ids)` for others' |
      | one vehicle changed | 49 | jobs 13, driven 6, farmyard 6, scramblers 6, ride 5, gang 4, prejudice 4 | about half its own (`Mine`); the rest verbs (below) |
      | one person changed | 33 | prejudice 11, gang 6, site 4 | nearly all its own (`Mine`); puppets and the pram walker by the rig |
      | the harness's commands | 87 | `app/commands.rs` | the rig |
      | the fight, the movement harness | 185 | `fight.rs` 177, `render/animq.rs` 8 | not touched here (another branch) |

      Reads are 611 of the 777 that are neither the harness's nor the fight's; the 441 of
      the first, second, fifth and sixth rows are answered by questions `Known` has
      already, and most of the 141 by place. **No new question is
      proposed**: the survey found none asked by several callers that the six do not answer
      (the nearest trap with its own driver is asked for by three, `animals.rs`,
      `app/photo.rs` and `ride.rs`, each with a different answer wanted of it: left as a
      scan of `cars()`). `Him` grows by what stealth reads of his moves.
    - **Answers.** `him()` is a copy (`Him`), as built. `people()`, `cars()`, `person(id)`,
      `car(id)`, `his_car()` answer with the simulation's records to read (`&Human`, `&Car`),
      as (c2a) built them and said why: what a person or a vehicle is, is not hidden; where
      it is kept is. A copy of a `Car` for every vehicle a feature scans would cost in the
      step; a small copy per question would be forty questions. They stay references.
    - **The verbs** (`sim/verbs.rs`, `impl Sim`; each in the caller's terms and hiding which
      fields it takes; a cue that means the same calls the same verb):

      | verb | hides | callers now |
      |---|---|---|
      | `pay(n)` | his purse, in or out | jobs 4, prejudice 2, `Cue::Pay` |
      | `mend()` | his health whole | dev 2, stealth, prejudice, `HimCue::Mend` |
      | `played_as(look)` | whom he is drawn as, with no change of what he carries (the Genie) | the Genie 2 |
      | `crouch(on)` | his moves' crouch | stealth 2 |
      | `nudge_him(x, z)` | kept out of something solid that is a feature's: a horse, a sheep | animals 2 (4 writes) |
      | `stand_him(x, z, h)` | on his feet at a point out of whatever he was in (the vehicle left braked, his fall and his boarding ended) | stealth's store room; `HimCue::Teleport` over it |
      | `sit_him(car, Seat)` | him in a seat he does not drive from: beside a driver, driven by somebody | ride `up`, driven `start`, `HimCue::Aboard`/`Beside` |
      | `set_him_down(car, How)` | out of that seat: stepping down, or thrown at speed | ride `off` (both ways), driven `end` |
      | `throw_him(knock)` | off what he rides, over the bars | scramblers |
      | `guest(car, state)` | `Car::guest` | ride 5 |
      | `tip(car)` | the dumper's skip | plant 2 |
      | `mend_car(id)`, `clear_cars(ids)` | a vehicle's health; vehicles taken out of the world | jobs' garage 1; jobs 4, gang 2 |

      The seat verbs are bodies that are in the features' files today and are the
      simulation's own workings of him (`Board`, `Ragdoll`, `kx`): they move in whole, as
      `bus.rs` did, and the feature says what it wants. Which of them are one verb with a
      mode and which two is settled when each is moved (no behaviour may change: the
      eleven places that put him on his feet differ in whether his fall is ended, the
      brake set, his pace stilled, the camera turned, the tiles made; a verb takes only
      the callers whose effects are the same, and the rest of the eleven are the harness's
      commands, by the rig). The trailer's tow (`farmyard.rs`: 25 places on two vehicles
      neither of which it brought in) is vehicle mechanics over `sim/trailer.rs`: it moves
      beside it as one verb (`Sim::tow`), like the seats.
    - **A feature's own: one mechanism, `sim::Mine<T>`** (`sim/mine.rs`). The call that
      brings somebody or something in answers with the handle, and the handle is the right
      to change that one and no other:
      `bring(kind, x, z) -> Mine<Human>`, `bring_car(kind, x, z, h, colour) -> Mine<Car>`,
      `take_on::<T>(id) -> Option<Mine<T>>` (somebody already about is made the feature's:
      the constable's car, a man the story hands over; one greppable word for it),
      `mine(m) -> Option<&mut T>`, `walk(m, vx, vz, dt)` (a person moved against the walls:
      `move_human`, for which three features take the person out of the list and put them
      back), `send_off(m)`. `Mine` is `Copy`, says its `id()` (for `person(id)`, the fights'
      table, a snapshot) and cannot be made outside `sim/`. A feature keeps a `Mine<Human>`
      where it kept a `u32`. It is found by id as now (the same scan the features do
      themselves at about 60 places); no table is kept.
      Users, in order: `site` (the watchman, the hands), `eggs/yardman`, `prejudice` (the
      constable, the shopkeeper), `jobs/run` (the fare, the vans), `stealth` (the guards,
      the van), `scramblers` (the bikes, a thrown rider), `gang` (the lads, the lookouts,
      the motors), then the fight.
    - **Left open on purpose: the posing view.** The renderer reads everything of every
      person and vehicle every frame, and all of him (his moves, his fall, his boarding,
      his gesture): a question each would be the record again, slower. `Sim::posing() ->
      Posing { him: &Player, people: &[Human], vehicles: &[Car] }` (`sim/posing.rs`), read-only,
      for `render/` and the shell's snapshot, HUD and photo mode, which tell the page the
      same things. Not on `Known`: the story cannot reach it. About 90 places.
    - **The back door: `sim::Rig`** (`sim/rig.rs`): `sim.rig()` hands the harness all three
      to change as it likes (`him`, `people`, `vehicles`), for `app/commands.rs` (87), the
      features' own harness commands (`gang`, `prejudice`, `stealth`, `scramblers`,
      `farmyard`, `plant`, `jobs`' `job goto`: some dozens of places), `puppets.rs`,
      `carrying.rs`, `dev.rs`'s god mode, the start position from the page (`app.rs`), and
      the tests outside `sim/`. One word to look for; nothing in play goes through it.
    - **Order**, a commit each, the smallest consumers first: the ratchet; the readers that
      need nothing new (the files of one to eight places); the posing view (`render/`, the
      snapshot); the rig (`commands.rs`, `puppets`, `carrying`, `dev`); `pay`, `mend`,
      `played_as`, `nudge_him` with the features that need only those; `Mine` with `site`
      and the yard man, then a feature a commit upward by size; the seat verbs with `ride`,
      `driven`, `scramblers`; the fight last, by whoever has it. The step's time is taken
      after the first readers and after `Mine`.
  - **(j) as built** (2026-12-03, from main `d90f51d6`; a commit a slice; the full tests on the
    Studio after each: map 164, core 440 passed; no golden file, snapshot, baseline or save pin
    in any diff):

    | after | `Sim` fields | `Sim` methods (files) | outside writes (files) | direct uses of the three outside `sim/` (files) | score |
    |---|---|---|---|---|---|
    | the start (`d90f51d6`), and the ratchet (`ca370883`) | 45 | 162 (21) | 384 (67) | 1,049 (42) | 7.7 |
    | (j1) the small readers (`b09b9e23`) | 45 | 162 (21) | 384 (65) | 999 (34) | 7.7 |
    | (j2) strays, animals, plant, farmyard, site read by question (`8b0ab3bd`) | 45 | 162 (21) | 384 (65) | 897 (33) | 7.7 |
    | (j3) jobs, prejudice, ride, driven read by question (`00b291ba`) | 45 | 162 (21) | 384 (65) | 808 (33) | 7.7 |
    | (j4) gang, stealth, scramblers read by question (`5e9b984c`) | 45 | 162 (21) | 384 (65) | 691 (33) | 7.7 |
    | (j5) the posing view: `render/`, the snapshot (`873fb0e1`) | 45 | 163 (22) | 384 (63) | 620 (23) | 7.6 |
    | (j6) the rig: the harness's commands (`1c8b7329`) | 45 | 164 (23) | 335 (63) | 493 (18) | 7.7 |
    | (j7) `pay`, `mend`, `played_as`, `nudge_him`, the dumper's two (`c52ed152`) | 45 | 170 (25) | 326 (65) | 473 (16) | 7.7 |
    | (j8) `Mine`: the site, the yard man (`0e9741b6`) | 45 | 175 (26) | 321 (66) | 459 (14) | 7.7 |
    | (j9) prejudice's constable, panda car, shopkeeper (`3edf1de3`) | 45 | 176 (26) | 312 (66) | 436 (13) | 7.7 |
    | (j10) the jobs' garage and harness helpers (`b4c6d12c`) | 45 | 177 (26) | 304 (66) | 425 (12) | 7.7 |
    | (j11) the drive beside a driver (`383267af`) | 45 | 179 (26) | 295 (65) | 409 (11) | 7.7 |

    - **What the numbers do and do not say.** The score's count of `Sim`'s methods takes
      every `impl Sim` function, so each verb and each way in costs it one (162 to 179: at
      (j5) the one more took the score over a rounding, 7.7 to 7.6, and the writes that
      went at (j6) brought it back); `Known`'s questions, a trait, it does not count. Its
      count of outside writes does not see a write made through the rig (the 49 that went
      at (j6) are the harness's, still writes, behind one name). The count that holds the
      line is the ratchet's.
    - **Reads (j1 to j4)**: 358 places in 23 files changed by a script, a field read for
      the question that answers it at the same place (`s.player.x` to `s.him().x`,
      `!s.player.rag.is_none()` to `s.him().down`, `s.cars.iter()` to `s.cars().iter()`,
      `s.player_car().map(|i| &s.cars[i])` to `s.his_car()`), so the value read and the
      moment it is read are the same. Four places would not borrow (a question borrows the
      whole simulation, a field only itself) and stayed for the slice that changes what
      they are in. No question was added, as designed. Outside `sim/` and the story the
      questions are now asked at: `him()` 192 lines, `cars()` 45, `people()` 31,
      `his_car()` 14, `person(id)` 10, `car(id)` 5.
    - **The posing view (j5)**, `Sim::posing()`: 54 lines in `render/` (ten files),
      `app.rs`'s snapshot and HUD, and the animals' snapshot of how he is getting on.
      `app/photo.rs` did not go: the photo modes write the camera while they read a person
      or a vehicle, so it waits for (c5).
    - **The rig (j6, j9, j10)**, `Sim::rig()`: 62 lines: `app/commands.rs` 41,
      `puppets.rs` 5, `jobs.rs` 5 (`job goto`, `approach`, `board`), `app.rs` 4 (the start
      position), `dev.rs` 3, `prejudice.rs` 3 (`prej`'s stand), `carrying.rs` 1. In
      `puppets.rs` two pairs of lines changed places (a puppet's record is written before
      its performance is noted in the acting table; neither reads the other).
    - **The verbs as built** (`sim/verbs.rs` unless said), with the places that call each:

      | verb | callers |
      |---|---|
      | `pay(n)` | 7: jobs 4 (the stake, the pay twice, the yard), prejudice 2, `Cue::Pay` |
      | `mend()` | 3: prejudice's pasty, the warehouse's start, `HimCue::Mend` |
      | `played_as(look)` | 2: the Genie on, the Genie off |
      | `nudge_him(x, z)` | 2: out of a horse, out of a sheep |
      | `ride_in(car)` | 1: `driven::start` |
      | `alight(x, z)` | 2: `driven::end`, `HimCue::Alight` (the same six lines, word for word) |
      | `mend_car(id)` | 2: the yard's repair, the new wheel |
      | `tip_lever()`, `work_skips(dt)` (`sim/dumper.rs`) | 1 each: `plant.rs` |

      **Proposed and not built**: `crouch`, `stand_him`, `sit_him`/`set_him_down` (the
      ride's), `throw_him`, `guest`, `clear_cars`, the tow: each waits for its feature
      (`stealth`, `ride`, `scramblers`, `gang` and `jobs/run`, `farmyard`), below.
      `dev.rs`'s god mode went by the rig and not `mend()`: it holds his health at no less
      than whole, which is not the same if the harness has set it higher.
    - **`sim::Mine<T>` as built** (`sim/mine.rs`): `bring(record) -> Mine<T>` (1: the
      site, whose people have ids of its own and take none of the dice),
      `bring_person(kind, x, z) -> Mine<Human>` (3: the yard man, the constable, the
      shopkeeper), `take_on::<T>(id) -> Option<Mine<T>>` (3: the panda car, the vehicle a
      scene hands the ride, twice), `mine(m) -> Option<&mut T>` (15), `mine_in_town(m)`
      (3: the person with the walls, for `move_human`, where each feature took the person
      out of the list and put them back), `send_off(m)` (3). No `bring_car` yet: nobody
      converted brings a vehicle in. A handle is made in `sim/mine.rs` only (the field is
      private to it). **`take_on` is as strong as the caller is honest**: anything about
      can be taken on by id, so it is the word to look for in review, not a lock; `driven`
      takes its vehicle on again at each call by the mark it carries, having no state of
      its own to keep the handle in.
    - **The step's time** (`step_bench`, the Studio; slot `simcore-base` holds
      `d90f51d6`'s `core/` and `map/`, put there by hand). After (j9), three each turn
      about: before 538.8, 538.4, 537.9 us, after 538.8, 538.0, 539.9. After (j11): before
      537.7, 538.5, 537.7, after 537.7, 537.8, 538.5: best against best 0.0%, the checksum
      the same on all twelve (-53447.119). Another agent's work had the machine before
      both sets (the load average read 17 falling to 3 to 5 over each); the numbers did not
      move with it. A copy of `Him` for each `him()` costs nothing that shows: the
      questions are called on the simulation itself and compiled in place.
    - **The proof** (at `383267af`, against `d90f51d6`): the full tests after
      every commit (map 164, core 440; (j4)'s run was under way when a compile check of
      the next slice was sent over the same slot, so its pass is the next commit's too:
      checks have had a slot of their own, `simcore-chk`, since); the step's time, above;
      the WebGPU client builds; `animq` against the reference: every movement's score the
      same, none worse, none better, do no harm all pass; scenarios on that client, all ok
      with 0 errors, 908 of 908 checks: `smoke gang strays stealth boxing fair-fight eggs
      trap mount-trap moto-mount scramblers ride-along traffic-traps moor-ride ride-on
      humps warehouse` (7 of 7: its `fps > 50` limit held), the fifteen `job-*` and the
      twenty-one `story-*` (53 scenarios).
    - **Tried and put back**: `app/photo.rs` by the posing view (above); `animals.rs`'s
      one place left (`horse_roam` is handed the vehicles while the animals hold their own
      dice out of the simulation: a question borrows all of it).
  - **(j) the second part, as built** (2026-12-03, from main `fbaf98be`; the same rule: a
    commit a slice, the full tests on the Studio after each, map 164 and core 440 passed, no
    golden file, snapshot, baseline or save pin in any diff). **The three fields are not
    private yet**: `fight.rs` (177) and `render/animq.rs` (8) were another branch's (the
    fight mechanics F1, F3, F4, F5) and main did not have its merge at any time this part
    was worked (looked for after each slice, the last time after (j19): main was still
    `fbaf98be`), so they were not touched, and a field two files still name cannot be closed.
    Everything else is done: outside `sim/` nothing but those two files names the three, in
    code or in tests.

    | after | `Sim` fields | `Sim` methods (files) | outside writes (files) | direct uses of the three outside `sim/` (files) | score |
    |---|---|---|---|---|---|
    | the start (`fbaf98be`) | 45 | 179 (26) | 295 (65) | 409 (11) | 7.7 |
    | (j12) stealth: the guards and the van by `Mine`, `crouch`, `disarm`, `stand_him`, `face_him` (`cc5e91cd`) | 45 | 184 (26) | 275 (65) | 369 (10) | 7.7 |
    | (j13) `jobs/run.rs`: the job's vehicles and the fare by `Mine`, `clear_cars`, `make_room` (`77308542`) | 45 | 187 (26) | 265 (65) | 339 (9) | 7.7 |
    | (j14) the ride beside a driver: `sim/guest.rs` (`e5d47d93`) | 45 | 191 (27) | 255 (66) | 305 (8) | 7.7 |
    | (j15) the gang: motors and lookouts by `Mine`, `haul_him_out`, `clear_people` (`3f8b2f68`) | 45 | 193 (27) | 249 (66) | 266 (7) | 7.7 |
    | (j16) the scramblers: bikes by `Mine`, `sim/moto/thrown.rs` (`79cd0120`) | 45 | 196 (28) | 246 (67) | 219 (7) | 7.7 |
    | (j17) the farmyard's tow: `hitch`, `unhitch`, `tow` in `sim/trailer.rs` (`ee034962`) | 45 | 199 (29) | 245 (68) | 194 (5) | 7.7 |
    | (j18) animals, the photo modes, `car_mut` closed, the ratchet's false count (`59b58ec7`) | 45 | 199 (29) | 246 (68) | 185 (2) | 7.7 |
    | (j19) the tests outside `sim/` (`ed6d3977`); the ratchet stops at a write to a copy (`d716decd`) | 45 | 199 (29) | 246 (68) | 185 (2) | 7.7 |
    | (j20) `job board` by `Sim::stand` alone; this review; the rule in `CLAUDE.md` | 45 | 199 (29) | 246 (68) | 185 (2) | 7.7 |

    (The ratchet counts code that is not tests, so (j19) does not move it; before it the
    tests of 36 files named the fields at 710 places, after it at 52: `fight.rs` 48,
    `render/animq.rs` 4.)

    - **What was built, by slice.**
      - (j12) `stealth.rs`: `Guard::man` is a `Mine<Human>` (`bring_person`, `mine`,
        `mine_in_town` for the walk with the walls, `send_off_now` at the reset, which keeps
        the feature's own way: marked and out of the list in the same call). `Him` has six
        more of him (`vx`, `vz`, `crouch`, `swim`, `air`, `impact`). The store room and the
        `at` command are `stand_him(x, z, h)`, a verb of its own beside `HimCue::Teleport`
        because its effects are not the scene's (it leaves the brake of what he was in as
        it is and turns the camera his way). Two writes went that changed nothing (the
        van's `pristine` and `hb`, as `spawn_car` leaves them already).
      - (j13) `jobs/run.rs`: one function `ours(sim, id)` (`take_on` and `mine`) for every
        change to a vehicle of the job's; the fare by `bring_person`; the four `retain`s
        are `clear_cars(ids)` and `make_room(x, z, his_too)`.
      - (j14) `ride.rs` keeps the rules (when he may get up, when he is put down) and
        `sim/guest.rs` the workings of him and the seat: `sit_beside(i)`, `ask_down(car)`,
        `set_down(car)`, `reins_again(car)`.
      - (j15) `gang.rs`: `motors` holds `(Mine<Car>, u8)`, `Lookout::man` a `Mine<Human>`;
        hauling him out of a motor is `haul_him_out()`; the lads come of
        `fight::spawn_fighter`, which answers with a place in the list, and are taken on by
        id at two places (they become `Mine` at their making when `fight.rs` is done).
      - (j16) `scramblers.rs`: `Rider::bike` is a `Mine<Car>`; what a knock does to who is
        on a bike moved whole into `sim/moto/thrown.rs` (`take_knocks()`, `throw_him(i,
        knock)`, `unseat_rider(i, thrown) -> Option<Unseated>`): the feature decides who is
        hit and what the rider does next, the simulation what being thrown is.
      - (j17) `farmyard.rs`: the tow is three verbs beside the trailer's own mechanics
        (`sim/trailer.rs`): `hitch(t, r) -> Option<Tow>`, `unhitch(r)`, `tow(&Tow,
        weightless, dt) -> Towed` (`Gone`, `Over`, `On`); the farmyard keeps which is
        hitched to which and why.
      - (j18) `animals.rs` (its dice copied out for the horses' loop and put back, so that
        the vehicles are read by question), `app/photo.rs` (what a photo mode reads is
        copied before it writes the camera: it did not wait for (c5) after all),
        `strays.rs` (`bring_car`). `Sim::car_mut` has no caller outside `sim/` and is
        private. `tools/maint/direct.py` no longer counts the renderer's own `r.player`
        in `render/`.
      - (j19) the tests of 34 files, 658 places by a script: a read for the question
        (`him()`, `posing().him` for what `Him` has not, `people()`, `cars()`), a write for
        the rig, each at the same place; no assertion, number or name changed. **Three
        tuple assignments the script took for reads compiled as writes to a copy of him
        and were lost** (`(sim.heat.level, sim.him().dead) = (0, false)`): one test failed
        for it, two would have passed for the wrong reason. Put right by hand, and the
        ratchet now stops at any assignment to a field of `him()` anywhere, tests included.
        A copy that can be assigned to is the price of `Him` being a plain struct; the
        check is the guard.
    - **The interface, reviewed** (callers counted by a script over code that is not tests,
      outside `sim/`; `fight.rs` and `render/animq.rs` as they stand). Nothing listed has no
      caller.

      | part | what | callers outside `sim/` |
      |---|---|---|
      | `Known` (`sim/known.rs`): 40 questions | `him()` | 479 (the director's stage 43, the commands 40, stealth 39, scramblers 36, strays 32, `jobs/run` 30) |
      | | `cars()` 87, `people()` 37, `person(id)` 35, `car(id)` 34, `his_car()` 30, `mount()` 15 | |
      | | `world()` 33, `in_sight` 30, `shot()` 28, `parts()` 8 (one a feature, by its `of`), `progress()` 8, `props()` 5 | |
      | | `down_fade()` 3, `wanted()` 3, `fov_scale()` 2, `in_closed_to` 2, `closed_between_to` 2, `any_closed` 1, `shielded` 1 | the last two have one asker each (`story/director/sight.rs`, `ride_on.rs`): questions of the simulation's own state with no other way to it, so they stay |
      | `Posing` (`Sim::posing()`) | everything of everybody, read only | 68: `render/` 49 in 10 files, `app.rs` 17 (snapshot, HUD), `animals.rs` 1, `ride.rs` 1 |
      | verbs on him (`sim/verbs.rs`) | `pay(n)` 6, `mend()` 2, `crouch(on)` 3, `face_him(h)` 2, `stand_him(x, z, h)` 2, `played_as(look)` 2, `nudge_him(x, z)` 2, `alight(x, z)` 1 and `HimCue::Alight`, `ride_in(car)` 1, `disarm()` 1, `haul_him_out()` 1 | |
      | verbs on who is about | `clear_cars(ids)` 3 and `TownCue::CarsGone`, `clear_people(ids)` 1 and `TownCue::PeopleGone`, `make_room(x, z, his_too)` 2, `mend_car(id)` 2 | |
      | verbs beside their mechanics | `sim/guest.rs`: `sit_beside` 1, `ask_down` 2, `set_down` 2, `reins_again` 1. `sim/moto/thrown.rs`: `take_knocks` 1, `throw_him` 1, `unseat_rider` 1. `sim/trailer.rs`: `hitch` 3, `unhitch` 5, `tow` 1. `sim/dumper.rs`: `tip_lever` 1, `work_skips` 1 | one feature each: they are that feature's half of a mechanism, not general verbs |
      | `Mine<T>` (`sim/mine.rs`) | `bring_person` 8, `bring_car` 6, `bring(record)` 1 (the site), `take_on::<T>(id)` 7, `mine(m)` 34, `mine_in_town(m)` 4, `send_off(m)` 6, `send_off_now(&[m])` 1 | 10 files |
      | `Cue` (`sim/cue.rs`) | 25 variants and ten groups under them (`HimCue` 16, `TownCue` 11, `CarCue` 9, `CastCue` 7, `FightCue` 7, `JobCue` 7, `HorseCue` 4, `GangCue` 3, `DriverCue` 3, `PropCue` 2) | `cue(..)` 201 calls, all the story's but 9 (`app/systems.rs` 6, `ride_on.rs` 3); every variant is made outside and matched somewhere (the fight's, gang's, driver's, horse's and jobs' by their feature, through `Handed`) |
      | `Event` (`sim/systems.rs`) | 19 variants | `tell` 7 outside (`fight.rs` 6, `jobs/run.rs` 1) and 15 inside; every variant is told somewhere |
      | `Systems` | 13 lists and functions the shell hands the simulation | one maker, `app/systems.rs` |
      | `show(fx)` | what is seen and heard | 103 in 15 files |
      | `Rig` (`Sim::rig()`) | `him`, `people`, `vehicles`, to change | 65 lines in code: `app/commands.rs` 41, `jobs.rs` 3 (`job goto`, `approach`), `puppets.rs` 5 (the `act` command), `app.rs` 4 (the page's start position, a debug setting), `dev.rs` 4 (`dev god`, `dev heal`), `prejudice.rs` 3, `gang.rs` 2, `carrying.rs` 1, `farmyard.rs` 1, `scramblers.rs` 1 (each a harness command's arm); 2 in test helpers outside a test module (`render/people.rs`, `ride.rs`); 242 in tests |

      - **The rig's callers that are not the harness, a dev tool or a test: none.** Each of
        them was read: all are in a harness command, in `dev.rs`, or in the page's debug
        start. Two went (j20, below): `job board` set the brake of what he was in and
        emptied its seat by the rig on the line before `Sim::stand`, which does both first
        (67 to 65).
        `prejudice.rs`'s `prej` stands him by hand where `Sim::stand` is nearly the same;
        nearly (it does not park the street round him or clear the dead vehicles), so it
        stays as it is. The rig is still a write to anything by
        anybody who asks for it; what holds it is that the word is searched for in review.
      - **Shallow, by the rule (one field, one caller)**: `disarm()` (his rounds, the
        warehouse's start) and `ride_in(car)` (his seat, `driven::start`). Both stay for
        now and both have a fold waiting: `disarm` belongs with the fight's `fists` and
        `has_gun`, set in the same three lines of `stealth.rs` (one verb of the fight's,
        "bare hands only", when `fight.rs` is done); `ride_in` with `alight` would be one
        thing if `driven` moved its seat-keeping into the simulation as the ride did
        (`sim/guest.rs`), which is the truthful shape and a slice of its own. One field and
        more than one caller, and they stay because the word says what the caller means and
        the field does not: `pay`, `mend`, `crouch`, `face_him`, `played_as`, `nudge_him`.
        There is no setter-per-field behind these: his position, speed, health below whole,
        his fall and his getting on have no verb, and a feature that wants one of those
        must say what it is doing.
      - **Deep, and worth their names**: `stand_him`, `make_room`, the guest's four, the
        thrown three, the tow's three, `Mine` (eight functions over two lists, the dice,
        the ids, the walls and when a thing may be forgotten).
      - **Still open beside the interface** (not the three fields, so the ratchet does not
        see them; each is a way to an index or a record that the fields' closing leaves
        standing): `Sim::stand` 34 callers (the harness's and features' `place`),
        `spawn_car` 7 and `spawn_human` 8 outside (`fight.rs` 5; the rest harness), which
        answer with an id or a place in the list and no handle; `car_index` 11 and
        `player_car` 13, places in the list, of use only to what can index it (after the
        fields close: the rig's callers and `sim/`'s own verbs taking `i`: `sit_beside`,
        `throw_him`, `unseat_rider`). The last want ids in the next pass.
    - **`take_on` is not a lock, and writes through the rig are still writes**: said above
      and still so. `take_on` has seven callers: `driven` 2 and `jobs/run` 2 (a vehicle
      known by a mark it carries, taken on again at each call), `gang` 2 (the lads, until
      the fight hands them over as `Mine`), `prejudice` 1 (the panda car).
    - **The step's time** (`step_bench`, the Studio, three each, turn about, the checksum
      -53447.119 on every run). At (j18) against `d90f51d6`: with the load falling from 7
      to 4, before 573.7, 569.9, 547.8 us, after 579.7, 576.3, 575.9; again with it at 3.5,
      after 550.6, 574.3, 569.2, before 541.1, 573.7, 572.3: best against best +1.8%, the
      pairs +1.7%, +0.1%, -0.5%. At the end (`a98fc522` against main `fbaf98be`, its `core/`
      and `map/` put in `simcore-base` by hand), a first set with the Studio busy with
      other agents' work (load 11): before 575.8, 552.8, 571.8, after 572.3, 572.3, 573.1
      (best against best +3.5%, on one low run of the base; the pairs -0.6%, +3.5%, +0.2%;
      the means +1.0%). A second set at once after, five each, with the load at 5: after
      571.2, 565.5, 571.0, 577.4, 561.8, before 571.3, 559.7, 576.9, 574.9, 564.6: best
      against best +0.4%, the means 569.4 and 569.5. Inside 3%, and inside the machine's
      own spread that evening (552 to 577 on the same sources); a quiet-machine run is the
      author's to ask for if the first set's one pair matters.
    - **The proof** (at `d716decd`, against main `fbaf98be`): the full tests after every
      commit; `sh tools/maint/run_all.sh` exit 0 at each; the WebGPU client builds; `animq`
      against `animq/baselines/reference.json`, all 46 movements: every measured number the
      same (23,167 numbers compared one by one; what differs is the build's name and date,
      the run's seconds, and the two limits of one do-no-harm band, which are made from
      whichever build is compared against), do no harm all pass. Scenarios on that client, 54 of them:
      `smoke gang strays stealth boxing fair-fight fight-feel eggs trap mount-trap
      moto-mount scramblers ride-along traffic-traps moor-ride ride-on humps warehouse`,
      the fifteen `job-*` and the twenty-one `story-*`: 53 ok, 0 errors in any, 924 of 925
      checks; the one is `warehouse`'s `fps > 50` (45 that time, 47 on a second run, 53 and
      54 mean; the Studio was building for other agents at both, load 5 to 15: the limit
      is the one that is allowed to fail under load, and it held at the end of the first
      part on a quieter machine. Not shown to be the load and nothing else: worth one run
      of `warehouse` on a quiet machine). The fifteen `job-*` were run again on a client
      built after (j20), which changes a command they use: all ok, 179 of 179.
    - **Tried and put back**: nothing in this part. Not tried, on purpose: `fight.rs`,
      `core/src/boxing/`, `render/animq.rs`, `compare.rs`, `harness/animq/`.
  - **(j) the fight: the design** (2026-12-03, on main `88e4e729`, which has the fight
    mechanics F1, F3, F4, F5; written before the code). `fight.rs` named the three at 177
    places. Not converted line by line: sorted first by what a fight is doing there.
    - **What it reads** (131): where he is and how he faces (`x`, `z`, `heading`: 70), whether
      he can fight at all (in something, down, dead, getting on: 13), his purse (1), what is
      in his hand for the HUD (1); everybody about, looked through for who is after him, who
      is near, who is in the lens (15), and one man by his place in the list (33: his id 17,
      where he is and how he faces 8, his kind 2, whether he is down 3, the record 3); the
      police's cars (1). Every one is a question `Known` has (`him()`, `people()`, `cars()`,
      `person(id)`): **no new question**. A man found by his place in the list is still read
      there (`people()[i]`: the place is found by a question in the same breath and not
      kept); what changes him goes by his id.
    - **What it changes, of a man who is not its own** (anybody about can be hit: a
      passer-by, a constable, another feature's man), three things and no more:

      | the fight means | it wrote | verb (`sim/struck.rs`, beside `knock_human`) | callers |
      |---|---|---|---|
      | he is carried along by the blow, a shove, his own step in | `kx`, `kz` added to (the man 1, him 2) | `shove(Whom, vx, vz)` | 3: a blow on a man, a blow on him, his step in behind a punch |
      | he is put on the floor | `kx`, `kz`, `vy` set, `knock_human`/`knock_player`, the fall's script into his ragdoll (the man 6 places, him 6) | `floor(Whom, Floored { way, secs, fell, clear })` | 2: `knock_down`, `player_down` |
      | he has had enough and runs | `panic`, `threat` | `bolt(id, from)` | 1: a coward or a bystander hit clean |

      `Whom` is `Him` or `Man(id)`: a blow has somebody who takes it, and the body's
      workings are the same for either, so the verbs are one each and not a pair. The fight
      keeps what is the fight's (who is hit, how hard, which fall, how long down, what is a
      crime, who is counted over, the dice: `secs` is drawn before the verb is called, as
      now, and the verb draws from the effects' dice inside `knock_human` as now); the
      simulation keeps what a body does (the 2.2 m/s backwards and 0.35 up, the ragdoll,
      where the script goes). Stagger, turn and hold are not verbs: a stagger is the
      fighter's own state (`boxing::Fighter`), and the man the step hands the fight to move
      (`Fighting::moves(s, h, dt)`) is handed over as a record for that call, which is the
      simulation's doing and names no field of it.
    - **What it changes of him besides**: his purse twice (`pay`, there already); in a
      story's fair fight he is stood at his mark in the ring (`x`, `z`, `y`, `heading`, his
      fall ended: 5 writes) which no verb does bit for bit (`stand_him` has him out of a
      vehicle, turns the camera and makes the town; `alight` stills him): `on_his_mark(x, z,
      h)`, one caller, kept narrow on purpose. The rest are the harness's (`box venue`,
      `weapon`: the rig; `box ped` turns him: `face_him`, there already).
    - **Its own, by `Mine<Human>`**: the men it brings in (`spawn_fighter` answers with the
      handle: gang's two `take_on`s go; the fair fight's man and referee; the onlookers it
      sends for) and the men handed to it, who are taken on where they are handed over and
      nowhere else: a scene's man made an opponent or put in a ring (`make_hostile`,
      `bout_with`: "a man the story hands over" is what `take_on` was made for) and a
      passer-by drawn in to watch, who carries the fight's `Stay` until it gives his own
      back. `take_on`: gang 2 fewer, the fight 3 more.
    - **"Bare hands only"**: `fight::bare_hands(sim)` is the warehouse's three lines
      (`fists`, `has_gun`, his rounds); `Sim::disarm` stays as its half in the simulation
      (his rounds are the player's record), with that one caller.
    - **Left as it is**: `Event::ManDown(i)` tells a place in the list (what is left, 3); the
      camera and the town's walls (`cam` 10 places, `world` 9) are (c5).
  - **(c5) `cam` and `world`: the design** (built since: "(j) the third part and (c5), as
    built", below). Counted the same way (outside
    `sim/`, not tests): `cam` 167 places in 34 files, `world` 101 in 29.
    - `world` is nearly all reads (`cells` 31, `collide_circle` 12, `inside_solid` 8,
      `los_blocked` 6, `ray_boxes` 4 ...), and `Known::world()` answers them already (33
      callers): those go by a script as (j1) to (j4) did. The writes are `ensure` (10: a
      feature or a command making the town where it is about to put something) and
      `new_geo`/`dropped` (5: the client taking what was built). `ensure` wants one verb,
      `make_town_at(x, z)`, which `stand`, `stand_him` and `HimCue::Teleport` already do
      inside; the client's take belongs on the posing view's side, as a drain the shell
      calls. Then `world` is `pub(in crate::sim)`.
    - `cam` is two things that share a struct. **What the camera is** (read: `pos` 47,
      `target` 28, `yaw` 11): `Known::shot()` answers it for the story (28 callers); the
      renderer and the features read it for culling and for "which way is he looking"
      (stealth's throw, the photo modes). **Who has the camera** (written: `yaw =` 27,
      `pos =` 13, `target =` 13, `fov`, `pitch`, `shake`): the follow camera in `sim/`,
      the director's shots, the photo modes, a command. Today each writes the fields and
      the last writer in the frame wins, which is behaviour (the order is the frame's).
      The design that keeps it: one verb for the common case, `look_along(yaw)` (the 27
      `yaw =`: a teleport or a command pointing the follow camera, no claim made), and a
      held shot, `Shot { pos, target, fov }`, given for a frame by whoever has the camera
      (`sim.frame(shot)`: the director and `app/photo.rs`), applied where the fields are
      written now so that the order does not move. No claim or priority scheme unless two
      holders are ever found in one frame: none was seen. `app/photo.rs` then has no need
      of the fields. Not forced into this part: 268 places, and every one of them is on
      screen, so it wants its own run of the scenarios' pictures, not only their checks.
  - **(j) the third part and (c5), as built** (2026-12-03, from main `88e4e729`; the same
    rule: a commit a slice, the full tests on the Studio for each, map 168 and core 459
    passed, no golden file, snapshot, baseline or save pin in any diff). **The three fields
    are private. So are `world` and `cam`.**

    | after | `Sim` fields (private) | `Sim` methods (files) | outside writes (files) | direct uses of the three outside `sim/` (files) | score |
    |---|---|---|---|---|---|
    | the start (`88e4e729`) | 45 (9) | 199 (29) | 246 (68) | 185 (2) | 7.7 |
    | (j21) the fight: `sim/struck.rs`, its men by `Mine`, `bare_hands` (`52fba990`) | 45 (9) | 203 (30) | 220 (69) | 8 (1) | 7.7 |
    | (j22) the movement probe by the posing view (`c3927583`) | 45 (9) | 203 (30) | 220 (69) | none | 7.7 |
    | (j23) `humans`, `cars`, `player` private; `direct.py` a check (`143de6ab`) | 45 (12) | 203 (30) | 220 (69) | none: the compiler's | 7.7 |
    | (c5a) `world` private: `make_town_at`, `take_tiles`, `tether_box` (`fd0c1646`) | 45 (13) | 206 (30) | 220 (67) | | 7.7 |
    | (c5b) `cam` private: `looks()`, `look_along`, `tilt`, `shake`, `frame` (`153614f8`) | 45 (14) | 211 (30) | 166 (60) | | 7.7 |

    (The score's count of methods takes every `impl Sim` function, so each verb costs it
    one, as before; its count of outside writes fell by 80 in this part, 54 of them the
    camera's. The tests of `fight.rs` and `render/animq.rs` named the three at 52 places:
    none now.)

    - **What was built, by slice.**
      - (j21) the fight, as designed above. `sim/struck.rs`: `shove(Whom, vx, vz)`,
        `floor(Whom, Floored)`, `bolt(id, from)`; `on_his_mark(x, z, h)` in `sim/verbs.rs`.
        `spawn_fighter` answers with a `Mine<Human>` (gang's two `take_on`s went);
        `make_hostile` answers with the handle of the man it took on; `Bout::referee` and
        `Watcher::man` are handles. `fight::bare_hands(sim)` is the warehouse's three lines.
        `Boxing::in_hand` went: the HUD asks the fight whether it is his fists and reads the
        gun from the posing view itself (one function fewer, and the fight no longer reads
        his rounds). The harness's commands (`box venue`, `box foe`, `box clear`, `weapon`)
        by the rig. A fair fight's referee in a test of the key strip is a handle had of a
        simulation made for it: a handle cannot be made up, which is the point of it.
        The dice: `floor` is called where `knock_human`/`knock_player` were, after the
        fight has drawn how long he stays down, so the fight's stream and the effects'
        stream are drawn from in the order they were.
      - (j22) `render/animq.rs`: the probe reads by `posing()` (it is the harness's and reads
        everything, as the posing does) and his vehicle by `his_car()`; it writes nothing, so
        no rig. Its tests by `him()`, `people()`.
      - (j23) the three lose `pub(crate)` in `sim.rs`. `tools/maint/direct.py` is a check and
        no ratchet (`direct.txt` is gone): it stops the run if `sim.rs` declares one of the
        three with a `pub`, if the old pattern is found outside `sim/` at all, or at a write
        to a copy.
      - (c5a) `world`, as designed: 78 places in 21 files of code and 39 in tests. Reads by
        `Known::world()` (a script; one place lost an `&` to it and the compiler said so).
        `make_town_at(x, z)` for the six `ensure` and `absorb_fresh_cells` pairs outside
        (and nine in tests), which `stand`, `stand_him`, `HimCue::Teleport` and `Cue::Ground`
        now call too; `absorb_fresh_cells` is private. `take_tiles() -> Tiles { made,
        dropped }` (`sim/posing.rs`) hands the renderer what was built and dropped, once
        (both lists taken at the top of `Render::sync_cells`, where the first was: nothing
        between the two takes touched the simulation). **One thing the design had not
        seen**: `animals.rs` wrote a tile's colliders (a tethered horse's box comes and goes
        with the horse): `tether_box(tile, x, z, there)`, the same body moved. The rig has
        `town` for two tests (a wall put up; a tile made and not let in), compiled for
        tests only.
      - (c5b) `cam`, as designed, with what the design left to be settled: 120 places in 30
        files of code and 57 in tests. **What the camera is**: `Known::shot()` (there
        already) and a second question, `looks() -> Looks { yaw, pitch, shake }`, the way
        he looks, for the 15 places that read the follow camera's own heading (the
        renderer turning his head, stealth's throw, the snapshot, the fight easing it).
        **Who has it**: `look_along(yaw)` (26 callers), `tilt(pitch)` (3), `shake(k)` (1
        outside; the simulation's own are as they were), and the held shot, `frame(Shot)`
        (14: the shell's frame, the ten photo modes, the puppets' camera, the fight's hold
        on the pair), written where the fields were written, so the last to say in a frame
        still has it. `Shot::aimed(pos, target)` is the same lens somewhere else. The shell's
        frame makes one shot (play's lens on the picture as it stands, or the scene's shot
        whole) and gives it once, where it wrote the lens and then perhaps all three. The
        fight's camera reads `looks()` and `shot()` and gives back `look_along`, `tilt` and
        `frame` with the same arithmetic (`a += b` written `a + b`). Two tests of the
        follow camera's framing read how far behind him it sits and its lift: a question
        for tests only (`follow_room()`), not two more fields of `Looks`.
        **A write to a copy, again**: the script turned a test's `sim.cam.pos.x += 50.0`
        into `sim.shot().pos.x += 50.0`, which compiles and moves nothing; the test failed
        and said so. `direct.py`'s check now stops at an assignment to anything of
        `shot()` or `looks()` as well as `him()`.
    - **The step's time** (`step_bench`, the Studio, `153614f8` against main `88e4e729`,
      its sources put in `simcore-base` by hand; five each, turn about, the checksum
      -53447.119 on every run). With the load at 1.5 to 5: after 532.0, 532.3, 532.9,
      532.0 us, before 530.8, 534.4, 530.4, 529.9: the pairs +0.2%, -0.4%, +0.5%, +0.4%,
      best against best +0.4%. The fifth pair was taken as another agent's build began
      (load past 10): after 624.3, before 546.6, which measures that build. Two pairs
      more at once after, with the load at 18 to 33: before 562.6, 561.9, after 571.9,
      565.2 (+1.7%, +0.6%). Inside 3% on every pair but the one taken across the start of
      somebody else's build.
    - **The proof** (at `153614f8`, against main `88e4e729`): the full tests after every
      commit (map 168, core 459); `sh tools/maint/run_all.sh` exit 0 at each; the WebGPU
      client builds.
      - `animq`, every raw number, against what `88e4e729`'s own build gives on the same
        machine (`reference.json` has 46 movements and was taken before the fight came
        in; the build has 50, so the base was run for itself first): all 50 movements,
        25,757 numbers compared one by one, none differs. `--batch combat` with the three
        rules on: 4,670 numbers, none differs. With them off (`--query
        "buffer=0&aim=0&react=0"`): 4,681 numbers, none differs from the base, and none
        from `animq/baselines/fight.json`. Do no harm: all pass, in all three.
      - Scenarios on that client, 54 of them: `smoke gang strays stealth boxing fair-fight
        eggs trap mount-trap moto-mount scramblers ride-along traffic-traps moor-ride
        ride-on humps country-lanes warehouse`, the fifteen `job-*` and the twenty-one
        `story-*`: 53 ok, 0 errors in any, 908 of 909 checks. `fight-feel` six times: six
        passes, 17 of 17 each. The one check is one of `warehouse`'s two `fps > 50` (47),
        the limit that is allowed to fail under load, with other agents building on the
        Studio all evening. Run again, seven times more, six of them turn about with the
        base's build (the two checks, and the load as each began): after one passed and 43 (3.8),
        60/59 (13), 60/45 (4.8), 56/50 (5.4), 47/48 (30), 50/50 (9), 56/60 (4.3); before
        50/43 (16), 56/53 (8), 53/59 (5), 50/52 (17), 55/55 (6), 57/58 (5). After: passed
        2 of 8; before: 5 of 7 with the first run. Both builds fail it, the base's at
        load 16 and 17 only, this one at 4 to 5 as well as passing there (the last, 56
        and 60): the means of the runs are the same (51 to 57 fps each), the step is the
        same to half a percent and the movement probe's numbers are the same to the
        digit, so nothing measured tells the builds apart, **but it is not shown to be
        the load and nothing else: it wants one run of `warehouse` on a quiet machine**,
        as it did at the end of the second part. `stealth`'s `fps > 50` passed both
        times it was run (59, and again).
      - **The camera's pictures** (asked for after each `cam` commit; there is one). The
        same 55 scenarios run on the base's build, and every shot's and state's snapshot
        compared field by field: all 55 have the same checks passing but `warehouse`'s
        frame rate; of 6,349 values of the camera and of where he is (`cam`, `cam_yaw`,
        `cam_pitch`, `x`, `y`, `z`, `heading`) 5,532 are the same to the digit, and of all
        409,956 snapshot fields 398,606 (97.2%). The scenarios run in real time, so two
        runs of one build differ too: eleven of them run twice on the base's build have
        1,478 of 1,939 camera and place values the same, and 97.2% of all fields: the same
        share. Where the camera differs between the builds he differs with it, by
        centimetres (`boxing`'s first shot: the camera 2 cm, his heading 0.01), as
        between two runs of the base. Sixteen of the 55 have no camera or place value
        different at all (`country-lanes`' 26 shots, `story-04`'s 41, `job-labour`,
        `story-12` both). The movement probe is the exact measure, and it reads the
        camera's hand-back and the fight's camera in its numbers: those are the 25,757
        with none different.
    - **Tried and put back**: nothing. Two things the scripts got wrong were caught
      before a commit: an `&` lost from `&sim.world.cells` (the compiler), and a test's
      write to a copy of `shot()` (the test; `direct.py` stops at it now). (j22) was
      tested together with (j23)'s change in the tree, and its message says so.
    - `Parts` is as it was: it can go for a feature when nothing is told to it or asked
      of it in the middle of a step (then the feature holds its state, as `eggs.rs`
      does); for `record`, `prejudice`, `strays`, `stealth`, `gang`, `fight`, `animals`
      and `jobs` that is not so, and it stays.
    - **The interface at the end** (callers counted by a script over code that is not
      tests, outside `sim/`, at `153614f8`). Nothing listed has no caller.

      | part | what | callers outside `sim/` |
      |---|---|---|
      | `Known` (`sim/known.rs`): 41 questions | `him()` | 563 (`fight.rs` 84, the director's stage 43, the commands 40, stealth 39, scramblers 36, strays 32) |
      | | `people()` 90 (`fight.rs` 55), `cars()` 88, `person(id)` 36, `his_car()` 31, `car(id)` 30, `mount()` 15 | |
      | | `shot()` 87, `world()` 85, `in_sight` 30, `looks()` 15, `parts()` 8, `progress()` 8, `props()` 5 | `shot()` and `world()` are what `cam` and `world` were read for |
      | | `down_fade()` 3, `wanted()` 3, `in_closed_to` 2, `closed_between_to` 2, `fov_scale()` 1, `any_closed` 1, `shielded` 1 | one or two askers each: the simulation's own state with no other way to it |
      | `Posing` (`Sim::posing()`) | everything of everybody, read only | 69: `render/` 50 in 10 files (the movement probe one of them), `app.rs` 17 (snapshot, HUD), `animals.rs` 1, `ride.rs` 1 |
      | | `take_tiles()` | 1: the renderer, each frame |
      | verbs on him (`sim/verbs.rs`) | `pay(n)` 8, `crouch(on)` 3, `face_him(h)` 3, `mend()` 2, `stand_him(x, z, h)` 2, `played_as(look)` 2, `nudge_him(x, z)` 2, `on_his_mark(x, z, h)` 1, `alight(x, z)` 1 and `HimCue::Alight`, `ride_in(car)` 1, `disarm()` 1, `haul_him_out()` 1 | |
      | verbs on who is about and on the town | `make_town_at(x, z)` 6, `clear_cars(ids)` 3 and `TownCue::CarsGone`, `clear_people(ids)` 2 and `TownCue::PeopleGone`, `make_room(x, z, his_too)` 2, `mend_car(id)` 2, `tether_box(tile, x, z, there)` 1 | |
      | a blow (`sim/struck.rs`) | `shove(Whom, vx, vz)` 3, `floor(Whom, Floored)` 2, `bolt(id, from)` 1 | the fight's only |
      | the camera (`sim/camera.rs`) | `look_along(yaw)` 26 in 12 files, `frame(Shot)` 14, `tilt(pitch)` 3, `shake(k)` 1 | |
      | verbs beside their mechanics | `sim/guest.rs`: `sit_beside` 1, `ask_down` 2, `set_down` 2, `reins_again` 1. `sim/moto/thrown.rs`: `take_knocks` 1, `throw_him` 1, `unseat_rider` 1. `sim/trailer.rs`: `hitch` 3, `unhitch` 5, `tow` 1. `sim/dumper.rs`: `tip_lever` 1, `work_skips` 1 | one feature each: that feature's half of a mechanism |
      | `Mine<T>` (`sim/mine.rs`) | `mine(m)` 45, `bring_person` 13, `take_on::<T>(id)` 8, `bring_car` 6, `send_off(m)` 6, `mine_in_town(m)` 4, `bring(record)` 1, `send_off_now(&[m])` 1 | 11 files |
      | `Cue` (`sim/cue.rs`) | 25 variants and ten groups under them | `cue(..)` 195 calls, all the story's but 9 |
      | `Event` (`sim/systems.rs`) | 19 variants | `tell` 7 outside (`fight.rs` 6, `jobs/run.rs` 1) |
      | `Systems` | 13 lists and functions the shell hands the simulation | one maker, `app/systems.rs` |
      | `show(fx)` | what is seen and heard | 103 in 15 files |
      | `Rig` (`Sim::rig()`) | `him`, `people`, `vehicles` to change (and `town`, in tests) | 73 lines in code: `app/commands.rs` 41, `fight.rs` 7 (its harness commands), `puppets.rs` 5, `app.rs` 4, `dev.rs` 4, `jobs.rs` 3, `prejudice.rs` 3, `gang.rs` 2, `carrying.rs`, `farmyard.rs`, `ride.rs`, `scramblers.rs` 1 each: every one in a harness command, a dev tool, the page's debug start or a test helper |

      - **Shallow, by the rule (one field or one caller), and why each stands.**
        - `disarm()`: folded as asked. The fight's verb is `fight::bare_hands(sim)` (his
          fists, no gun in the fight's state, his rounds gone), which the warehouse calls;
          `disarm` is the simulation's half of it, its one caller the fight, and it cannot
          go further in: his rounds are the simulation's and the fight is not.
        - `bolt(id, from)`, one caller: a man who runs from a blow is the simulation's
          panic and threat (two fields and the crowd's rule for them), not the fight's. It
          has the shape of `scare`, which is by place and for everybody near; one man by id
          is another thing. It stays.
        - `on_his_mark(x, z, h)`, one caller: he is put on his mark for a bout, on the
          footing there, his fall ended. Nearly `stand_him`, and not it: `stand_him` empties
          his seat, ends his getting on, turns the camera and makes the town, and a bout
          that did so would not be the bout the fight's baselines pin. It stays.
        - `tether_box`, one caller: the town's colliders are the simulation's, the horse
          is the animals'. It is the one write a feature makes to the map, and a verb is
          the honest size of it.
        - `shake(k)`, one caller outside (a blow landing); the simulation's own shakes
          are five. It stays for the fight.
        - `take_tiles()`, one caller: there is one renderer.
        - `ride_in(car)` and `alight(x, z)`, one caller each, both `driven.rs`: **not
          folded, and still the one honestly shallow pair.** The fold is `driven`'s
          seat-keeping moved beside the mechanics as the ride's was (`sim/guest.rs`): the
          simulation would seat him at `start` and set him down at `end` itself, and both
          verbs would go. That moves the heart of a file that the `ride-along` and story
          scenarios pin, and `driven` holds its vehicle by `take_on` at each call (below), which the
          same slice should end. Named follow-up, not done here: a slice of its own.
      - **Still open beside the interface**, each a named follow-up with its count (none is
        a way to the five private fields; each is a way to a place in a list or to a
        mechanism with no handle):
        - `Sim::stand(x, z, h)` 34 callers in 13 files (the harness's and features'
          "put him here": the commands 8, `jobs.rs` 6, scramblers 5). It is deep (the town
          made, his seat emptied and its brake on, the street parked, the wrecks cleared,
          the camera turned to face him) and the callers mean what it does: it is a verb
          already, in `sim.rs` and not `sim/verbs.rs`. Follow-up: move it beside
          `stand_him`, which is the same first seven lines with the camera the other way
          round and without the brake, the parking and the clearing, and make the two one
          body with what differs said: no caller changes.
        - `spawn_car` 7 (scramblers 3, the commands 2, `jobs/run` 1, stealth 1) and
          `spawn_human` 3 (the commands 2, `carrying` 1): answer with a place in the list
          or an id and no handle. The features' five should be `bring_car`/`bring_person`
          (they keep what they bring); the commands' four are the harness's and could go
          by the rig. `fight.rs`'s five `spawn_human` went in (j21).
        - `car_index(id)` 11 and `player_car()` 11: places in the list, now of use only
          to index `rig().vehicles` (the commands) or to hand to a verb that takes `i`
          (`sit_beside`, `throw_him`, `unseat_rider`). Follow-up: those three take an id;
          then both are `pub(in crate::sim)` but for the rig's callers, which can ask
          `his_car()` for the id.
        - `Event::ManDown(i)` carries a place in the list (the fight tells it, the
          simulation hears it): an id, with the above.
        - `knock_human` 1 (scramblers) and `knock_player` 1 (a command), `move_human` 7,
          `steer_clear` 3, `scare` 2, `snd` 3, `crime` 8: mechanisms the features call as
          they are. They take ids or places and write through the simulation; they were
          never the fields' problem. `move_human(i, ..)` and `steer_clear(i, ..)` take a
          place in the list (`fight.rs`, `prejudice.rs`, `site.rs`, `stealth.rs`): ids,
          with the above.
        - Visibility: of `impl Sim`'s 211 functions, about 131 can be seen from outside
          `sim/` and 106 are called from code there; the other 25 are `pub(crate)` or
          `pub` with no caller in code outside: eight have a test there (`hurt_human`,
          `hurt_car`, `hurt_player`, `explode_car`, three questions of closed roads,
          `follow_room`), seventeen have nothing (`ahead`, `bench_seat`, `bus_manage`,
          `camera_hand_back`, `crowd_manage`, `give_way` ...; counted by name, so one
          handed over as a function and never called by name outside would be among
          them). Follow-up: `pub(in crate::sim)` for the seventeen, one commit, the
          compiler says which.
    - **`take_on` is not a lock**: eight callers now. `fight.rs` 3 (a man the street or a
      scene hands the fight: `make_hostile`, `bout_with`, a watcher drawn from the
      crowd), `driven` 2 and `jobs/run` 2 (a vehicle known by a mark it carries, taken on
      again at each call), `prejudice` 1 (the panda car). Gang's two went: the fight hands
      the lads over as `Mine`.
  - **What `Sim` is now** (at the end of the route, `153614f8`).
    - **45 fields, 14 private**: `systems`, `world`, `player`, `cars`, `humans`, `cam`,
      `fx`, `next_id` and six timers and marks. The other 31 are `pub(crate)`: the dice (`rngs`),
      the clock (`time`, `hour`), `parts` (the features' state kept with the world),
      `asked`, `progress`, `props`, `heat`, `crowd`, `view`, and smaller things. They are
      what the 166 outside writes of the score are to (the tool counts `sim/`'s files
      but seven as outside, so some of the 166 are the simulation's own), and they are
      mostly plain state with one meaning each, not lists of records with invariants
      between them.
    - **211 functions in `impl Sim` over 30 files**, about 131 visible outside `sim/`.
      Outside `sim/` nobody can name a person, a vehicle, him, the map or the camera:
      **the compiler holds it**, and `tools/maint/direct.py` stops the run if `sim.rs`
      opens one of the three again, or anything assigns to a copy. To read: a question of
      `Known` (the story has only these, through `Cued`), or `posing()` for the renderer
      and the snapshot. To change: a verb in the caller's terms, a `Cue`, or a record
      held by `Mine<T>`. To do anything at all: `rig()`, which is a word, searched for in
      review, and found only in harness commands, dev tools and tests.
    - **What it is not yet**: a small interface. 106 functions called from outside is a
      wide one; the route made it explicit and closed the state behind it, and did not
      make it few. The verbs are in the callers' terms and most have one feature for a
      caller, which is the shape of a simulation with twenty features and not a fault of
      the verbs; `him()` has 563 readers because everything in the game is about him.
  - **What the route achieved, in the score's own numbers** (M26 to M34, `run_all.sh` at
    the start of M26 and now):

    | | at the start | now |
    |---|---|---|
    | the dependency knot | 30 modules in one cycle | none: the simulation is in no cycle, and names no feature |
    | `Sim`'s fields | 62, all open | 45, 14 private (people, vehicles, him, the map, the camera among them) |
    | `impl Sim` functions | 373 | 211 |
    | writes to `Sim`'s fields from outside | 936 | 166 |
    | direct uses of `humans`, `cars`, `player` outside `sim/` | 1,049 places (when first counted, at (j)) | none, by the compiler |
    | `cam` and `world` outside `sim/` | 268 places (167 in 34 files, 101 in 29) | none, by the compiler |
    | score | 6.76 | 7.7 |

    The god object is not gone: `Sim` is still one struct that holds the town, and still
    has 211 functions. What is gone is what made it one in the bad sense: every feature
    writing its records, the simulation calling every feature by name, and every module in
    one cycle with it. **The god-object route (steps 1 to 4, M26 to M34) is finished** by
    its own measure: handed its systems, no knot, the core's interface built and its five
    structures closed. The follow-ups above are narrowing, not route.
  - **What a later person should do next**, in the order of value for the effort:
    1. Ids at the edge (above): `sit_beside`, `throw_him`, `unseat_rider`, `move_human`,
       `steer_clear`, `Event::ManDown` take ids; `car_index` and `player_car` go inside;
       `spawn_car`/`spawn_human` behind `bring_*` or the rig. About 45 places.
    2. `driven`'s seat-keeping into `sim/` (ends `ride_in`, `alight` and two `take_on`s).
    3. The seventeen functions nobody outside calls: `pub(in crate::sim)`.
    4. `stand` beside `stand_him`.
    5. **A crate split, simulation below story and features: possible now, and not
       cheap.** What allows it: the simulation is in no cycle; it names no feature in
       code that is not tests but two (`sim/crowd.rs` uses `matchday`, and `sim/cue.rs`
       names `boxing::Style` in two cues); the story reaches it only through `Cued` and
       `Known`; the features through the interface above. What it would take:
       - below the simulation with it, or in a crate under both: `gesture` (9 uses; it
         names `face` and `varder`), `compare` (8, no dependencies), `ragdoll` (clean:
         the map only), `boxing` (data and its tuning; clean but for `ragdoll`), and
         `matchday` turned round (the crowd handed its fixture through `Systems`, as
         everything else is);
       - `Sim::new`'s test-only use of `app::systems::ALL` (`sim.rs`), `sim/pops.rs`'s
         two tests that name `animals`, and `sim/parking/tests.rs`'s use of
         `render::car_frame`: tests that would move up, or the helper down;
       - every `pub(crate)` of the interface becomes `pub`: about 131 functions and 31
         fields at once visible to anything that depends on the crate. That is the real
         cost: `pub(crate)` is what makes `rig()` and the open fields tolerable today,
         and a crate line would want the 31 fields behind questions first (the dice,
         `parts`, `asked`, `time` are the bulk: `parts` and `asked` are typed maps already
         and could keep one generic way in each);
       - `Rig` behind a feature of the crate (`testkit`, as the map's helpers are), so
         that a build of the game without the harness cannot name it.
       What it would buy: the compiler holding "the story and the features cannot reach
       inside the simulation" in place of a script and a review habit, and builds that
       do not recompile the simulation for a change to a feature. Worth doing after 1 to
       3, when the interface is narrower, and not before: a split now would publish the
       wide one.
  - **For the author to decide**: (1) whether `bus` folded into `sim/` is right, or it
    should be a system of its own; (2) `ride-along` scores 93 in the retaken reference
    where M34/MR13 wrote 80: not looked into here; (3) `sim/pops.rs`'s two tests of the
    horses name `animals::of` (test code, which the graph does not count): they could move
    beside the animals with the pops' helpers made visible to them; (4) `animals` asks
    `jobs::of(sim).gry_chored()` by name (a feature asking a feature, no cycle): it could
    be a question of `Known` if a third asker appears.

**Recommended first batch** (all ∥, separate files, about two days):

- M21 (told goldens), M24 (story effects and tests), M27 (plan files), M29 (tools) and M30
  (registries);
- M22 as soon as the mobile layout lands.

**Then:** M25 and M23 (one at a time: both touch feet and heights), M28 alongside. M26(a) now as a
rule, M26(b) when decided. M31 whenever the Studio is idle.
(M25, M26(a) and M26(b) done 2026-12-02.)

**For the author to decide:**

1. **The sim/feature/story knot (M26b):** decided and done 2026-12-02 (option A, cues from the
   director): `story` is out of the knot. What is left of it is the features in `STEPS`, and
   the story's read view of `Sim` before a crate split (M26's entry).
2. **Should the goldens pin counts of scene nodes at all?** M21 isolates them. Dropping them
   leaves the `gfx` contract tests and the playthrough to judge scene growth.
3. **Keep runtime texture generation beside the baked KTX2 (M32)?**
4. **A rule for parallel-agent days:** new feature state outside `Sim`; one task file per task;
   golden channels named in the same commit as the field. This could go in CLAUDE.md.

## How the numbers were made

- `sh tools/maint/run_all.sh` on `0cf9068`, and on `f3c13cd` in a scratch worktree
  (`REPO=<worktree> sh run_all.sh` with a copy of the fixed tools), so both scores use the same
  tools.
- `python3 -B tools/metrics/growth.py f3c13cd HEAD`, `merges.py f3c13cd HEAD` and `layers.py`
  (fixed list, run on both commits' `modgraph.json`).
- Real conflicts: a scratch script running `git merge-tree --write-tree --name-only` on both
  parents of every merge in `f3c13cd..HEAD`, then `git show <tree>:<file>` for the hunks.
  Hub files and told channels per merge: a scratch script diffing each first-parent merge
  against its first parent. Both are proposed for `tools/metrics/` in M29.
- Golden churn: `git log --no-merges f3c13cd..HEAD -- core/src/app/golden` (17), `-p` on
  `shell_town.told` for the fields per commit, `-G'0x[0-9a-f]{8,16}'` on the tile and texture
  tests (5, 1), `-i -E --grep='re-?bless'` (22 of 44).
- Times: `CAG_SLOT=maint harness/remote.sh sh '...'`, the core part of `studio_times.sh`
  (clean test build, run, one line in `sim.rs`, one in `town.rs`). The Studio's `uptime` was
  7.46 at the start, 8.50 after the build and 14.93 after the test run, with the playthrough
  batch (`playthrough.mjs --batch gpu-2026-11-27 --clock --perf`) running. Treat the times as
  ±30%.

---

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
