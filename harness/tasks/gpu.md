# GPU headroom (the WebGPU client's frame budget; run everything with `--client webgpu`)

From the GPU report (`harness/out/gpu/report.html`, built by `node harness/gpu/report.mjs` from
the measurements in `harness/gpu/data/`). The tasks are numbered GP so they do not clash with
`webgpu.md`'s G1–G24.

How to measure: `harness/gpu/gpuprobe.mjs` walks the shipped build to eight heavy spots (the
`SPOTS` list in that file: `centre-street`, `centre-aerial`, `wide-aerial`, `estate-night`,
`high-street-night`, `fair-crowd`, `harbour-dusk`, `sea-front-fret`) and records the uncapped
frame, the time in the game's `requestAnimationFrame` callback ("wasm ms"), the GPU's span per
frame, draws, triangles and passes, GPU memory, and with `--toggles` the same with each renderer
feature off. A screenshot of each spot lands in `harness/out/gpu/shots/<spot>.png`. On the
build machine:

    CAG_SLOT=gpuperf harness/remote.sh sh 'cd harness && node gpu/gpuprobe.mjs --repeat 3 --tag baseline'
    CAG_SLOT=gpuperf harness/remote.sh sh 'cd harness && node gpu/gpuprobe.mjs --spots high-street-night --size 2560x1440 --tag check'

What the report found (Mac Studio, M2 Ultra, Chrome, 1280×720): every spot runs at about 85–140 fps
uncapped. Where much is drawn the frame is the CPU's: Bevy's render world on wasm's single thread
(extract, prepare, queue, encode, one JS call per WebGPU call), ~2 µs a draw, for ~2,000 draws a
frame in the town centre, about 60% of them sun shadows; the game's own simulation and posing are
~2.6 ms of it. The GPU is level with the CPU at night, on water and from the air, and binds at
high resolution (the wet High Street at night: ~9 ms at 720p, ~13 ms at 1440p, ~23 ms at 4K). Numbers in the tasks are
from that run, taken while other agents were loading the machine; compare before and after on the
same day.

Quick wins (days):

