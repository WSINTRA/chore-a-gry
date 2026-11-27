# Performance: stutter at speed, the frame budget, memory, load and the build loop

What the game costs and what to do about it, measured on 2026-11-27, with tasks numbered PF (they
do not clash with `gpu.md`'s GP or `webgpu.md`'s G). Read `gpu.md` first: its quick wins (GP2–GP6,
GP18) are in, and its medium and long-term tasks (GP8, GP15, GP16) overlap with some here, which
say so.

## Decisions (2026-11-27)

- The target on the MacBook Air is a **steady** frame rate with no hitch over 50 ms, not peak fps.
- The `low` preset keeps the grass tufts.
- The game always starts on `high`.
- The host is a Linode 2 GB Debian Nginx VPS (may change).
- Told-golden re-blesses are OK when intended.

**Why now.** In a smoke test on the MacBook Air, driving fast dropped frames and stuttered. That is
the headline below, and it is not mainly the draw distance: it is the main thread building the
map in big lumps as he drives, the worst a third of a second long every 320 m.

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

---

## Tasks

Each task: the run that shows the problem, how to tell it is fixed, the files, the size (agent
hours), what it waits on, the trade-off. Measure before and after with `drive.mjs` on the same day
under the same load (repeat a run taken over load 20). Lanes: tasks in different lanes touch
different files and can run in parallel; tasks in one lane go in order.

