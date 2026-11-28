# Performance: medium (a day or two each)

Tasks of [the performance plan](README.md) (the lanes and how to measure are there).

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