- [ ] **GP1 Measure the floor.** Everything so far is on an M2 Ultra. Run `gpuprobe.mjs` (add a
  `--dpr 2` option first: Playwright's `deviceScaleFactor`, so a Retina window can be measured) on
  the author's MacBook Air in Safari-equivalent conditions and in Chrome, on an Intel Iris Xe or
  UHD laptop, and on a Chromebook or mid-range Android phone. Shot: `shots/centre-street.png`,
  `shots/high-street-night.png`. Code: `harness/gpu/gpuprobe.mjs`. Fixed when: the report has a
  column per floor machine for the eight spots, and the quality defaults (GP2, `?quality=low`) are
  chosen from it.
  *Partly done (2026-11-25):* `--dpr`, `--url`, `--channel`, `--query`, `--pre` and `--toggle-list` are in the probe, and the MacBook Air M2 (16 GB, Playwright's Chromium: no Chrome is installed on it) is in the report ("After the quick wins"): at 1280×720 after the quick wins its frames are ~13–31 ms (GPU busy 13–31 ms; the Studio's 3–4 ms), so the quality defaults were chosen from it (GP2's 1 pixel to a CSS pixel). Still to do: Safari, an Intel laptop, a Chromebook or phone.
- [x] **GP2 Cap the render resolution on high-DPI screens.** A Retina screen renders at device
  pixels: a 1280×720 window is 2560×1440 to the GPU, where the wet night street takes ~13 ms and the
  harbour ~10 ms on the Studio (several times that on an integrated GPU). Spots `high-street-night`,
  `harbour-dusk` with `--size 2560x1440` and `--size 3840x2160`; scenarios `night`, `water`. Code:
  `webgpu/src/lib.rs` (the window's scale factor, or a render target with an upscale; a `?scale=`
  setting beside `?quality=`). Fixed when: at 2560×1440 (or `--dpr 2`) `high-street-night` is
  within 1.5 ms of its 1280×720 frame by default, and `night` shots stay sharp (with GP6's CAS).
  *Done (2026-11-25), `webgpu/src/screen.rs`:* the page's `devicePixelRatio` is capped before Bevy starts (default 1 device pixel to a CSS pixel and 2.1 Mpx; `?dpr=`, `?mpix=`, `gfx dpr`, `gfx mpix`) and winit sizes the canvas from it. Found: in headless Chromium the build before already drew a ratio-2 window at CSS size (the ResizeObserver reported CSS pixels), so the probe's "dpr uncapped" toggle (ratio 2 forced) is what a browser reporting device pixels drew. By default a ratio-2 1280×720 window costs what 1280×720 does; uncapped it costs +1.2/+1.5/+2.4 ms (estate-night, high-street-night, harbour-dusk) on the Studio and +13/+25/+16 ms (centre-street, high-street-night, harbour-dusk) on the MacBook Air (A/B/A). Not yet judged: `night` shots on a real Retina screen.
- [x] **GP3 Cut what casts sun shadows.** The four cascades are ~59% of draws and ~65% of
  triangles in the town centre; the last cascade (to 240 m) alone draws ~770 times. Pulling the
  shadows in to 40 m saved ~1.9 ms of CPU a frame (`gpuprobe --toggles`, "sun shadows to 40 m"):
  each draw costs the main thread ~2 µs.
  Spots `centre-street`, `fair-crowd`, `wide-aerial`; scenarios `new-aerial`, `views`, `estate`.
  Code: `core/src/render.rs` and `map/src/town/dress.rs` (the per-node `shadows` flag for far
  stand-ins, middle and far tree LODs, small street furniture beyond ~60 m), `webgpu/src/sky.rs`
  (cascades). Fixed when: the `shadow_directional_light_1_cascade_3` draws at `centre-street` are
  halved and its wasm ms falls by at least 1 ms, with no shadow missing within 60 m in the
  `estate` and `new-streets` shots.
  *Done (2026-11-25), `webgpu/src/mirror.rs`:* flat cell ground, glowing things and the middle/far tree forms cast no sun shadow (`gfx shadow_cull`), small things (people, cars, furniture, no side over 6 m) only within 60 m (`gfx shadow_small`). `centre-street` 720p: cascade_3 draws 861 → 484, all cascades 1,313 → 806, wasm −1.26 ms (A/B/A; −1.3 ms before/after); fair-crowd −0.8 ms, harbour-dusk −0.6 ms; MacBook Air −1.2 to −5 ms. Shadows of the player, crowd and cars near the camera unchanged in `fair-crowd`, `estate-night` and `centre-street` shots.
- [x] **GP4 Refilter the sky light probe only when the sky changes.** Bevy renders the atmosphere
  into a cubemap and filters radiance and irradiance maps from it every frame
  (`lightprobe_radiance_map`, `lightprobe_irradiance_map`, plus `atmosphere_luts`): a fixed GPU cost
  that does not shrink with resolution. Spot `centre-street` (GPU table); scenarios `materials`,
  `dusk`, `haze` for the reflections. Code: `webgpu/src/sky.rs` (`AtmosphereEnvironmentMapLight`:
  try `size` 64×64 first; then run the probe only when the hour, weather or indoors changes,
  keeping the last filtered map between). Fixed when: with the hour held, the probe's passes run
  on at most one frame in thirty, and the `materials` paint and glass shots do not change.
  *Done (2026-11-25), `webgpu/src/sky.rs` `probe_gate`:* the camera's `GeneratedEnvironmentMapLight` is taken off between changes of hour, haze, fog or a 40 m change of height (3 frames on after a change, 3 in every 120 as a safety net, always on for the first 600 frames). GPU busy −1.0 to −1.4 ms a frame on the Studio at 720p (A/B/A), −1 to −6.6 ms frame on the MacBook Air. `atmosphere_luts` (~1.7 ms) still runs every frame: Bevy has no hook for it.
- [x] **GP5 Compressed textures (KTX2).** ~660 MB of textures in GPU memory at the town centre,
  all RGBA8/RG8, decoded from PNG and mip-mapped in wasm at start-up. Spot `centre-street` (texture
  MB by format); `node load.mjs --client webgpu` for start-up; scenario `materials`, `photo-mats`.
  Code: `tools/maps` (write BC7 + BC5 and ASTC 4×4 `.ktx2`, zstd-packed, beside the PNGs),
  `webgpu/src/mats.rs` and `lib.rs` `load_step` (pick by the adapter's `texture-compression-*`
  features; Bevy's `ktx2` and `zstd` features are already on). Keep the characters' ID pass (red of
  the roughness map, sampled nearest) and the generated textures uncompressed. Fixed when: texture
  memory at `centre-street` is under 350 MB, start-up is faster, and `materials` / `photo-mats`
  shots show no block artefacts.
  *Done (2026-11-25), `tools/maps/src/ktx.rs`, `webgpu/src/mats.rs`:* BC7/BC5 and ASTC 4×4 KTX2 (zstd, mips made offline as the client made them) for the colour atlases and maps, in `game/assets-webgpu/ktx2/` (121 MB in the repository, 63 MB a family); BC where sampled, else ASTC, else PNG (`?tex=`). Texture memory at `centre-street` 667 → 428 MB (ASTC 421; the shipped textures ~490 → ~105 MB; the rest is generated textures, kept RGBA8, and render targets), so under 350 MB is not reached without compressing the generated textures too. Download 86 → 79 MB, ready 6.5 → 5.9 s (Studio, cold, local). The player's maps (material IDs) stay PNG.
- [x] **GP6 Sharpen after TAA; a LUT for the 1990s print look.** TAA softens brick, slate and
  signs. Scenarios `materials`, `night`, `haze`, `ladjo-ref`. Code: `webgpu/src/sky.rs` (add
  `ContrastAdaptiveSharpening`; a post pass after tonemapping reading a 32³ LUT, graded once from a
  game frame), and the same LUT for Fyrox's colour grading in `game/src/lib.rs` if it is wanted
  there. Fixed when: `materials` shots are visibly crisper with no halos, and `night` / `haze` read
  as the agreed grade (warm sodium, cyan-green shadows, muted greens) in both clients.
  *Done (2026-11-25), `webgpu/src/grade.rs`, `grade.wesl`, `tools/maps/src/grade.rs`:* CAS at 0.5 (`gfx cas`) and a 32³ LUT pass after tone mapping, a neutral table and a late-90s print shipped (`gfx grade 0|1|2`, `gfx grade_k`). Cost within noise on the Studio (GPU busy ±0.1 ms at 720p and 4K). The print is mild (blacks lifted a little, greens olive, highlights warm); worth the author's eye. On by default (`grade: 2.0`, the print), as the author approved.
- [ ] **GP7 Softer sun and lamp shadows for nothing.** `ShadowFilteringMethod::Temporal` on the
  camera (TAA is already on) and the bloom tuned for the fret (`low_frequency_boost`, fewer mips at
  low quality). Scenarios `night`, `haze`, `dusk`. Code: `webgpu/src/sky.rs`. Fixed when: shadow
  edges in `dusk` and lamp halos in `night` are judged better, at no measurable cost at
  `estate-night`.
- [x] **GP18 Cheaper light at night.** At 4K the estate at night (a ~23 ms GPU-bound frame) spends
  ~9 ms on the lamps, shop fronts and headlamps as lights and ~6 ms on contact shadows: every light
  within 40 m has `contact_shadows_enabled`, and each marches the depth buffer per pixel. Spots
  `estate-night`, `high-street-night` with `--size 3840x2160 --toggles` (toggles `lights`,
  `contact`); scenarios `night`, `dusk`. Code: `webgpu/src/lights.rs` (contact shadows from the
  nearest two lights only; shorter ranges so fewer lights share a cluster). Fixed when: at 4K
  `estate-night`'s frame falls by at least 5 ms and the sodium pools in `night` look the same.
  *Done (2026-11-25), `webgpu/src/lights.rs`:* contact shadows from the nearest two lamps or headlamps only (`contact_n`). At 4K on the Studio that saves 4.0 ms at `estate-night` and 4.8 ms at `high-street-night` (A/B/A; 16.2 → 12.9 ms before/after at estate-night with everything); MacBook Air 720p −2.5 / −5.0 ms. Shorter lamp reach (30 m, `lamp_range`) saved nothing measurable, so the 40 m sodium pools stay; `night` shots unchanged.

Medium (weeks):

- [ ] **GP8 Fewer drawn things: people and cars at a distance.** The CPU frame scales with drawn
  entities: the fair with ~110 people runs ~2–3 ms slower than the town centre. Spots
  `fair-crowd`, `centre-street`, `centre-aerial`; scenarios `people-places`, `new-drive`, `parked`.
  Code: `core/src/render.rs` (`build_human`, `build_car`, `sync_props`: one skinned mesh with fewer
  bones and a lower posing rate beyond ~30 m, the far car's simple form sooner, merged static props
  per cell), `core/src/sim/crowd.rs`. Fixed when: `centre-street` draws are under 1,200 and
  `fair-crowd`'s wasm ms is no more than `centre-street`'s, both clients.
- [ ] **GP9 Sea fret with the lamps in it (volumetric fog).** Scenarios `haze`, `night` with
  `gfx fog 4`; spot `sea-front-fret` at 1440p. Code: `webgpu/src/sky.rs` (Bevy's `VolumetricFog` and
  a `FogVolume` over the low ground by the sea when the fog is up), `webgpu/src/lights.rs`
  (`VolumetricLight` on the nearest 4–8 lamps and the headlamps, budgeted like the lamps). Fixed
  when: sodium lamps on the Front show halos and shafts in the fret, and `sea-front-fret` at
  2560×1440 stays under 12 ms on the Studio. WebGPU only; WebGL keeps its height fog.
- [ ] **GP10 Wet roads that mirror properly, for less.** The wet night street is the most
  GPU-bound place measured (~23 ms at 4K). Spot `high-street-night` at 2560×1440 and 3840×2160,
  toggle `ssr`; scenario `wet`. Code: `webgpu/src/ground.wesl`, `reflect.wesl`, `surfaces.rs` (a
  min-depth pyramid from one compute pass so the march takes big steps, a roughness blur,
  reprojection of the last frame for stable lamp streaks). Fixed when: `high-street-night` at 4K is
  under 18 ms and the lamp streaks in `wet` stay put as the camera moves.
- [ ] **GP11 Skin and hair for Ladjo and the cast.** Scenarios `ladjo-ref`, `faces`; spot
  `fair-crowd` for the cost. Code: `webgpu/src/character.rs`, `character.wesl` (extend to the
  townspeople as their bakes get an ID pass; hair cards alpha-tested with TAA-friendly dither and an
  anisotropic highlight), `assets/people.py`, `assets/player.py`. Fixed when: `ladjo-ref` at 11:00
  and 17:00 is judged against the concept, and `fair-crowd` costs no more than 0.5 ms extra.
- [ ] **GP12 Grime, oil and damp on the streets (forward decals).** Bevy's `ForwardDecal` runs on
  WebGPU here (depth prepass on, MSAA off). Scenarios `new-streets`, `backyards`, `wet`. Code: a
  `webgpu/src/decals.rs` placing decals the core lists per cell (`map/src/town/dress.rs`). Fixed
  when: kerbs, yards and pub fronts carry stains in the shots, at under 0.5 ms at `centre-street`.
- [ ] **GP13 Indoors lit like indoors.** Reflection probes and irradiance volumes do not run on
  the web. Scenario `warehouse`. Code: `webgpu/src/sky.rs` (swap the camera's environment map for a
  captured, filtered cubemap when `indoor` is up). Fixed when: the warehouse's racking and floor
  stop reflecting the sky in the `warehouse` shots.

Long term (months):

- [ ] **GP14 Lighting baked into the procedural town.** Per-vertex sky visibility and one bounce,
  computed when a cell is built, and coarse per-cell probes for moving things. Scenarios `estate`,
  `backyards`, `night`. Code: `map/src/town.rs`, `map/src/meshgen.rs` (a vertex colour channel),
  both clients' materials. Fixed when: closes, yards and alleys show shade and bounce in both
  clients, at no extra per-frame cost.
- [ ] **GP15 The simulation in a worker.** Bevy is single-threaded in the browser. Code:
  `executor-wasm/main.js`, `core/src/js.rs`, `core/src/app.rs` (the core in a Web Worker with its own
  wasm instance; scene changes through a SharedArrayBuffer; the page served cross-origin isolated).
  Spot `fair-crowd`, `centre-street` with `--profile`. Fixed when: the core's simulation no longer
  appears on the main thread's profile and the main thread's frame drops by that much.
- [ ] **GP16 GPU-driven culling when wgpu allows it.** Bevy's GPU culling needs immediates (Chrome
  ships them in 149–150; wgpu 30 does not map them) and 12 storage textures per stage (Chrome on the
  Studio reports 8). Watch item: re-check at each Bevy upgrade. Fixed when: the probe shows indirect
  draws (`indirect` > 0 in the pass table) and `centre-street`'s wasm ms falls.

Harness:

- [ ] **GP17 Per-pass GPU time on a quiet machine.** The probe's per-pass timestamps overlapped and
  were inflated while other agents shared the GPU (a 9 ms frame summed to 70 ms of passes at night).
  Run `gpuprobe.mjs --repeat 3` with nothing else on the Studio and check whether the pass times then
  add up to the GPU span; if not, report passes only as a ranking. Fixed when: the report's GPU table
  is taken on a quiet machine and its caveat updated.