- Lane F (far map): `core/src/render/far.rs`, `map/src/town/far.rs`
- Lane T (tiles): `map/src/world.rs`, `map/src/town/graph.rs` and its builders, `core/src/sim.rs` (`absorb_fresh_cells`, `step`), `core/src/app.rs` (`App::frame` only)
- Lane G (ground heights): `map/src/roads/ground.rs`
- Lane M (client meshes): `webgpu/src/mirror.rs`, `webgpu/src/lib.rs`
- Lane Q (quality): `webgpu/src/sky.rs`, `webgpu/src/screen.rs`, `webgpu/src/lib.rs` `Quality`, `executor-wasm/main.js`
- Lane H (harness, page): `harness/`, `executor-wasm/main.js` (not with Q's page work)
- Lane D (developer loop): `webgpu/Cargo.toml`, the slow tests' files (`map/src/roads/tests_height.rs`, `core/src/render.rs`, `core/src/jobs.rs`: their test modules only)

### Quick wins (hours each)

- [x] **PF1 Far map: re-centre with a dead band.** The High Street lies on the far-tile line
  z = −560 and the far map is rebuilt every time a car's lane crosses it. Run:
  `drive.mjs --route centre --kmh 120` (today 18 frames over 200 ms in 60 s, 1% low 3 fps). Code:
  `core/src/render/far.rs` `Far::sync` (keep the tile until the player is a whole tile past its
  edge, or centre on the nearest tile corner with a margin), a core test that driving along a tile
  line does not rebuild. Fixed when: `centre` has at most 4 frames over 200 ms a lap and `garth`
  is unchanged or better; `views` and `new-aerial` shots show no hole at the far map's edge.
  Lane F. Size 2–3 h. Trade-off: none visible.
  Done (11-27) with PF2: `far.rs` `far_tile_for` keeps the tile until he is `FAR_SLACK` = 2 cells
  (160 m) past its edge either way, then centres on the tile he is in (at most 320 m off-centre);
  `FAR_NEAR` 8 → 10 so every cell that can be loaded is still in the near trees' layer (the
  `shell_town` told golden's `nodes` moved by one for that). Core tests
  `render::far::tests`. `views`, `new-aerial` unchanged, no hole.
- [x] **PF2 Far map: keep each far cell's ground.** `far_ground_graph` is recomputed for all
  2,304 cells at every rebuild: ~210 ms of each 350–430 ms rebuild frame on the Studio (worst ten
  of `drive.mjs --route garth --kmh 120 --profile --pkg ../webgpu/target/prof-pkg`). Code:
  `core/src/render/far.rs` (`Far::cells` keeps a `Parts` of ground per cell beside its `FarCell`,
  built once when the cell enters the square), `map/src/town/far.rs`. Fixed when: in the worst ten
  of that run `far_ground_graph` appears only for the cells new to the square (under 25 ms), and the
  shipped `garth` run's worst frame is under 200 ms. Lane F (PF1 first or together: same function).
  Size 2–3 h. Trade-off: a few MB of memory; the far map looks the same.
  Done (11-27): `Far::cells` keeps a `Kept` (stand-in and ground) per cell, made when it enters the
  square; a rebuild only copies them into the layers (`extend`, no identity transform). Shipped
  build, 120 km/h, same day (load in brackets):

  | Route | Frames over 200 ms | Over 100 ms | Worst ms | 1% low fps | Far-rebuild frame |
  | --- | --- | --- | --- | --- | --- |
  | centre, before (8–22) | 19 | 32 | 585 | 3.2 | 350–585 ms, 19 a lap |
  | centre, after, two runs (10; 14–19) | 3, 3 | 20, 23 | 234, 291 | 8.0, 8.1 | 150–291 ms, ~6 a lap |
  | garth, before (22) | 6 | 12 | 441 | 7.6 | 356–441 ms |
  | garth, after, two runs (8–10; 9–14) | 1, 1 | 13, 15 | 255, 224 | 9.9, 10.2 | 150–255 ms |

  Profiled `garth` after (load 27–59): `far_ground_graph` 15 ms in the rebuild frame (the new
  cells only), the far posing 17–36 ms; a rebuild alone is ~140–150 ms, nearly all of it Bevy
  (extract ~20–30, mesh upload ~16–24, wgpu and JS glue) for the ~40 MB upload (PF3, PF7, PF10).
  The worst frames (218–226 ms) are a far rebuild in the same frame as tiles (`world.ensure`
  ~68 ms, PF4). Not met: the shipped `garth` worst frame under 200 ms (224–255; PF4 and PF7).
- [x] **PF3 Size Bevy's mesh slab up front.** The first far rebuild made a 448 MB vertex buffer
  and copied the old into it. Code: `webgpu/src/lib.rs` (insert `MeshAllocatorSettings` with
  `slab_allocator_settings` tuned: try `large_threshold` 16 MB so the far map's meshes get buffers
  of their own, and `min_slab_size` 64 MB). Run `drive.mjs --route garth` (the recorder's
  `bufKB` per frame) and `gpuprobe` (`mem.bufMB`). Fixed when: no frame creates over 64 MB of
  buffers on `garth`, and buffer memory at `centre-street` is no higher. Lane M. Size 2–3 h.
  Trade-off: memory reserved up front; check on the Air (PF5).
  **Done 11-27** (`webgpu/src/slabs.rs`): slabs of 8 MB growing once to a cap of 32 MB, then a
  new one (`min_slab_size` 8, `max_slab_size` 32, `growth_factor` 4, `large_threshold` 16 MB).
  The suggestion above was worse: `min_slab_size` 64 MB still grew one slab to 486 MB, and Bevy's
  mesh buffers reached 772–934 MB, because every kind of slab (the characters' vertices, mesh
  metadata, fire, rain) starts at the minimum. A low `large_threshold` (4 MB) gave the far map's
  meshes (4–9 MB each, ~23 MB a rebuild) buffers of their own, which wgpu never `destroy`s on the
  web (dropped buffers wait for the garbage collector), so they stay in the slabs. Studio, load
  9–45, two runs each, before → after: `garth` largest buffers made in a frame 438 MB → 32 MB
  (no frame over 64 MB), Bevy's mesh slabs 517 MB in 8 → ~420 MB in 17; `centre` 517 → 463 MB.
  Frame times unchanged within noise on the Studio (`garth` over 100 ms 13/13 → 11/14, worst
  406–447 → 437–491 ms, 1% low 7.5 → 7.4–7.7 fps; `centre` 33/32 → 31/30, 1% low 3.1–3.3 both):
  the growth frame was a far rebuild anyway (PF1/PF2). `gpuprobe`'s `mem.bufMB` counts created
  minus destroyed, and wgpu destroys nothing on the web, so it measures the garbage collector
  (centre-street 547–683 MB either way); ~2 GB of unlabelled small buffers are made over a
  2-minute drive (Bevy's per-frame buffers), left to the collector too.
- [x] **PF4 One tile a frame.** `World::ensure` builds two tiles a simulation step (four a frame,
  eight after a slow one). Make the budget one tile per frame (counted in `App::frame`, not per
  step), ahead of the player's heading first (sort the missing tiles of the ring by the dot
  product with his velocity). Run `drive.mjs --route garth --profile` (today 40–110 ms frames at
  cell edges; `world.ensure` 38–46 ms in slow frames). Code: `map/src/world.rs` (`ensure` takes a
  heading), `core/src/sim.rs` (`step` stops calling `ensure`), `core/src/app.rs` (`App::frame` calls it
  once). Fixed
  when: on `garth` no frame within 10 m of a cell edge is over 33 ms on the shipped build at load
  under 20, `pops` stays 0 in `green-horses` and `boundaries`. Lane T. Size 3–4 h. Trade-off: the
  told golden's `cells`/`parked` fields move (re-bless with the reason in the commit); tiles arrive
  over 9 frames instead of 3 (5 m of travel at 120 km/h; tiles are made 240 m out).
  **Done 2026-11-27.** `App::frame` builds one tile a frame (`Sim::stream_tiles`; a `Sim` stepped
  on its own, as in the tests, one a step), the missing ones of the nearest ring furthest ahead
  of the way he is going first (`World::ensure_toward`). The budget counts tiles, never time. Two
  safety nets, both counted in tiles too: the two rings round his cell (out to 160 m and more) are
  built whatever the budget, so a hole can never be under him or the camera, and a move of over
  30 m between two frames (any teleport or cut, harness `tp` and `cartp` included) builds the
  whole square at once. Core test `one_tile_a_frame_keeps_ahead_at_top_speed`: at 49 and 60 m/s,
  at 60 and 15 fps, along and diagonally across the grid, no frame builds two tiles and none is
  missing within three rings. `drive.mjs` at 120 km/h, shipped build (before: `main` at
  `f548b25`), the same `drive.mjs`; "tile frames" are those within 10 m after crossing a cell edge
  that is not a far-tile line:

  | Route | Load | Tile frames > 50 / > 100 ms, worst | All frames > 50 / > 100 ms | 1% low fps | Worst frame |
  | --- | --- | --- | --- | --- | --- |
  | garth, before | 3–14 | 28 / 6, 171 ms | 47 / 14 | 7.3 | 432 |
  | garth, after | 2 | 0 / 0, 48 ms | 6 / 6 | 11.8 | 371 |
  | centre, before | 5–7 | 21 / 10, 448 ms | 48 / 32 | 3.2 | 549 |
  | centre, after | 4–5 | 5 / 1, 347 ms | 24 / 18 | 4.1 | 414 |
  | south, before | 1 | 80 / 6, 114 ms | 129 / 27 | 9.0 | 424 |
  | south, after | 1 | 4 / 0, 55 ms | 26 / 20 | 12.7 | 368 |
  | west, before | 1 | 92 / 9, 128 ms | 165 / 52 | 5.9 | 556 |
  | west, after | 1–2 | 4 / 0, 57 ms | 47 / 36 | 8.0 | 493 |

  Every frame over 100 ms left is a far-map rebuild (PF1, PF2, PF7; centre's 347 ms "tile frame"
  is one, on the High Street's far-tile line). Not quite the "fixed when": on `garth` 25 of 470
  tile frames are still 33–50 ms (42 of 406 before; 1% of the other frames are), and a few tile
  frames out of town reach 55 ms: one tile of `gen_tile` on top of the frame, which PF9 takes
  apart. `pops` stays 0 in `green-horses` and `boundaries`; shots at 177 km/h along Garth Road,
  the bypass and South Road (chase camera 5 m past each cell edge, and aerials) show no hole and
  nothing arriving in view. With PF1–PF3 merged too (load 2–4): `garth` 7 frames over 50 ms, 6
  over 100, worst 173 ms, 1% low 18.2 fps; `centre` 12 over 50, 5 over 100, worst 194 ms, 1% low
  15.7 fps. The frames over 100 ms are most likely the far rebuilds, which PF1's dead band now puts
  on ordinary cell edges, where tiles are built too (not profiled).
- [ ] **PF5 A frame-time overlay and a drive on the Air.** The Air cannot be measured from the
  Studio. Add `?perf=1` to the page (`executor-wasm/main.js`): a small corner graph of the last
  300 frame times from `requestAnimationFrame`, with p50, p99, the 1% low and a count of frames
  over 50 ms since a reset key, off by default. And run `drive.mjs` on the Air itself (it has
  `--headed --capped --dpr 2`, and `--channel chrome` once Chrome is installed there: GP1 found
  only Playwright's Chromium): `node gpu/drive.mjs --route garth --kmh 120 --headed --capped`. Fixed when: the author can see the graph while playing
  and this file has the Air's row for `garth` and `centre` (before and after PF1–PF4). Lane H.
  Size 2–3 h. Trade-off: none (off by default).
  Done (11-27), but for the Air's rows: the overlay is `?perf=1` or the key left of 1 (Shift with
  it resets): frame rate now, mean and 1% low, the worst frame of the last 10 s, the graph with
  lines at 33 and 50 ms, frames over 50 and 100 ms, and the last hitch's cause (far-map rebuild,
  tiles built, GPU upload or new buffers, else the game's frame or outside it; the core's timings
  are `core/src/app/perf.rs`, read only, nothing when down). On the Air, with the game served by
  `tools/serve/serve.mjs`: `cd harness && node gpu/drive.mjs --air` (garth and centre at 120 km/h,
  headed, Chrome if installed, the window's own size and pixel ratio, vsync, the overlay up; prints
  a row for the table below per route; harness/README.md, "A drive on the Air"). `moto` is
  steered along Garth Road now, its whole length, 1.25 km from its north end (unsteered it drifted
  10 m east out of the lane and was thrown off at the roadside by Number 31, (−70, 20), 170 m on).
  The author's targets: a steady frame on the Air, no frame over 50 ms; the game starts on high.

  | Route (Air) | Window | Frames | p50 ms | p99 ms | Worst ms | 1% low fps | > 50 ms | > 100 ms | Time in frames > 33 ms |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | garth, before PF1–PF4 (4d9cbe2) | 1470×746 @1 | 4172 | 16.7 | 51.4 | 423 | 7.18 | 42 | 16 | 10.35% |
  | centre, before PF1–PF4 (4d9cbe2) | 1470×746 @1 | 2980 | 16.7 | 112.9 | 521.2 | 3.34 | 47 | 31 | 18.46% |

  The author's run, 11-27, Playwright's Chromium on the M2 Air (16 GB), vsync, quality high. The
  steady frame holds 60 fps (p50 16.7 ms) at the Air's own window: the GPU is not the limit at
  this size, against the estimate above. Every stutter is a hitch. The overlay's causes of the
  frames over 50 ms: garth, tiles built 30, GPU upload 30, far-map rebuild 6; centre, GPU upload
  40, tiles built 36–39, far-map rebuild 19. Buffers made over the drive: 2.6 GB on garth (76 s)
  and 1.5 GB on centre (60 s), with uploads of 2.5 and 2.1 GB: the per-frame churn PF3 noted.
  Two 404s in the page log (a file the build of that day did not have).
- [ ] **PF6 Measure the steady frame again on a quiet Studio, and flag paced runs.** Today's
  tables were taken under load 9–70, with frames paced near 60 fps or alternating ~8/~28 ms while
  the main thread's time stayed the same, and `gpuprobe`'s `wasm` column read low against the
  profile. Make `drive.mjs` and `gpuprobe.mjs` say when a run was paced (most frame times near a
  multiple of 16.7 ms, or alternating with the same `busy`), and find why the uncapped flags did
  not hold (try `--headed`, and one browser alone on the GPU). Then run `gpuprobe --repeat 3`,
  `drive.mjs --route garth|centre|south` (shipped) and the scenarios `photo-mats`, `moto-ride`,
  `escape` with nothing else on the machine (`remote.sh status` load under 3), and replace the
  tables here. Code: `harness/gpu/`. Lane H. Size 2–3 h, waits for a quiet machine. Same as
  GP17 for the GPU passes.

### Medium (a day or two each)

- [x] **PF7 Far map in chunks.** Even with PF1–PF2 a rebuild is one frame of 2,304 cells and a
  35–56 MB upload. Split each far layer (ground, buildings, woods, lit windows, lamps) into 8 × 8
  cell chunks, kept while inside the square, built one chunk a frame as they come in (nearest
  first), dropped as they leave; the near-vegetation pass the same way (only the chunks whose
  loaded cells changed). Run `drive.mjs --route south --profile` (17 frames over 200 ms today).
  Code: `core/src/render/far.rs`, `map/src/town/far.rs`. Fixed when: no frame over 50 ms within
  15 m of a far-tile line on `garth`, `south`, `centre` (shipped, quiet Studio); upload in any frame
  under 8 MB; draws at `wide-aerial` up by no more than 200 and its frame by no more than 0.3 ms;
  `views`, `new-aerial`, `night` shots unchanged. Lane F, after PF1–PF2. Size 1–2 days.
  Trade-off: more draws and more code in `far.rs`; the far map may be a chunk behind for a few
  frames 1.9 km away.
  **Done 11-27.** `render/far.rs` draws the square as chunks of 8 × 8 cells (`FAR_CHUNK`) on a
  fixed grid, each four nodes (ground with the stand-in buildings, lit windows, trees and hedges,
  their lamps), the chunks at the square's edge cut by it where it is off the grid (every other
  tile, and the shorter reaches of PF11's presets). When the square moves (a re-centring, or a
  change of reach from the quality menu) only the chunks that are new or cut differently are
  made, out of sight, under a work budget counted in units, never in time (`FAR_BUDGET` 128 a
  frame: a cell put into a chunk is one, a cell new to the square, whose stand-in and ground are
  made first, eight: so at most two chunks or 16 new cells a frame), and none in a frame that
  loaded or dropped tiles unless they have waited 30 frames. The old chunks stay drawn until the
  last new one is made; then all of them change places in one frame, with the skyline, so there
  is never a hole or a cell drawn twice. A re-centring brings ~200 new cells, so it takes some
  15 frames or more (a quarter of a second, ~8 m at 120 km/h, against a 160 m dead band). A jump (over 30 m between frames: the start, `tp`, `cartp`, a story's cut) builds it
  all at once, as before. The near-trees layer is gone: each chunk leaves out the trees of its
  loaded cells and makes its trees again when they change (on the first frame with no tile
  change, as before). The overlay's cause is now "far-map chunks" (`Render::far_made`, a count of
  chunks made). Core tests `render::far::tests::the_far_map_is_built_a_few_chunks_a_frame_and_shown_whole`
  (at 120 km/h up Garth Road and along the High Street: no frame makes over 8 MB of far map, the
  old square is drawn whole and unchanged until the new is ready, and the result is the map made
  at once there) and `the_far_map_reaches_as_far_as_asked` (a change of reach is chunked too).
  Told golden `shell_town` re-blessed: `nodes` +89 from frame 1 on (the chunks), nothing else.
  Shipped build, 120 km/h, `--overlay` (its causes name the far map's frames):

  | Route | Load | > 50 / > 100 ms | Worst ms | 1% low fps | Far-map frames > 50 ms (worst) | Largest upload in a frame |
  | --- | --- | --- | --- | --- | --- | --- |
  | garth, before (`5436749`) | 9–12 | 8 / 6 | 169 | 18.4 | 6 (111–159) | 35 MB |
  | garth, after (two runs) | 7–9; 23–27 | 1 / 0; 0 / 0 | 54; 47 | 26.0; 26.7 | 0; 0 | 12.7 MB (tiles) |
  | centre, before | 12–15 | 14 / 5 | 185 | 15.7 | 4 (128–168) | 38 MB |
  | centre, after (two runs) | 7–9; 23–27 | 7 / 0; 1 / 0 | 99; 81 | 21.6; 26.4 | 0; 0 | 4.5 MB |
  | south, before | 14–18 | 23 / 13 | 199 | 20.1 | 18 (up to 187) | 36 MB |
  | south, after | 23–30 | 1 / 0 | 57 | 27.1 | 0 | 12.7 MB (tiles) |
  | west, before | 14–18 | 35 / 20 | 286 | 16.1 | 24 (up to 281) | 44 MB |
  | west, after | 23–30 | 4 / 0 | 77 | 26.0 | 0 | 13.1 MB (tiles) |

  ("after" is the merged build with PF8, PF11 and PF16 in; a run of the chunks alone, before the
  new cells were weighted, still had one 102–122 ms frame on `south` at its turn, 128 new cells
  of country ground in one frame: hence `FAR_NEW`.) The frames over 8 MB left are tiles' (the
  same 7 on `garth` as before); the far map's are 2–4.5 MB. `gpuprobe` (load 10–25, same day,
  before against after): `wide-aerial` draws 2,258 → 2,379 (+121), main thread 2.46 → 2.38 ms,
  GPU busy 25.3 → 25.3 ms; `centre-street` 1,515 → 1,648. `views`, `new-aerial`, `night` and a
  run of 23 aerial shots every 40 m up Garth Road and Staithe Bank across three re-centrings show
  the far map whole to the horizon, no hole at a chunk edge or at the square's.
