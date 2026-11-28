# Performance: the report (2026-11-27)

What was measured, and the options, behind [the performance plan](README.md) and its tasks.

## How it was measured

All on the Mac Studio (M2 Ultra, Playwright's Chromium, headless, frame rate uncapped, 1280×720)
in slot `perf`, from `main` at `abef785`. Other agents were building and testing in other slots
throughout: the load average is given with each run (16–70 on 24 cores). Load moves the steady
frame by a few ms and adds some 33–50 ms frames; it does not make 400 ms frames, which repeat at
the same places run after run, with any build, profiled or not.

Tools (committed with this file):

- `harness/gpu/drive.mjs` (new) drives a fixed route "on rails" at a set speed (`cartp lane` before
  every frame), records every presented frame (from one `getCurrentTexture` to the next), what was
  asked of the GPU in it (pipelines made, buffers made, bytes written) and, with `--profile` over a
  build with symbols, what the main thread did in the slow frames, each of the worst ten on its own.
  The page now takes `&step=real` so the harness steps the game by the wall clock as in play
  (`executor-wasm/main.js`; the default stays fixed-step). `harness/gpu/trace-page.js` is its
  in-page recorder; `harness/gpu/profile.mjs` the profile analysis it shares with `gpuprobe.mjs`
  (moved out of it, with stages for tile generation, the far map, mesh upload, pipelines, the
  snapshot and the page's own JS, and two stage patterns that matched system parameter types
  fixed).
- `harness/gpu/gpuprobe.mjs` now also stands at `the-green`, `gas-works-dusk`, `gas-works-night`,
  `police-chase`, `cut-scene` and `garth-road-moto`, and its spot steps may hold a key.
- Symbols build (for `--profile`): `CARGO_PROFILE_RELEASE_STRIP=false wasm-pack build --no-opt
  --target web --release --out-dir target/prof-pkg` in `webgpu/` (wasm-opt drops the names; this
  is the same code without wasm-opt, 59.7 MB). Its runs paced worse than the shipped build's (p50
  25 ms against 11 ms on the same drive, the main thread's own time close), so frame rates below
  come from the shipped build and the profiled build is only used to say where time goes.

Runs (data in `harness/out/gpu/drive/` and `harness/out/gpu/data/`, not committed):

    CAG_SLOT=perf harness/remote.sh sh 'cd harness && node gpu/drive.mjs --route garth --kmh 120 --laps 2 --tag garth-120-shipped'
    CAG_SLOT=perf harness/remote.sh sh 'cd harness && node gpu/drive.mjs --route centre --kmh 120 --profile --pkg ../webgpu/target/prof-pkg'
    CAG_SLOT=perf harness/remote.sh sh 'cd harness && node gpu/gpuprobe.mjs --repeat 2 --secs 3 --tag perf-1127'

Routes: `garth` (Garth Road from Whinney Lane to the bypass and back, 2.4 km a lap), `centre` (High
Street and Staithe Bank, west to east and back, 2 km), `south` (Garth Road, the bypass and South
Road out into the country and back, 7.6 km), `west` (High Street onto Moor Road), `moto` (the
scrambler with the throttle held, own physics: it ran into something at (-67, 37) after 190 m, so
it is no speed test as it stands).

**What the harness cannot see.** `gpuprobe.mjs` and `drive.mjs` launch Chromium with the frame
rate limit and vsync off (`--disable-frame-rate-limit --disable-gpu-vsync`) and can read GPU
timestamps. Today that was not enough: frames were still paced near 60 fps (or alternated ~8 and
~28 ms while the main thread's work was the same), apparently by Chrome's GPU process and
compositor on a GPU the other slots' browsers were using too (the GP report on 11-25 saw 85–230
fps at the same spots). So the frame rate below hides headroom; the main thread's time per frame
(`wasm`, `busy`, the profile) and the GPU's busy time are the reliable numbers, and a vsync'd
60 Hz browser shows the same hitches as missed frames. The GPU's own
time per pass is unreliable on a shared machine (GP17: passes overlap), so GPU costs come from
turning features off (`--toggles`, A/B/A) and from the frame when the CPU is idle. Pipeline
compiles in Chrome's GPU process would not show in the main thread's profile, but the recorder
counts every pipeline made, and there are two in a whole drive.

## 1. Stutter at speed (the headline)

At 120 km/h on the Studio:

| Route | Load | Frames | p50 ms | p99 ms | Worst ms | 1% low fps | > 50 ms | > 100 ms | Time in frames > 33 ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| garth ×2 (150 s, shipped) | 51–69 | 8,130 | 10.8 | 53 | 438 | 8.0 | 90 | 18 | 12% |
| centre (58 s, shipped) | 15–30 | 2,775 | 10.7 | 91 | 529 | 3.4 | 44 | 24 | 23% |
| garth ×2 (profiled build) | 27–69 | 7,060 | 25.6 | 61 | 405 | 7.4 | 95 | 20 | 17% |
| centre (60 s, profiled) | 50–64 | 2,549 | 16.6 | 112 | 484 | 3.2 | 50 | 29 | 28% |
| south (230 s, profiled) | 18–50 | 11,405 | 24.3 | 50 | 449 | 9.1 | 113 | 24 | 9% |
| garth, `--quality low` (profiled) | 26–35 | 3,705 | 25.2 | 61 | 397 | 7.6 | 49 | 12 | 13% |
| garth, fixed step (profiled) | 26–50 | 3,475 | 26.3 | 52 | 413 | 8.3 | 35 | 8 | 15% |
| standing still on Garth Road (profiled) | 28–44 | 807 | 31 | 36 | 37 | 27.7 | 0 | 0 | – |

The frame-time picture (`out/gpu/drive/garth-120-shipped.svg`) is a band between ~8 and ~30 ms
with a spike of 350–440 ms every 320 m and a fringe of 40–110 ms spikes every 80 m. The band is
not the game: the main thread's time in the frame is the same (7.6–7.9 ms) in the 8 ms and the
28 ms frames, which alternate; the rest is waiting outside the page (Chrome's GPU process and
compositor on a GPU shared with the other slots' browsers). The p50 column is therefore a poor
measure today; the main thread's own time and the spikes are good ones.

### The causes, separated

**(c) The far map is rebuilt whole every 320 m: 350–480 ms frames.** Every frame over 200 ms on
every route (12/12 on Garth Road, 17/17 out south, 18/18 in the centre) is within a few metres of
a line x or z = −240 + 320k: where the player crosses into another `FAR_TILE` (4 cells of 80 m)
and `render/far.rs` `Far::sync` rebuilds the whole distant map, 48 × 48 cells (3.8 km square):
it works out every cell's low-detail ground again (`far_ground_graph`, which asks
`roads::ground::land` for heights of tiles that are not loaded: four `Ground::exact` evaluations a
point), appends every cell's buildings, woods and lamps into five meshes, and the client uploads
them: 35–56 MB written to the GPU in that one frame. The first crossing also grew Bevy's mesh slab:
a 448 MB vertex buffer created and the old one copied into it (Bevy's slab allocator grows by 1.5×
up to 512 MB). The worst ten frames of `garth-120-prof`, each attributed on its own:

| Frame | Where | `far_ground_graph` | of which `land`/`exact_dry_as` | `world.ensure` (same frame) | Bevy extract | Bevy mesh upload | Uploaded |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 426 ms | (−83, 86) | 207 ms | 171 ms | 65 ms | 29 ms | 23 ms | 43.6 MB |
| 371 ms | (−81, −241), first crossing | 206 | 120 | 26 | 23 | 19 | 39.1 MB + 448 MB buffer |
| 358 ms | (−182, 398) | 210 | 105 | 20 | 27 | 22 | 42.8 MB |
| 346 ms | (−85, −236) | 206 | 118 | 27 | 26 | 20 | 39.1 MB |
| 339 ms | (−78, 79) | 216 | 112 | – | 20 | 17 | 34.9 MB |
| 107 ms | (−82, −76), a cell edge | – | – | 62 (`build_plot` 56) | 11 | 6 | 8.8 MB |
| 103 ms | (−92, −312), a cell edge | – | – | 60 (`build_plot` 48) | 12 | 8 | 11.1 MB |

So about 60% of a far-map rebuild is working out the low-detail ground of 2,304 cells again
(`far_ground_graph`, ~210 ms, most of it in ground heights for tiles that are not loaded), which
the far map could keep from the last rebuild: only 192 cells are new at a crossing.

The High Street runs along z = −560, exactly on a far-tile line, and wanders a few metres either
side of it: driving the town centre rebuilds the far map every few seconds (18 frames over 200 ms
in 60 s; 1% low 3 fps). That is the single worst place in the game to drive, and the one a player
drives most.

**(a) New tiles are built on the main thread: 40–110 ms frames every 80 m.** `World::ensure`
builds up to two tiles a simulation step (two steps a frame at 60 fps, so up to four tiles in a
frame), nearest first, as a new row of nine comes into the 9 × 9 square round him. In the slow
frames (> 33 ms and twice the median) `world.ensure` is 38–46 ms a frame on average (`gen_tile`:
the ground's heights `land`/`exact_dry_as`, `plots::build_plot`, `terrain::ground_cover`,
`allot::allotments` on the Rec), plus 3 ms placing the new tiles' parked cars and props
(`absorb_fresh_cells`); the worst tile frames on Garth Road are 94–107 ms, ~60 ms of it `gen_tile`
(`plots::build_plot` 40–56 ms where the estate's plots are). Two thirds of the 33–200 ms frames on Garth Road are within 10 m of a cell
edge (a quarter of the road is). After the new tiles land, the far map's near trees and hedges are
rebuilt too (`Far::sync`'s `stale` pass, 17 × 17 cells), on the first frame with no tile change.

**(b) Uploads and entities: a few ms, no pipeline compiles.** Each new tile becomes Bevy entities,
meshes and material instances (`mirror.rs`); in slow frames Bevy's mesh allocator is 10–14 ms and
extraction 13–16 ms (against 1 and 4 ms in plain frames). Two render pipelines were made in a
whole 150 s drive, both in the first seconds of the first lap, and none on the second lap or with
`--quality low`: **pipeline compiles are not a cause**. Steady state there are ~13 buffers created
and ~0.5 MB written to the GPU every frame even standing still (Bevy's per-frame uniform and
instance buffers), 30 MB/s while driving.

**(d) Garbage and the snapshot JSON: no.** The garbage collector is 0.02–0.09 ms a frame and the
JS heap holds at 14–15 MB. The snapshot JSON is built every frame only under the harness's
fixed step (0.2–0.3 ms: a harness cost, not a player's); in play it is four times a second, and
the page's own JS (HUD, minimap, `JSON.parse`) is 0.13–0.3 ms a frame.

**(e) Catching up after a long frame: a little, not a spiral.** The simulation sub-steps a long
frame (at most 4 steps; Bevy clamps a frame's time to 0.25 s), and since the tile budget is per
step, a slow frame lets up to eight tiles be built in the next, so one hitch can echo into a
second. With the harness's fixed step (no catch-up) the same drive has as many 400 ms frames
and as many 33–200 ms frames per second; the echo is small next to the causes above.

**Draw distance itself** is not what stutters: the far map's 3.8 km square is cheap to draw once
built (it is a handful of draws), and `--quality low` (fewer lights, no reflections, no grass)
leaves every hitch where it was. Distance costs at the moment it is rebuilt, which is what the
tasks below change.

### What this means on the MacBook Air

The hitches are main-thread CPU work. The Air's M2 performance cores are the same design and clock
(3.5 GHz) as the Ultra's, and Chrome runs the game on one thread, so the same work takes about as
long, or longer once the fanless Air has been warm for a few minutes (allow 10–30%); the 35–56 MB
uploads and the 448 MB slab growth go through 100 GB/s of memory shared with everything else (the
Studio has 800 GB/s), and a 16 GB machine running Chrome feels a 0.5 GB allocation. On top of it,
the Air's steady frame is GPU-bound (`gpu.md`: 13–37 ms at 720p, its GPU 5–9× slower than the
Studio's: 8–10 GPU cores against 60–76), so it has no headroom to hide even a 40 ms tile frame.
Expect, at 120 km/h on Garth Road on the Air (an estimate from these ratios; PF5 measures it): a 30–45 fps base, a ~0.4–0.6 s freeze every ~10 s
and a 50–100 ms hitch every 2–3 s; in the town centre, a freeze every few seconds. That is what
the author saw.

## 2. The steady frame: where time goes

At the heavy spots (`gpuprobe --repeat 2`, shipped, load 9–25; `wasm` is the main thread's time in
the game's frame callback, `GPU busy` the GPU's own time per frame):

| Spot | wasm ms | GPU busy ms | Draws | Triangles | Buffers MB | Textures MB | People / cars / nodes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| centre-street | 3.1 | 3.2 | 1,508 | 5.2 M | 653 | 625 | 73 / 136 / 6,297 |
| centre-aerial | 4.3 | 4.4 | 2,359 | 7.9 M | 526 | 625 | 96 / 141 / 7,749 |
| wide-aerial | 3.7 | 3.9 | 2,249 | 4.8 M | 593 | 626 | 42 / 77 / 4,142 |
| fair-crowd | 3.9 | 4.1 | 2,438 | 11.8 M | 681 | 643 | 83 / 45 / 7,368 |
| the-green | 3.3 | 3.4 | 1,555 | 3.4 M | 1,428 | 658 | 43 / 80 / 3,868 |
| police-chase | 3.9 | 3.0 | 1,717 | 5.6 M | 1,147 | 666 | 90 / 273 / 8,014 |
| garth-road-moto | 3.4 | 3.0 | 1,606 | 3.0 M | 1,280 | 685 | 30 / 82 / 3,015 |
| farm-hedges | 3.0 | 3.3 | 1,082 | 2.5 M | 681 | 644 | 33 / 25 / 3,575 |
| gas-works-dusk | 2.8 | 3.0 | 1,146 | 2.5 M | 1,043 | 665 | 20 / 88 / 2,519 |
| gas-works-night | 2.6 | 3.7 | 689 | 1.8 M | 981 | 599 | 37 / 90 / 4,047 |
| estate-night | 2.9 | 3.9 | 997 | 2.7 M | 757 | 581 | 25 / 105 / 2,874 |
| high-street-night | 2.9 | 4.0 | 1,102 | 2.7 M | 977 | 586 | 30 / 251 / 3,740 |
| harbour-dusk | 2.6 | 3.3 | 666 | 1.8 M | 733 | 644 | 38 / 41 / 3,382 |
| cut-scene (01 "Out") | 1.3 | 3.5 | 244 | 1.1 M | 851 | 660 | 1 / 1 / 642 |

Every spot measured 53–59 fps: the uncapped browser paced itself near 60 today (see the band
above), so the frame rate hides headroom, as the author suspected. The `wasm` column is low
against the profile (which puts 5–10 ms of main-thread work in a frame at these spots: the game
2–4 ms, Bevy's extraction 2–6 ms, encoding 1–4 ms) and against GP's 6.8 ms at `centre-street` on
11-25, so today's probe misses part of the frame (the paced runs seem to split Bevy's work across
callbacks); take the profile's figures. With the GPU at 3–4.5 ms, the Studio has headroom to about
100–150 fps everywhere, as GP measured. The places the author named
(the gas works at dusk at ~45 fps in `photo-mats`, Garth Road at 32–35 in `moto-ride`, `escape`'s
flakes) are not slow to draw on the Studio (3 ms of GPU, and no more main-thread work than the town
centre); a
scenario's `fps` averages over its shots, its teleports (which build every tile at once) and the
pacing above, and `moto-ride` crosses tiles. PF6 re-takes them on a quiet machine with
`drive.mjs`'s per-frame record before anyone optimises for those numbers. Buffer memory climbs
where the player has moved (the slab keeps what was freed: 1.0–1.4 GB at the Green, the chase and
the moto spot, which came after long moves).

Where the main thread's frame goes while driving (profiled build, plain frames of `garth-120`; the
stages overlap):

| Stage | ms a frame |
| --- | --- |
| Game core (`App::frame`: simulation 1.1, posing 0.4) | 1.7 |
| Bevy extract to the render world | 4.0 |
| Bevy prepare / batch (mesh upload 1.1) | 1.3 |
| Bevy render graph (encoding) | 2.2 |
| wgpu, JS glue, native WebGPU calls | 1.6 + 1.7 + 0.5 |
| Page JS (HUD, minimap) | 0.2 |

As `gpu.md` found, the frame on the Studio is Bevy's render world on one thread (~2 µs a draw),
not the game: the simulation and posing are 1–3 ms even at the fair. In the town centre the
simulation's biggest parts are collision queries (`World::collide_circle_at` 0.5–0.7 ms, `blocked`,
`near_cells`), `step_cars` 0.9 ms and `ped_update` 0.8 ms. On the Air the steady frame is the GPU's
(bloom, the opaque pass and the post chain at full resolution; `gpu.md`'s MacBook Air columns).

## 3. Memory, start-up and size

- **GPU memory at the heavy spots: 0.5–1.4 GB of buffers plus 0.58–0.69 GB of textures**
  (today's probe, `mem.bufMB` and `mem.texMB`; 0.6–1.3 GB and 0.37–0.44 GB on 11-25). Every vertex is 48 bytes (position, normal, uv, tangent, all
  f32; `mirror.rs` `convert`) with u32 indices; the far map's five big meshes are rebuilt whole
  and the slab grows to fit both copies. On a 16 GB Air that is a tenth of the machine for one tab.
- **Download**: wasm 31.6 MB (8.5 MB gzip −9), KTX2 textures 75 MB, meshes 21.4 MB, PNG 1.4 MB.
  Code by crate (from the symbols build, before wasm-opt): `bevy_ecs` 8.3 MB (generic system and
  query code), `chore_map` 2.5, Rust `core` 2.1, `bevy_pbr` 1.3, `chore_core` 1.25, `bevy_render`
  1.15, reflection and serialisation (`erased_serde`, `bevy_reflect`, `ron`) 2.3, `wgsl_parse`
  0.6; data 4.2 MB.
- **Start-up** (`node load.mjs --runs 3`, local, nothing cached, load 6–10): ready in 10.2 s, of
  which the client's own loading is 7.0 s: **generated textures 3.8–3.9 s**, building the world
  1.6 s, atlases 0.47 s, maps 0.27 s, unpacking meshes 0.2 s; the rest is the download (179 MB
  over a local server: wasm 31.6 MB, KTX2 75 MB, meshes 22.5 MB, the takes and page) and compiling
  the wasm. `gpu.md` (GP5) had ready at 5.9 s and textures at 428 MB at `centre-street` on 11-25;
  today it is 10.2 s and 625 MB (more shipped and generated surfaces since, and a busier machine).
  The procedural textures (`map/src/tex.rs`, RGBA8, made on the main thread at start) are the
  biggest single start-up cost and, with the render targets, most of the texture memory: GP5 put
  the shipped textures at ~105 MB of the 428.

## 4. The build and test loop (developer performance)

Measured: a release client build in a fresh slot seeded from another slot's `target/` (an APFS
clone, `cp -cR`) took 98 s under load 7–14; the symbols build 241 s under load 30–60 (its changed
profile rebuilt every crate). `iterate` builds are ~14 s (README). The core tests take ~78 s.
Today (`node hw.mjs test` in slot `perf`, load 7–18): compiling the tests 33 s (after a small
change), running them 77 s: the two binaries run at once and `chore_map`'s takes 66 s, `chore_core`'s
76 s. Neither is bound by the number of tests: the wall time is the longest single tests (with
`RUSTC_BOOTSTRAP=1 <test binary> -Z unstable-options --format json --report-time`, all running at
once, so each is slower than alone):

| Test | s |
| --- | --- |
| `chore_map` `roads::tests_height::the_ground_drawn_is_the_ground_stood_on_over_the_whole_map` | 66 |
| `chore_core` `render::tests::a_cell_generated_twice_is_identical` | 65 |
| `chore_core` `jobs::tests::targets_are_clear_of_buildings` | 64 |
| `chore_core` `app::tests::story_05s_fight_ends_however_the_frames_fall` | 45 |
| `chore_map` `town::horse_tree_tests::horses_stand_clear_of_trees` | 39 |
| `chore_core` `story::director::tests::the_story_cameras_have_their_peoples_heads_in_the_picture` | 36 |
| `chore_core` `sim::pops::tests::nothing_pops_in_near_the_camera_across_the_tiles` | 33 |

The `chore_core` tests add up to 1,131 s of thread time (241 s for `chore_map`) over 24 cores, so
the floor with perfect sharing is ~55 s for both; the three 64–66 s tests are the critical path,
and each walks many tiles (building them is what they spend their time on, so PF8 and PF9 make
them quicker too).

---

## Options, with the trade-offs

### Hitches at speed

| Fix | Expected gain | How estimated | Effort | Trade-offs |
| --- | --- | --- | --- | --- |
| Far map: hysteresis on the tile it is centred on (re-centre only 1 tile past the line) | High Street: 18 → ~1–2 rebuilds a minute | the rebuilds are all at the line; with a 320 m dead band the car must cross 2 lines | hours | none visible: the 3.8 km square is off-centre by up to 400 m; core test of `Far` tile choice |
| Far map: cache each far cell's ground (today rebuilt for all 2,304 cells at every rebuild) | ~−200 ms of each 350–430 ms rebuild (to ~150 ms) | `far_ground_graph` 205–216 ms in each of the worst five frames | hours | memory: the ground of 2,300 cells kept (a few MB of vertices); far map unchanged |
| Far map in chunks: 8×8-cell meshes per layer, built one a frame as they come into the square and dropped as they leave | the 350–480 ms frame becomes ~6 chunks over 6 frames of ~5–10 ms each; uploads 40 MB → ~5 MB a chunk | a rebuild is 2,304 cells; a tile crossing adds 4×48 = 192 cells, 3 chunks | 1–2 days | more draws: ~36 chunks × 5 layers = 180 (today 9), half culled, ~+0.2 ms CPU on the Studio; more code in `far.rs`; the far map can lag a chunk behind for a few frames (it is 1.9 km away: invisible) |
| Mesh slab sized up front (`MeshAllocatorSettings`: bigger `min_slab_size`, big meshes as their own buffers via `large_threshold`) | removes the 448 MB buffer creation and copy | Bevy's 1.5× growth to 512 MB seen in the trace | hours | memory reserved up front; must be measured on the Air |
| Tiles: at most one tile a frame (not two a step), nearest first, ahead of his heading first | the 40–110 ms tile frames become ~10–30 ms | `gen_tile` ~45 ms in frames that built 2–4 tiles | hours | a row of 9 tiles takes 9 frames (0.15 s) instead of 3: at 33 m/s that is 5 m, and tiles are made 240 m+ out, so no pop-in; changes when tiles arrive under the harness, so the told golden (`cells`, `parked`) moves: re-bless, explained in the commit |
| Tiles in stages: split `gen_tile` into steps (ground lattice, plots, dressing, meshes) each a frame | worst tile frame under ~8 ms | the profile's split of `gen_tile` | 2–3 days | more state in `World`; the tile golden must still hash the finished tile (it would); a deterministic work budget, never a time budget (a time budget makes the told stream depend on the machine) |
| A height cache for the far ground (`land` on unloaded tiles: 4 × `exact` a point), e.g. the 4 m lattice per far cell kept once computed | most of `exact_dry_as` in both tile and far-map work | `land`/`exact_dry_as` ~30 ms of a slow frame | 1 day | memory (a 4 m lattice of a 3.8 km square is ~0.9 M floats, 3.6 MB); the same heights, so no golden moves |
| Tiles in a Web Worker (a second wasm instance builds `Cell` + `Parts`, sent back as bytes) | all of `gen_tile` off the main thread | — | 1–2 weeks | a second copy of the map and `chore_map` in memory (~50–100 MB), serialising `Parts`, arrival timing no longer deterministic, so the harness and tests keep the synchronous path and do not exercise the worker; with `SharedArrayBuffer` the page needs cross-origin isolation (COOP/COEP headers from wherever the game is hosted). GP15 is the same bet for the simulation |
| Shorter far map on weaker machines (`FAR_R` 24 → 16 at `quality=low`) | rebuild work × 0.44 | cells ∝ FAR_R² | hours | the moor and the sea fade nearer (1.3 km); horizon visibly emptier; only worth it if chunking is not done |

Pop-in versus hitching: every fix above keeps the distances the player sees (tiles at 240–400 m,
the far map to 1.9 km) and spreads the work over more frames. The cost of spreading is latency
(a far chunk or a tile a few frames late), which at those distances is invisible; the danger is
only for teleports and cut-scene cuts, which keep building everything at once (`ensure(…, 10_000)`,
and they already cover it with a cut).

### The steady frame (rendering)

- **Quality ladder.** (Built as PF11, with the tufts kept and no start-up probe: see there.) Today `quality=low|high`. Add a middle and make the low lower, chosen once
  from a 3-second probe at start (or by hand in the menu): *high* as now; *medium*: SSAO off,
  shadows to 120 m with 3 cascades, bloom with fewer mips, lights 40, grass density ½;
  *low*: also render at 0.75 of the CSS size with CAS (`?mpix=`), shadows 2 cascades to 80 m,
  no grass tufts, `FAR_R` 16, TAA kept (it hides the lower resolution). Gain on the Air: from
  `gpu.md`'s toggles and its 4K/720p scaling, *medium* ~25–35% off a GPU-bound frame and *low*
  ~50%. Trade-off: the look the author signed off is *high*; *low* must still read as the game
  (the night sodium pools, the fret).
- **GP8 (fewer drawn things)** stays the main CPU lever on the Studio: ~2 µs and ~1 JS call a draw.
- **Shadows**: GP3 done; a 3-cascade *medium* is the next step (~0.5–1 ms CPU at `centre-street`).
- **Mesh format**: snorm normals and tangents, u16 indices where a mesh has under 65,536 vertices
  (48 → 24 bytes a vertex): halves the vertex memory and every upload; the far map and tiles
  rebuild faster; no visual change if the tangent sign is kept. Touches `mirror.rs` `convert` and
  the custom shaders that read the attributes (PF10).

### The simulation

- Collision queries are a third of the simulation in town (`collide_circle_at` and the
  `near_cells` iterator chain): a per-tile grid of colliders (they are already per cell; a 10 m
  bucket grid inside the cell) would cut ~0.4 ms. Deterministic; goldens unchanged.
- Far things at a lower rate: cars and people beyond ~150 m stepped every second or fourth step.
  Saves maybe 0.3–0.6 ms in the centre; changes the told stream (re-bless) and risks behaviour
  at the edge of the rate change (a car that should have stopped). Low priority while the
  simulation is under 2 ms.
- `absorb_fresh_cells` checks every parked spot against every car (`cars.iter().any`): fine at 130
  cars, quadratic if traffic grows.

### The JS bridge

Not a cost in play (HUD JSON at 20 Hz, snapshot at 4 Hz, 0.2 ms of page JS). Under the harness the
snapshot is built every frame (0.2–0.3 ms), which only inflates harness frame times; leave it (the
harness's `until` needs it). The real bridge cost is wgpu's one JS call per WebGPU call (JS glue
1.3–1.9 ms a frame): it falls with draws (GP8).

### Load and size

- Bake the procedural textures (PF16): −3.5 s of the 7 s the client spends loading, and ~−200 MB
  of texture memory once block-compressed; costs download size and a bake step.
- Serve the wasm and meshes compressed (brotli: the wasm is 8.5 MB at gzip −9, less at brotli 11)
  from wherever the game is hosted, with `application/wasm` so it compiles while it downloads.
  Host config, not code.
- Try `wasm-opt -O3` and `-Os` against the present `-O2` with `load.mjs` and `gpuprobe` (the
  Cargo.toml comment measured `-O2` against none only). An afternoon; risk nil.
- Reflection and serialisation (`erased_serde`, `bevy_reflect`, `ron`: 2.3 MB of code) come in
  with Bevy's asset and scene plumbing; whether a feature can drop them is worth an hour.
- Textures for the far districts could load after the game starts (60 MB of KTX2 today all up
  front); a deep change for ~1–2 s of start-up.

### The build and test loop

- **Shard the three longest tests** (each over a list of tiles or places: split the list into
  four tests run in parallel): test wall time 77 s → ~45 s (the next longest, 45 s, becomes the
  path). Same coverage; four functions where there was one, named by the share they take.
- **Faster tiles make faster tests**: PF8's height cache and PF2-style caching speed the tests that
  build the whole map.
- **Release build time** (68–110 s): wasm-opt over a 34 MB module, the `codegen-units = 1` compile
  of `chore_core` and `chore_client`, and wasm-bindgen. Measure the split with `cargo build
  --timings` before changing anything; candidates are `codegen-units = 4` for `chore_map` only
  (its code runs at load and in tiles, PF9 makes that less sensitive) and running wasm-opt only
  for builds that will be timed or shipped (`hw.mjs build --fast`?). Every one trades frame time
  or start-up for build time, so each needs a `gpuprobe` and `load.mjs` before and after.
- **`iterate` builds** (~14 s) already exist for looking; nothing to gain there cheaply.
