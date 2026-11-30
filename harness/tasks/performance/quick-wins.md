# Performance: quick wins (hours each)

Tasks of [the performance plan](README.md) (the lanes and how to measure are there).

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