- [x] **PF8 A height cache for unloaded ground.** `roads::ground::land` on an unloaded tile does
  four `Ground::exact` evaluations per point; tile building and the far map spend most of their
  time there (`exact_dry_as` ~30 ms of a slow frame). Keep the 4 m lattice of each tile once
  computed (as `ground::cache` does for loaded tiles, but never dropped beyond the far square, or
  a coarse 8 m lattice for the far map only). Run `drive.mjs --route south --profile`. Code:
  `map/src/roads/ground.rs`. Fixed when: `exact_dry_as` falls by at least half in the slow frames
  of `south`, and `cargo test -p chore_map --release` (the tile goldens) passes unchanged. Lane G.
  Size 1 day. Trade-off: 2–4 MB of memory; must give exactly the same heights.
  **Done 11-27.** `ground::lattice` keeps every lattice point's `exact` height once worked out,
  in blocks of a tile's 20 × 20 points (`LATTICE`, at most 3,000 blocks, 4.8 MB; past that the
  blocks more than 26 tiles from the one asked for go); `land` on a tile that is not loaded,
  `cache` (a tile as it loads) and `far_bulge` all read it. The lattice's coordinates are whole
  metres, so a point is the same `f32`s whichever tile or far square asks and the heights are
  bit for bit the old ones: every tile golden passes unchanged. Measured natively first
  (`cargo test -p chore_map --release tile_building_time -- --ignored --nocapture`: the `south`
  route at 120 km/h, one tile a frame, as `App::frame` builds them), three runs each, load 7–20:

  | | `exact` calls / time while streaming (timed build) | tile frames mean / p50 / p90 / worst ms | first 9 × 9 square |
  | --- | --- | --- | --- |
  | before | 811 k / 309 ms | 4.9 / 4.2 / 9.0 / 28–29 | 870–890 ms |
  | after | 144 k / 51 ms (the new tiles' own points) | 4.5 / 3.9 / 8.4 / 26–34 | 510–540 ms |

  So `exact_dry_as` falls by over four fifths in tile building, but it was only ~11% of a tile:
  `gen_tile` falls ~8% (the first square, which asks its neighbours' unbuilt points over and over,
  by 40%). What is left of a tile is the builders (plots, cover, meshes: PF9); `height`/`land`
  themselves, cached, are ~1.7 M calls and well under 10% of it. The far map's `far_bulge` now
  shares the tiles' points (PF7's rebuilds get it for free). In the browser (shipped build,
  `drive.mjs` at 120 km/h; "tile frames": within 10 m after a cell edge that is not a far-tile
  line) the difference is inside the noise of a loaded machine (before load 11–20, after 25–75):

  | Route | Tile frames: main thread p50 / p90 / p99 ms | > 33 / > 50 ms | All frames > 50 / > 100 ms |
  | --- | --- | --- | --- |
  | garth ×2, before | 7.8 / 10.7 / 24.7 (1,554) | 22 / 0 | 12 / 12 |
  | garth ×2, after | 8.5 / 12.1 / 23.1 (1,580) | 31 / 0 | 12 / 12 |
  | south, before | 6.3 / 11.6 / 25.1 (2,291) | 35 / 1 | 22 / 11 |
  | south, after | 6.5 / 11.1 / 23.6 (2,384) | 19 / 0 | 21 / 12 |

  No tile frame on either route reaches 50 ms any more in these runs (PF4 saw 55–57 ms out of
  town); the frames over 50 ms are all outside those windows (all but one with a 24–37 MB
  upload: far-map rebuilds, PF7).
- [ ] **PF9 Build a tile in stages.** After PF4 a tile is still one lump (~10–25 ms: ground,
  plots, cover, meshes). Make `ensure` resumable: a tile in progress keeps its builder's state and
  each frame runs the next stage (lattice, roads, plots, cover, dressing, meshes) under a work
  budget counted in units, never in milliseconds. Run `drive.mjs --route garth --profile`
  (`gen_tile` in the worst ten). Code: `map/src/world.rs`, `map/src/town/graph.rs`. Fixed when: no
  frame on `garth` or `south` spends over 8 ms in `world.ensure`, the tile goldens pass unchanged
  (`cargo test -p chore_map --release golden_`). Lane T, after PF4. Size 2–3 days. Trade-off: more
  state and a more complex builder; deterministic as long as the budget is in units.
- [ ] **PF10 Leaner vertices.** 48 bytes a vertex and u32 indices: 0.6–1.3 GB of GPU buffers at the
  heavy spots, and every far rebuild and tile is uploaded at that size. Pack normals and tangents
  as `Snorm8x4`/`Snorm16x4`, u16 indices under 65,536 vertices, no tangents where the material has
  no normal map. Run `gpuprobe` (`mem.bufMB`) and `drive.mjs` (uploadMB). Code:
  `webgpu/src/mirror.rs` (`convert`), any custom shader reading the attributes (`paint.wesl`,
  `ground.wesl`, `leaf.wesl`, `character.wesl`). Fixed when: buffer memory at `centre-street` is
  ~40% lower and the `materials` and `photo-mats` shots do not change. Lane M, after PF3. Size
  1 day. Trade-off: careful shader work; Bevy's standard material accepts the packed formats.
- [ ] **PF11 A quality ladder for weaker machines.** Add `medium` between `low` and `high`, make
  `low` lower (render scale 0.75 with CAS, 2 cascades to 80 m, SSAO off, no tufts, lights 21,
  `FAR_R` 16), and pick the default from a 3 s frame-time probe at start-up (highest that holds a
  90th percentile under 20 ms), overridable in the page's address and later the menu. Runs:
  `gpuprobe --quality low|medium|high` on the Studio and (PF5) the Air; scenarios `night`, `haze`,
  `materials` at each. Code: `webgpu/src/lib.rs` (`Quality`), `webgpu/src/sky.rs`,
  `webgpu/src/screen.rs`, `core/src/render/far.rs` (only `FAR_R`), `executor-wasm/main.js`. Fixed
  when: on the Air `medium` holds ~45 fps and `low` 60 at `centre-street` 1280×720 (to be
  confirmed by the author, see the questions), and the author signs off the look of each. Lane Q.
  Size 1–2 days. Trade-off: the look at `low`; one more setting to test (`--quality` in the harness
  already exists).

  Built (11-27; left open for the Air's numbers and the author's look of each) as the author
  decided: no start-up probe (the game starts on `high` unless the
  player chose otherwise before), and `low` keeps the grass tufts. The presets (`webgpu/src/quality.rs`):

  | | high | medium | low |
  | --- | --- | --- | --- |
  | Render scale | 1 | 1 | 0.75 each way (TAA and CAS kept) |
  | Sun shadows | 4 cascades to 240 m, small things to 60 m | 3 to 140 m, small to 45 m | 2 to 80 m (first to 12 m), small to 30 m |
  | SSAO; contact shadows | on; nearest 2 lamps | off; off | off; off |
  | Headlamp and fire shadows | yes | yes | no |
  | Lights after dark (of lamps, fronts, car lamps, police) | 86 | 51 | 21 |
  | Far map (`App::set_far_reach`, read by `far.rs`) | 24 cells, 1.9 km | 20, 1.6 km | 16, 1.3 km |
  | Heat haze over fires | yes | no | no |
  | Wet-road reflections, puddles, water, wind in trees | yes | yes | no (from the next reload) |
  | Grass tufts | yes | yes | yes |

  Chosen on the title screen and the pause menu (the "Graphics" button under More controls, with
  a line of what the preset gives up): a click, Enter or Space steps it down (high, medium, low,
  round), left and right on the keyboard or the pad lower and raise it, A on the pad steps it; it
  sits between More controls and the beta's row in the pad's focus order. `?quality=` in the
  address wins for that visit (not kept); a menu choice is kept in the browser
  (`chore-a-gry-quality`, `executor-wasm/quality.js`). Everything applies at once while the game
  runs, but the wet roads', the water's and the trees' extended materials, made once at start-up:
  they follow the preset the page started on, and the menu says so ("stay as high until you reload
  the page"). The debug info's `Quality:` line says the preset, where it came from and what the
  page started on; the snapshot has `quality`, `quality_boot`, `quality_reload`. The far map's
  reach is a parameter `Far::set_reach` reads in `sync` (the square's size only), so PF7's chunks
  can take it as the radius.

  Studio (M2 Ultra, Chromium headless, 1280×720 CSS at ratio 1, `gpuprobe --repeat 2 --secs 4`,
  load 10–15; GPU busy is the union of the frame's GPU work, `gpuBusyMs`, p50; the main thread is
  `wasm`, the game's own frame, mean):

  | Spot | Preset | Canvas | Draws | Triangles | GPU busy ms | Main thread ms |
  | --- | --- | --- | --- | --- | --- | --- |
  | centre-street | high | 1280×720 | 1,516 | 5.4 M | 2.89 | 2.33 |
  | centre-street | medium | 1280×720 | 1,175 | 4.0 M | 2.29 | 2.30 |
  | centre-street | low | 960×540 | 966 | 2.8 M | 2.13 | 1.87 |
  | fair-crowd | high | 1280×720 | 2,427 | 11.3 M | 4.08 | 2.74 |
  | fair-crowd | medium | 1280×720 | 1,982 | 8.9 M | 3.04 | 2.44 |
  | fair-crowd | low | 960×540 | 1,486 | 6.4 M | 2.56 | 2.08 |

  So medium takes ~20–25% off the GPU's frame and low ~25–37% at this size on the Studio, and
  low ~0.5–0.7 ms off the main thread (the shadow cascades' draws). Frames were paced near 60 fps
  throughout (PF6), so the frame rate says nothing here.

  The Air (an estimate, not measured): it holds 60 fps steady on `high` at its own window,
  1470×746 (1.1 M pixels), so its GPU frame at `high` is under 16.7 ms there and the presets do not
  matter for it as it is; its stutter is the hitches (PF1–PF4, PF7–PF9), which no preset touches
  beyond the smaller far map's rebuilds (×0.44 the cells at `low`). They matter for weaker machines
  and larger windows: the pixel-bound part of the frame grows with the window (a 1920×1080 window
  is 1.9× the Air's pixels, and the cap `MPIX` 2.1 stops there), where `high` would be expected
  near or over 16.7 ms on the Air, `medium` ~20–25% under it and `low` (0.56× the pixels as well)
  roughly half. To be confirmed on the Air with the overlay (PF5) at a large window, and the look
  of each signed off by the author (shots: `node hw.mjs run night haze materials --quality low`).
  At `low` the far map ending at 1.3 km shows from the hills (`views`, Howe Top: the land fades
  into the haze nearer); the author may prefer `medium`'s 1.6 km there.
- [ ] **PF12 Collision queries by bucket.** `World::collide_circle_at`, `blocked`, `inside_solid`
  and the `near_cells` iterator are ~0.7–1.0 ms of a town frame. A per-cell grid of collider
  indices (10 m buckets) built with the tile. Run `gpuprobe --profile --spots centre-street,fair-crowd`.
  Code: `map/src/world.rs`. Fixed when: those functions fall by half at `centre-street` and the
  told golden is unchanged. Lane T (after PF4, same file). Size 0.5–1 day. Trade-off: memory per
  tile; same results so goldens hold.
- [ ] **PF13 wasm-opt level and compression.** Measure `-O2` (now), `-O3`, `-Os` and `-Oz`: wasm size,
  `load.mjs` ready time, `gpuprobe` frame at `centre-street`; and note the brotli size of each for
  the host. Code: `webgpu/Cargo.toml` (`[package.metadata.wasm-pack.profile.release]`). Fixed when:
  the table is in this file and the best is the default. Lane D. Size 2–3 h. Trade-off: build time
  (−O3 is slower to optimise).

- [x] **PF16 Bake the procedural textures.** Start-up spends 3.8–3.9 s making the generated
  textures (`map/src/tex.rs`) on the main thread, and they are RGBA8 in GPU memory (a third of the
  625 MB at `centre-street`). They are deterministic: bake them with `tools/maps` into the same
  BC7/ASTC KTX2 as the shipped textures (GP5), keep the generator as the source and a core test
  that the baked files are the generator's (as the meshes have), and generate at start only what
  is not baked (or the lot, under `?tex=png`). Run `node load.mjs --runs 3` (the client's "loaded
  in" line) and `gpuprobe --spots centre-street` (`mem.texMB`), shots `materials`, `photo-mats`,
  `night`. Code: `tools/maps`, `webgpu/src/mats.rs`, `webgpu/src/lib.rs` (`load_step`),
  `map/src/tex.rs` (only a list of what is baked). Fixed when: generated textures take under
  0.5 s at start, texture memory at `centre-street` is under 450 MB, and the shots show no block
  artefacts. Lane M (after PF3 and PF10, same files) or a separate agent if those are done. Size
  1 day. Trade-off: the download grows by the baked files (BC7 is 1 byte a texel: estimate
  15–30 MB, to be measured), a bake step to remember after changing `tex.rs` (the test catches it).
  **Done 11-27.** `tools/maps` (`gen.rs`, also `-- --gen` alone, ~2 min on the Studio) runs every
  generator `tex::generated` lists (every texture that is not a shipped file or a photographic
  set, so one added to `tex.rs` is baked by the next run) and writes `game/assets-webgpu/ktx2/gen/`:
  the colour, the normal and roughness maps where there is a normal map, and the emission, each
  as BC7/BC5 and ASTC KTX2 with the mips the client would make (`ktx.rs`'s), and `index.txt`, a
  line a texture: `tex::baked_entry` (size, roughness, mean colour, cut, lit and the
  `tex::fingerprint` of the generator output it was made from) and each file's hash. The client
  (`lib.rs` `request`/`load_step`, `mats::make_baked`) fetches that index beside `ktx2/index.txt`,
  downloads the baked files of the family the GPU takes and generates only what is not baked (all
  of it under `?tex=png` or on a GPU with neither family). The test
  `tex::tests::the_baked_textures_are_what_generate_makes` generates every texture and fails,
  naming the command, when a texture's line differs from what `generate` makes now (fingerprint,
  roughness, flags), a file is missing or not the bytes baked, or something is baked that is no
  longer generated; it shares the generated textures with the texture golden
  (`every_texture_slot_is_as_it_was`, whose fingerprints the index carries), so the two together
  pin the generator and the bake to it. Measured on the Studio, shipped build, same day (before
  load 26–34, after 57–88):

  | | ready (`load.mjs`, median of 3) | client's loading | generated textures | texture memory at `centre-street` | download (BC family) |
  | --- | --- | --- | --- | --- | --- |
  | before | 10.43 s | 7.19–7.40 s | 3.89–4.01 s | 627 MB (RGBA8 sRGB 165, RGBA8 102, RG8 54) | 182.8 MB, of it KTX2 80.4 |
  | after | 6.40 s | 3.32–3.41 s | 0.28–0.29 s (the files' decode) | 405 MB (BC7 sRGB 125, BC5 60, BC7 36) | 217.9 MB, of it KTX2 115.5 |

  42 textures, 247 files: +35.1 MB to download in either family (zstd-packed already: 35.1 MB
  gzipped too), +67 MB in the repository for both. The three 2048² atlases with normal, roughness
  and emission (`atlas1`, `atlas3`, `garage_door`) are 20 MB of it. Shots `materials`,
  `photo-mats`, `night`: no block artefacts seen (see the commit).

### Deep (weeks)

- [ ] **PF14 Tiles in a worker.** Build tiles in a Web Worker running its own `chore_map` instance,
  sending `Cell` and `Parts` back as bytes; the main thread only absorbs them. Only worth it if
  PF4 + PF8 + PF9 leave hitches on the Air. Code: `map/src/world.rs` (a source that answers later),
  `webgpu/src/lib.rs`, `executor-wasm/main.js` (the worker), a serialiser for `Parts`. Fixed when:
  `world.ensure` is gone from the main thread's profile on `garth` and the tiles still arrive before
  they are within 200 m. Size 1–2 weeks. Trade-off: memory (a second wasm instance with the map),
  complexity, and arrival timing that is not deterministic: the harness and tests keep the
  synchronous path, so the worker path is only exercised by `drive.mjs`; a `SharedArrayBuffer`
  route needs cross-origin isolation from the host. Same family as GP15 (the simulation in a
  worker): do one design for both.
- [ ] **PF15 GP8 and GP16 as written in `gpu.md`** (fewer draws; GPU-driven culling when wgpu
  allows): the Studio's steady frame is ~2 µs a draw on the main thread. No change here.

### Developer loop

- [ ] **PF17 Shard the three longest core tests.** `the_ground_drawn_is_the_ground_stood_on_over_the_whole_map`
  (66 s), `a_cell_generated_twice_is_identical` (65 s), `targets_are_clear_of_buildings` (64 s) are
  the critical path of a 77 s test run. Split each over its list of tiles or targets into four
  tests (`…_part_1_of_4`), keeping what each checks. Run `CAG_SLOT=<yours> harness/remote.sh test`
  before and after on a quiet machine. Code: `map/src/roads/tests_height.rs`,
  `core/src/render.rs` (its tests), `core/src/jobs.rs` (its tests). Fixed when: `hw.mjs test` takes under 50 s at load under 5 with the
  same number of assertions. Lane D. Size 2–3 h. Trade-off: none in coverage.
- [ ] **PF18 Where the release build's time goes.** Run `cargo build --timings --release --target
  wasm32-unknown-unknown` in `webgpu/` and time wasm-bindgen and wasm-opt separately; write the
  split here, then try `codegen-units = 4` for `chore_map` and `chore_core` alone and wasm-opt
  `-O1`, each with `gpuprobe --spots centre-street,fair-crowd` and `load.mjs`. Code:
  `webgpu/Cargo.toml`. Fixed when: the table is here and a change is kept only if it costs under
  2% of frame time and 0.2 s of start-up. Lane D (after PF13, same file). Size 3 h.

### GPU buffers made every frame

- [x] **PF19 Buffers made and dropped every frame.** On the Air (PF5) the page made 2.6 GB of GPU
  buffers over a 76 s drive on `garth` (53,934 buffers, 710 a second) and 1.5 GB over 60 s in
  the `centre` (39,088, 650 a second), with 2.1–2.5 GB uploaded, and the overlay blamed "GPU
  upload" for 30–40 of the frames over 50 ms. wgpu never calls `destroy` on the web, so every
  buffer Bevy drops waits for the browser's garbage collector. Run: `drive.mjs` (now with a
  census of buffers by label, size and usage, writes by the buffer written, destroys counted, and
  `--stacks` for the call stacks on a symbols build; harness/README.md). Code: `webgpu/`. Lane M.
  **Done 11-27.** What made buffers, from `drive.mjs --route garth --kmh 120` on `main` at
  `5436749` (shipped build; stacks from a symbols build), per frame at 57 fps:

  | Source | Buffers a frame | Bytes a frame | Why |
  | --- | --- | --- | --- |
  | The three foliage materials (trees, hedges, grass: `surfaces.rs`) | 6 (`material uniform data 0`, 192 B, and the `Leaf` uniform, 32 B, each) | 0.7 KB | the wind's time was written into each material every frame, so Bevy prepared all three again: new uniform buffers and bind groups (and `as_bind_group`'s CPU work) |
  | Bevy's light clustering on the GPU (`bevy_pbr` `cluster/gpu.rs`) | 5 | 510 KB (index lists 256 KB and offsets 115 KB made mapped, Z slices 115 KB, scratch 12 KB, metadata) | Bevy 0.20 makes a view's clustering buffers anew every frame (`prepare_clusters_for_gpu_clustering`); no setting keeps them |
  | SSAO's settings (`ssao_settings_buffer`, 8 B) | 1 | 8 B | Bevy, every frame; its component's field is private |
  | The sky probe's filter constants (~10 × 24 B) | 0.4 | 0.1 KB | only on the few frames every 2 s the probe is refiltered (GP4): left |
  | The fire's material (`FxMat`, 48 B) | 0.4 on `garth` | – | its time and the dusk written every frame while sprites show |

  Not sources: the mirror (`mirror.rs`) touches `Assets<Mesh>` only for new nodes, and posing
  moves transforms and joints, never meshes (at a walk no mesh is uploaded at all). Of the
  upload, a walk is 220 KB a frame: 153 KB of it Bevy's skin uniforms (every skinned figure's
  joints, written whole each frame), the rest instance and view uniforms; at 120 km/h 580 KB a
  frame on average, the rest of it new tiles' and the far map's meshes (PF7, PF10).

  Fixes: the foliage's wind takes Bevy's own time (`globals.time` in `leaf.wesl` and
  `leaf_prepass.wesl`, the prepass's binding 1) and its materials are touched only when the
  settings change; the fire's shaders likewise, its material only when a value moves by over
  0.5%; the sky's glow, lamp, car-lamp and lit-window materials only when their glow moves by
  over 0.5% (once the hour moves they were rewritten every frame), the gloss material only when
  the settings change (`sky.rs`). Lights are clustered on the CPU (Bevy's older path and its
  fallback; `?clusters=gpu` gives the GPU path back), which makes two buffers a frame instead of
  five, both reachable, and `clusters.rs` destroys them once the frame that used them is
  submitted. Bevy offers no supported way to keep them from frame to frame (the fields and the
  stream `prepare_clusters_for_cpu_clustering` reads are private), so three buffers a frame
  (cluster offsets 115 KB and index lists, SSAO's 8 B) remain: Bevy's floor without a patched
  `bevy_pbr`. Night shots (`high-street-night`, `estate-night`, `gas-works-night`) are the same
  with either clustering but for the rain streaks; the main thread's time at the night spots is
  within noise (`gpuprobe`, ±0.5 ms).

  Studio, shipped builds of `5436749` (before) and this change (after), driven alternately, load
  in brackets; "left to the collector" is made minus destroyed:

  | Run | Buffers a second | Made MB/s | Left to the collector MB/s | Upload KB a frame (p50 / mean) | Main thread a frame (p50) | > 50 ms |
  | --- | --- | --- | --- | --- | --- | --- |
  | garth 120 km/h, before (32–56) | 716 | 28.0 | 28.0 | 337 / 593 | 8.6 ms | 7 |
  | garth 120 km/h, after (22–47) | 199 | 7.2 | 0.9 | 338 / 583 | 7.2 ms | 6 |
  | centre 120 km/h, before (31–43) | 708 | 27.1 | 27.1 | 332 / 518 | 8.8 ms | 10 |
  | centre 120 km/h, after (16–35) | 197 | 6.4 | 0.17 | 321 / 502 | 8.3 ms | 12 |
  | centre at 5 km/h (a walk), before (11–29) | 721 | 28.1 | 28.1 | 220 / 222 | 9.1 ms | 0 |
  | centre at 5 km/h, after (7–24) | 204 | 6.5 | 0.03 | 217 / 219 | 8.4 ms | 0 |

  Against the targets: buffers made a second fell 3.6× (not the 10× asked: the three a frame left
  are Bevy's own), and what is left for the garbage collector fell from 28 MB/s to under 1 MB/s
  (to 0.03 MB/s at a walk); the upload at a walk was already 220 KB a frame (under 1 MB). The
  frames over 50 ms on the Studio are the far map and tiles, as before (other tasks); none is an
  upload at a steady speed. The main thread saves ~0.5–1.4 ms a frame (no foliage materials
  prepared again each frame). Expected on the Air: ~200 buffers a second instead of 650–710, and
  ~70 MB over a 76 s drive left to the collector instead of 2.6 GB, so Chrome's GPU memory no
  longer climbs by gigabytes between collections; the overlay's "GPU upload or new buffers"
  hitches should fall to those of tile and far-map uploads, which PF7 and PF10 take on. Also
  fewer GPU passes (GPU clustering's five raster and compute passes and its readback each frame
  are gone), which helps the Air's GPU-bound frame a little. To be confirmed with
  `drive.mjs --air` (PF5).
  Further, if wanted: a `[patch]` of `bevy_pbr` keeping a view's cluster buffers between frames
  (write in place, as `StorageBuffer::write_buffer` already does when the size fits) would take
  the count to ~1 a frame; and the skin uniforms (153 KB a frame) shrink only with fewer posed
  figures.

## First batch

PF1 + PF2 (one agent, lane F: the same function), PF3 (lane M), PF4 (lane T) and PF5 (lane H) can
start together: no file in common. Expected on the Studio: the far-tile freeze from ~0.4 s to
~0.15 s (PF2 removes ~210 ms of it; PF3 the 448 MB growth), the town centre's freezes nearly
gone (PF1), the tile hitches from ~100 ms to ~30 ms (PF4), and a way to see all of it on the Air
(PF5). Then PF7 (takes the far-map frame under 50 ms) and PF8 in parallel, PF16 for start-up, and
PF11 once PF5 has the Air's numbers. PF17 can go any time in lane D.

## Questions for the author

1. What frame rate should the Air hold, and at what window size: 60 fps at the laptop's own
   window (1470 × 956 CSS pixels at a pixel ratio of 1), or 30 fps steady with no hitch over
   50 ms? It decides how low `low` must go.
2. How low may `low` look: render scale 0.75, two shadow cascades to 80 m, no SSAO, no grass tufts,
   a 1.3 km far map? Which of those would you rather keep?
3. Should the game pick its quality itself from a start-up probe, or always start on `high`?
4. Where will the game be hosted? Brotli compression, `application/wasm` and, for any worker
   with shared memory, cross-origin isolation headers are the host's settings.
5. Is a told-golden re-bless acceptable for PF4 (tiles arriving one a frame changes when `cells`
   and the parked cars appear in the stream)?
