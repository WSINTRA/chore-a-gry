# A stand-alone native build: what it would take

Research and a spike, 2026-11-27. Asked because the game stutters while driving fast on the
author's MacBook Air, and if a browser is too heavy for it, what would a native program need?
The tasks are in `harness/tasks/native.md` (N1 to N16).

## In plain English (for the author)

1. **The 3D part already runs natively.** With about 170 lines changed behind `cfg` flags, the
   Bevy client builds for macOS and opens a window with the town drawn on Metal (section 4). The
   simulation, the story and the animation are in `chore_core` and `chore_map` and need nothing.
2. **The page is the hard part.** Everything the player sees *around* the 3D picture is in
   `executor-wasm/main.js` (about 1,580 lines), `index.html` and `styles.css`: the HUD, the map,
   the menus and title screen, the job board, the subtitles and choices, the wordbook, the radio,
   the voice and music player, and all the synthesised sound. A native build has to have all of
   that rebuilt in Rust. That is most of the work: about 15 to 25 agent-days.
3. **Native would help the stutters more than the average frame.** On the Air the GPU is already
   busy for 13 to 31 ms a frame at 720p. Native Metal makes the GPU's own work only a little
   cheaper. What native fixes is the CPU side: real threads, no JavaScript call per draw, and
   town cells built off the main thread. Those are where hitches come from when driving fast.
4. **The Xbox One S is not a realistic target.** See section 6. In short: Dev Mode runs UWP
   apps only, Rust's UWP target is tier 3, winit has no UWP backend, and nobody has shown Bevy
   running there. Its Edge browser has no WebGPU. A game this heavy would also be far beyond a
   2016 console GPU in a UWP sandbox.
5. **Recommendation: option C, then grow into A.** Keep the web build as the harness and
   reference target. Add a macOS build as a release target. Move the page's features into Rust
   one at a time, starting with the ones that are pure data (saves, input table, settings), so
   that both builds share them. Do not drop the web: the harness, the goldens, Playwright, the
   cut-scene videos and the patrols all depend on it.
6. **Before spending the 15 to 25 days, measure.** Task N2 runs the native spike and the web
   build at the same spots on the Air (both GPU-bound and the driving stutter). If native is not
   clearly smoother there, optimise the web build instead (GP8, GP15, cell budgets).

## 1. What in `webgpu/` is tied to the web

Very little. Before the spike, the whole client crate was behind `#![cfg(target_arch =
"wasm32")]`, but the parts that actually touch the browser are:

| Where | What | Native replacement |
| --- | --- | --- |
| `assets.rs` | `fetch()` of `assets/…` and `assets-webgpu/…` through `web_sys`, results into a thread-local inbox | `std::fs::read` on a reader thread (done in the spike), or a packed bundle |
| `lib.rs` `Quality::from_page`, `mats::choose_family` | `?quality=`, `?tex=` from `location.search` | command line or a settings file (spike: `CAG_QUERY`) |
| `lib.rs` `load_step` | `js_sys::Date::now()` for the 10 ms loading slice and timings | `std::time::Instant` (done) |
| `screen.rs` | caps `devicePixelRatio` by patching it in JavaScript before winit reads it | `WindowResolution::with_scale_factor_override`, or a render-target scale (spike: 1.0) |
| `lib.rs` `boot`/`main` | `#[wasm_bindgen]` entry points; `main` is the title screen's PLAY click | `cfg_attr`, a native `main()` (done) |
| `Cargo.toml` | Bevy features `web`, `webgpu`; `wasm-bindgen`, `js-sys`, `web-sys` | target-specific dependencies (done); `multi_threaded` natively |

Everything else (`mirror.rs`, `mats.rs`, `sky.rs`, `lights.rs`, `surfaces.rs`, `grass.rs`,
`fire.rs`, the `.wesl` shaders, `character.rs`, `grade.rs`) is plain Bevy and compiled for
macOS unchanged.

The real coupling is in the core: `core/src/js.rs` is the bridge to the page. It has about 30
functions. Off the web it already has no-op versions (the unit tests and the told golden use
them). So a native build compiles, but nobody hears the sounds, sees the HUD or presses keys.

What the core tells the page, by kind:

- **Input in:** `keys`, `pressed`, `mdx`, `mdy`, `wheel`, `active`, and the key table
  (`keyTable`, `js::KEYS`). The page maps keyboard codes to the game's bits (`KEYNAMES`).
- **HUD out:** `hud` (JSON every frame: health, armour, cash, heat, weapon, speed, prompt,
  district, street, map blips), `toast`, `big`, `hurt`, `places` (the map's roads, once), and
  `panel(name, json)` for each feature's panel (job, fight, story, radio, busker, garden,
  clocks).
- **Sound out:** `sfx`, `sfxAt`, `audio` (engine, siren, helicopter, skid), `hooves`, `motos`,
  `voice`, `voicePos`, `music`, and per-frame levels for the radio, busker, garden and clocks.
- **Persistence:** `save`, `load` (localStorage, key `chore-a-gry-save-v1`).
- **Harness:** `cmd`, `snapshot`, `clock`, `fixedStep`, `dbg`, `commands`, `ready`, `loading`.

This is a good seam. It is narrow, it is already data (strings and JSON), and two tests keep it
honest: `the_page_bridge_agrees_with_main_js` and `the_key_table_covers_every_key`. A native
build swaps what is on the far side of it, not the game.

## 2. What each page feature needs natively

The page is about 1,580 lines of JS, 120 of HTML and 240 of CSS. By part, with a native plan and
an estimate in agent-days:

| Page part (main.js) | Native in Rust | Days |
| --- | --- | --- |
| Input: `KEYNAMES`, pointer lock, mouse, wheel, auto-drive hooks | Bevy `ButtonInput<KeyCode>`, `AccumulatedMouseMotion`, `CursorGrabMode::Locked`; the same `js::KEYS` table. Gamepad: Bevy's `bevy_gilrs` (Xbox pads on macOS, Windows, Linux) | 1–2 |
| HUD: health and armour bars, cash, heat stars, weapon, speedometer, prompt, district and street names, vignette | Bevy UI (`bevy_ui`, `bevy_text`), driven by the same `hud` JSON parsed into a struct | 2–3 |
| `layoutHud`: the boxes placed round each other at any window size, `hud_overlap` | Bevy UI flexbox does most of it; the overlap check is a small system over node rects | 1–2 |
| Map: small round map and big map (canvas 2D drawing of roads, districts, water, blips) | Draw it once into an image per zoom (the roads do not move), or as `bevy_ui` image plus a few markers; or the 2D lines as a mesh in a second camera | 2–3 |
| Job panel, work board list, result banner, destination marker | Bevy UI | 1–2 |
| Fight panel, stealth marks round the centre | Bevy UI | 1 |
| Story: letterbox, fade, titles, subtitles with Romanes words highlighted and glossed (`[[word\|gloss]]`), choices, objective, floating labels, wordbook, the day card | Bevy UI with rich text spans (`TextSpan` per word, colour per kind) | 2–3 |
| Title screen, controls page, credits link, reset, loading bar | Bevy UI; credits from `CREDITS.md` | 1–2 |
| Audio: the WebAudio graph (engine with two saws, a sub and exhaust noise through a filter and a gearbox model, tyre squeal, sirens, helicopter, guns, screams, hooves, two-strokes, the busker's Karplus–Strong guitar, the match crowd and commentary, the soft clocks) | The `web-audio-api` crate (a Rust port of the WebAudio API on `cpal`) lets main.js's graph be ported almost node for node. Or `fundsp` for synthesis with `kira` for files. Bevy's own `bevy_audio` (rodio) is too thin for live synthesis | 3–5 |
| Voice and music: `<audio>` elements, `voicePos` for the lips, ducking | `kira` or `web-audio-api` playing the Opus takes; `voicePos` from the playing handle's position | 1–2 |
| Radio: the station by the clock, pub-door muffling, captions | Port as is onto the same audio graph (a low-pass for the pub door) | 1–2 |
| Saves: localStorage | A file in the user's data folder (`~/Library/Application Support/Chore-A-Gry/save.txt`), through a small `Store` trait the web build implements with localStorage | 0.5 |
| Settings: `?quality`, `?tex`, `?dpr`, `?mpix`, `?story` | A settings file and a menu page | 1 |
| Window | Bevy `Window`: full screen toggle, vsync (`PresentMode::AutoVsync`), resolution scale | 0.5 |

Text and fonts: the page uses system fonts (Avenir Next Condensed, Georgia). Bevy needs font
files, so ship two open-licensed ones (a condensed sans and a serif under the SIL OFL, credited
in `CREDITS.md`). The in-world sign lettering (`chore_map::signfont`) is geometry in the core and
needs nothing.

Total for the shell: **about 15 to 25 agent-days**, the spread being the audio and the map.

### Where the shared UI should live

If the shell is ported, it should be ported **once**, into a new crate (say `shell/`, Bevy UI,
no `web_sys`), used by both the native and the web build. Two UIs (HTML for the web, Bevy UI
for native) would double every HUD change, every story feature's panel and every layout fix. The
maintenance review already counts duplicated lists as the main cost (docs/MAINTENANCE_REVIEW.md).

The catch: on the web, Bevy UI is drawn by the same single wasm thread that is already the
bottleneck (about 2 µs a draw, `harness/tasks/gpu.md`). A HUD in Bevy UI adds perhaps 50 to 150
UI nodes and some text layout each frame. The HTML HUD costs the browser's compositor instead,
off the wasm thread. So moving the web build to the Rust UI could make the web frame slightly
worse. Measure it (N9) before switching the web build over.

egui is the other choice. It is quick for debug panels and settings, but its look is hard to
make match the game's styled HUD. Use it only for a developer overlay.

## 3. Threads, stutter and determinism

### What native threads buy

Bevy natively runs with `multi_threaded` task pools and *pipelined rendering*: the render world
(extract, prepare, queue, encode) runs on another thread, one frame behind the main world. The
GPU report (`harness/tasks/gpu.md`) found that where much is drawn the frame is the CPU's: about
2 µs a draw on wasm's single thread, for about 2,000 draws in the town centre. The game's own
simulation and posing are about 2.6 ms of it.

Natively, the costs change like this:

- **The render world's CPU cost:** no JS call per WebGPU call, no Dawn validation in another
  process, and it runs in parallel with the simulation. Expect roughly 2 to 4 times less CPU
  time per draw. It also overlaps with the main world. This is the biggest gain.
- **The simulation (`App::frame`):** the same code at native speed. Wasm runs at about 1.3 to
  2 times native. It stays on one thread unless moved.
- **Town cells:** `World::ensure` builds new 80 m cells synchronously inside the frame, under a
  budget of cells per call (`map/src/world.rs`). Then `Render::sync_cells` turns them into nodes,
  and the mirror turns those into Bevy meshes, all in the same frame. When driving fast several
  cells come in a short time. **This is the likeliest source of the driving stutter.** Natively,
  a cell's `Parts` (plain data, no engine types) can be built on a worker thread and handed over
  when ready. Bevy's `AsyncComputeTaskPool` is the place.
- **Mesh and texture uploads:** native wgpu writes buffers directly. In the browser each upload
  is copied through JS into the GPU process.
- **Shader pipelines:** Chrome compiles WGSL through Tint to MSL, and a pipeline first seen
  mid-drive can hitch. Natively, naga compiles to MSL and Metal caches compiled shaders on disk
  between runs, so second runs are smoother.
- **The GPU's own work:** shading, shadows, SSAO, TAA and bloom cost about the same on native
  Metal. On the Air, GPU busy was 13 to 31 ms at 720p. **Native does not fix a GPU-bound frame.**
  Quality settings, `GP8` and the resolution cap do.

So, roughly:

- the steady frame rate on the Air might improve by 0 to 20% where it is GPU-bound and by 30 to
  60% where it is CPU-bound;
- the hitches from cell building and uploads can be mostly removed, but only after the cell
  generation is moved to a thread (N7). That is a core change, and the web build can share it
  through GP15's worker, with more effort.

### Threads on the web, for comparison

Bevy on the web is still single-threaded by default
([bevy #4078](https://github.com/bevyengine/bevy/issues/4078), open, last progress 2026-02-02).
The Bevy CLI has an experimental multithreaded web build since 2025-08. It needs nightly Rust,
`build-std` and cross-origin isolation headers on the server. That is GP15's route, and it is
experimental. Natively the same threads come with no extra work.

### Memory

wasm32 is limited to 4 GB of linear memory. In practice Chrome tabs get into trouble well before
that. Chrome has shipped wasm Memory64 since version 133 (2025-02), but Rust's and Bevy's
support for `wasm64` is not something to build on yet. Natively there is no such limit. The
game today fits, so this is headroom, not a fix.

No published measurement compares Bevy or wgpu frame times natively and in a browser. The
"2 to 4 times" above is an estimate from the per-draw cost the probe measured and the work
native skips. N2 measures the real number.

### Determinism, the goldens and the told stream

The goldens (`core/src/app/golden/`, the told stream in `core/src/app/tests/told.rs`) run the
core natively already, single-threaded, with no client. Native threads in the *client* do not
touch them. Threads in the *core* would. Rules to keep them steady:

1. **Cells: content is a function of the cell's key**, which the test
   `a_cell_generated_twice_is_identical` already pins. Only *when* a cell arrives would change.
   In fixed-step mode (`?auto=test`, the harness) and in the tests, generate synchronously
   (join the task in the same frame). Async only in play. The told stream and the snapshots then
   stay frame-exact.
2. **The simulation stays one ordered step** (`app/systems.rs`'s `STEPS` order). Do not split
   `Sim::step` across threads. Parallelise inside a phase only where the phase's output does not
   depend on order (for example, posing far crowds). Use a seeded RNG per item, not a shared one.
3. **Floating point:** x86_64 and aarch64 give the same results for IEEE `+ - * /` and `sqrt`,
   but `f32::sin`, `exp` and `powf` come from the platform's libm and can differ in the last bit
   between macOS, Windows and wasm. The goldens are blessed on the Studio (aarch64 macOS). A
   golden test run on Windows or Linux may fail by a hair. Either run the goldens only on macOS
   (as now), or switch the core to `libm` for those functions. That is a separate decision and
   not needed for a macOS-only release.
4. **The page-side state** that the harness merges into the snapshot (`radio_*`, `score_*`,
   `hud_overlap`, the busker, the garden, the clocks) is produced by main.js today. A Rust shell
   would make it, and it should produce the same field names, so that scenarios run against
   either.

## 4. The spike: the client built natively for macOS

Done in this branch. All of it is behind `cfg(target_arch = "wasm32")` / `cfg(not(...))`, and
the wasm build's code and features are unchanged.

**Changes:**

- `webgpu/Cargo.toml`: the Bevy features `web` and `webgpu`, and `wasm-bindgen`, `js-sys`,
  `web-sys` and `wasm-bindgen-futures`, are now target-specific dependencies for wasm32.
  Natively Bevy gets `multi_threaded`. There is a new `[[bin]] chore_native`. `Cargo.lock`
  gains two lines (bevy_tasks' threaded executor).
- `webgpu/src/assets.rs`: the fetch inbox is now the wasm half. A native half reads the same
  paths from `../executor-wasm/` (or `CAG_ROOT`) on a reader thread. Two small host functions
  sit there too: `now_ms()` (was `js_sys::Date::now()`) and `query()` (was `location.search`;
  natively the `CAG_QUERY` variable).
- `webgpu/src/lib.rs`:
  - The crate-wide `#![cfg(target_arch = "wasm32")]` is gone.
  - `#[wasm_bindgen]` became `cfg_attr`.
  - `screen.rs` is wasm only. Natively the window is 1280×720 at scale factor 1, like the
    page's cap.
  - A native-only `spike_shot` system takes a screenshot (`CAG_SHOT`) and logs frame times
    (`CAG_FRAMES`).
- `webgpu/src/mats.rs`: `choose_family` reads `assets::query()`.
- `webgpu/src/bin/native.rs`: sets STARTED, as the PLAY click does, then calls `boot()`.

**Result:**

- **It compiles at once.** No Bevy-on-native errors, only the core's existing warnings. A cold
  release build took 4 min 7 s and the next one 1 min 38 s.
- **It runs on Metal** (adapter "Apple M2 Ultra", `backend: Metal`). It opens the window, picks
  BC textures (natively the GPU reports BC, ASTC and ETC2), reads every model and atlas from
  disk, and builds the world. Loading took 11.8 s and 14.5 s on two runs. The machine had a
  load average of 10 to 68 from other agents' builds, so these times are not a measure.
- **The town is drawn.** A screenshot 300 frames in shows Garth Road at the start: the red
  hatch, Whinney Garth Shops, people, parked cars, puddles, sky, shadows, PBR and post-processing.
  There is no HUD, because the page is not there.
- **One shader variant fails to build:** "module `bevy_pbr::render::mesh_view_bindings` has no
  declaration `diffuse_environment_maps`", and on another run `environment_map_sampler`.
  `fire.wesl`, `character.wesl`, `paint.wesl` and `reflect.wesl` choose between the array and
  single environment-map bindings on `MULTIPLE_LIGHT_PROBES_IN_ARRAY` alone. Bevy declares both
  only under `ENVIRONMENT_MAP` too. Natively, binding arrays are available, so the array branch
  is taken in some pipeline that has no environment map (probably a prepass or shadow variant).
  The fix is to guard those helpers with `ENVIRONMENT_MAP` as well (N1). The picture above
  looks right, so the failing variant is a minor one.
- **Frame times** (mean 17–42 ms, worst up to 250 ms, standing still) are **not meaningful**.
  The Studio's load average reached 68 during the run. The window was opened from an SSH
  session, so it was not frontmost and may have been throttled by App Nap. Presentation was
  vsynced. N2 measures properly on a quiet machine and on the Air.
- **Not working natively yet:** input (`js::keys` is a no-op, so the player stands), the HUD,
  sound, saves, harness commands, and the `?tex`/`?quality` options (through `CAG_QUERY` only).

**How far from playable:** the 3D scene is there now. A playable build with keyboard and mouse
is about 1 to 2 days (N4, N6). With a basic HUD and engine sounds it is about a week (N8, N13 in
part). Everything else is the shell port in section 2.

To run it on a Mac with a screen:

    cd webgpu && cargo run --release --bin chore_native
    CAG_QUERY='quality=low' CAG_FRAMES=120 CAG_SHOT=/tmp/shot.png cargo run --release --bin chore_native

## 5. The harness against a native build

The harness drives a page: Playwright opens Chromium, calls `window.hwTest.*`, reads
`hw.snapshot`, takes screenshots, films with the screencast. Three ways to drive a native build:

- **(a) Keep the web build as the harness target.** Every scenario, the goldens, the patrol, the
  playthrough videos, `mouth.mjs` and `gpuprobe` stay as they are. The native build only gets a
  smoke check. This is free, and it is enough while the web build stays the reference.
- **(b) A debug socket in the native build** (behind a `harness` cargo feature): a small
  WebSocket or TCP line protocol, so that `lib/snap.mjs` can talk to either a page or a native
  process. The same calls: `cmd`, `snapshot`, `down`/`up`/`tap`, `mouse`, `clock`, `shot` (Bevy's
  `Screenshot` component writes a PNG). `hw.mjs --native` would start the program with
  `CAG_QUERY=auto=test` and connect. About 3 to 4 agent-days. Screenshots work, but a window must
  be open: macOS does not give Metal a surface with no window, so "headless" means an off-screen
  or minimised window on the Studio's logged-in session.
- **(c) A headless render mode** that draws to an image with no window (Bevy can render to an
  `Image` target), for CI-style runs. Harder, and not needed while (a) stands.

Recommended: (a) now, (b) when the native build becomes a release target, so its scenarios
(smoke, the HUD layout, the radio, saves) are checked.

## 6. Xbox One S in Developer Mode

**Verdict: not realistic for this game, natively or in the browser.** Sources checked on
2026-11-27.

**What Dev Mode allows.** A retail console in Dev Mode, activated with a Partner Center developer
account, runs **UWP** packages only. GDK (Win32) titles need a managed devkit through ID@Xbox.
Microsoft's resource table for UWP on Xbox
([System resource allocation](https://learn.microsoft.com/en-us/previous-versions/windows/uwp/xbox-apps/system-resource-allocation),
now archived, last updated 2024-10-30) gives these limits for Xbox One and One S:

| | UWP app | UWP game |
| --- | --- | --- |
| Memory (foreground) | 1 GB | 5 GB |
| CPU | 2–4 shared cores | 4 exclusive cores and 2 shared |
| GPU | 45% share | full share |
| Direct3D | D3D11 at feature level 10_1 only | D3D12 at feature level 11_0, or D3D11 at 10_1 |

The UWP-on-Xbox documentation has been moved to Microsoft's archive. Microsoft's own developer
news is now all about the GDK
([GDC 2026, 2026-03-11](https://developer.microsoft.com/en-us/games/articles/2026/03/gdc-2026-press-start-get-your-pc-game-ready-for-xbox-in-one-day/)).
Users report that UWP game submissions to the Creators Program closed in late 2025
([Microsoft Q&A, 2025-11-21](https://learn.microsoft.com/en-us/answers/questions/5630614/)).
Dev Mode still works for running your own builds, but UWP is the path being left behind.

**Rust, wgpu and Bevy there today:**

- **Rust:** `x86_64-uwp-windows-msvc` is tier 3. There is no prebuilt standard library, so it
  needs nightly and `-Z build-std`
  ([platform support](https://doc.rust-lang.org/nightly/rustc/platform-support/uwp-windows-msvc.html)).
- **winit:** has no UWP/CoreWindow backend. The issue has been open since 2020
  ([winit #1564](https://github.com/rust-windowing/winit/issues/1564)). The only Xbox report is
  one developer's modified Win32 backend on a *GDK devkit* (Series), never merged. He has since
  stopped. Another user could not get a simple Rust UWP app running on a Series S
  ([winit #2506](https://github.com/rust-windowing/winit/issues/2506), 2022–2024).
- **wgpu:** the DX12 back-end accepts only a Win32 window handle from `create_surface`. Its
  other surface targets include a XAML `SwapChainPanel`, but not a CoreWindow
  ([wgpu-hal dx12 instance.rs](https://github.com/gfx-rs/wgpu/blob/trunk/wgpu-hal/src/dx12/instance.rs),
  trunk, wgpu 30.0.2).
- **Bevy:** "UWP support" is open and blocked on winit
  ([bevy #8165](https://github.com/bevyengine/bevy/issues/8165)). Console support is open too,
  with maintainers noting there are no verifiable reports
  ([bevy #8161](https://github.com/bevyengine/bevy/issues/8161)).
- **Reports:** no public, verifiable report of Bevy or wgpu running in Xbox Dev Mode was found.

So a port would mean writing a UWP app shell yourself (a XAML `SwapChainPanel` hosting wgpu's
DX12 surface, input through Windows.Gaming.Input, no winit), on a tier 3 nightly target, for
an engine that does not support it. Even then, the GPU is the One S's (about 1.4 TFLOPS, older
than the MacBook Air's, and the Air is already GPU-bound at 720p), at D3D12 feature level 11_0,
under 5 GB. Weeks of unsupported platform work, for a GPU that cannot run the current renderer
well.

**The browser route.** Edge on Xbox has **no WebGPU**:

- Dawn (the WebGPU engine in Chromium and Edge) lists Xbox as "Not supported"
  ([Dawn support.md](https://dawn.googlesource.com/dawn/+/HEAD/docs/support.md)).
- In a WebView2 app on Xbox One, `navigator.gpu` exists but returns no adapter. The request has
  been open since 2023-11-09
  ([WebView2Feedback #4150](https://github.com/MicrosoftEdge/WebView2Feedback/issues/4150)).
- Edge on Xbox One supports WebGL 1 only. A Microsoft engineer said so in 2021: the browser is
  capped below the console's feature level to protect the running game
  ([webgl-dev-list](https://groups.google.com/g/webgl-dev-list/c/Kd4UaVmki-g)).

The game is WebGPU-only since the WebGL client was retired, so it cannot run there at all.

**Gamepad.** This part is fine everywhere:

- The Gamepad API works in Xbox Edge
  ([pxt-arcade #6176](https://github.com/microsoft/pxt-arcade/issues/6176)).
- Natively, `gilrs` (Bevy's `bevy_gilrs`) reads Xbox pads on Windows (Windows.Gaming.Input),
  macOS and Linux ([gilrs docs](https://docs.rs/gilrs/latest/gilrs/)).
- An Xbox controller on the Mac is the practical way to get "console feel".

**What is realistic:** an Xbox controller on the Mac build (native or web), and the author's
Mac or a PC on the TV. If a console release ever became a goal, it would mean the GDK through
ID@Xbox on Series hardware (Bevy has no public support for that either). It would not mean
Dev Mode on a One S.

## 7. Packaging and signing on macOS

- **App bundle:** `cargo-packager` (or `cargo-bundle`) makes `Chore-A-Gry.app` with an
  `Info.plist`, an icon and the assets inside `Contents/Resources/`. The assets are about 370 MB
  (`game/assets` 167 MB and `game/assets-webgpu` 199 MB). Natively, only one family of textures
  is needed (BC or ASTC; Apple silicon samples both). Dropping the PNG copies of the maps and the
  other family roughly halves that.
- **Universal binary:** build `aarch64-apple-darwin` and `x86_64-apple-darwin` and `lipo` them,
  or ship Apple silicon only (every Mac the author has is Apple silicon; Intel Macs lack the GPU
  for the game anyway).
- **Signing and notarisation:** for others to open it without a fight, it must be signed with a
  Developer ID certificate and notarised. That needs the Apple Developer Program (99 USD a year),
  even for a free game. Without it, an ad-hoc signed app is blocked by Gatekeeper. Since macOS 15
  (Sequoia) the old Control-click → Open bypass is gone. The user must allow it in System
  Settings → Privacy & Security after the first attempt ("Open Anyway", often with an admin
  password), or remove the quarantine flag from the Terminal
  ([Apple, 2024-08-06](https://developer.apple.com/news/?id=saqachfa);
  [Developer ID](https://developer.apple.com/developer-id/)). For friends and testers that is
  workable. For a public download it is not.
- **Tools:** `cargo-packager` (crabnebula, active; DMG output) and `cargo-bundle` (active) both
  make the `.app`. Notarisation is `xcrun notarytool submit` after signing.
- **Distribution:** a `.dmg` or `.zip` on itch.io or GitHub Releases. itch.io also hosts the web
  build, so both can sit on one page.
- **Windows:** an `.exe` and a folder. SmartScreen warns about unsigned programs until they
  build up reputation. A code-signing certificate costs money. Bevy and wgpu run on DX12 or
  Vulkan.
- **Linux:** Vulkan. Ship an AppImage or a tarball. The one extra is `x11`/`wayland` Bevy
  features.

## 8. The options

### (A) One Bevy client with web and native back-ends, the page shell ported to Rust UI

- **Effort:** about 25 to 35 agent-days. That is the shell (15 to 25), the host seam (2), the
  harness socket (3 to 4), packaging (2), and moving the web build onto the Rust UI and
  re-checking every HUD scenario (3 to 5).
- **What breaks:** for a while, everything main.js does. The HUD scenarios (`hud-layout`,
  `radio`, `radio-story`, `fight-feel`), `hwTest.layout`, the page's snapshot fields, and the
  `the_page_bridge_agrees_with_main_js` test all need their Rust equivalents. Playwright still
  drives the web build. Only the HUD is now drawn into the canvas, which screenshots capture
  just the same.
- **Maintainability:** best in the end, with one UI and one audio graph. main.js shrinks to the
  loader and the harness bridge.
- **Story and voice risk:** medium during the port. The subtitles with glossed Romanes words,
  the choices, the voice takes with `voicePos` driving the lips, and the ducking all move.
  `mouth.mjs` and the story pipeline's scenarios are the check.
- **"Too heavy":** solves the CPU side natively. On the web it may cost a little (the UI on the
  wasm thread; measure, N9).

### (B) Native only, drop the web

- **Effort:** about 20 to 30 agent-days, plus rebuilding the whole harness around a socket or
  headless mode (another 5 to 10). Every runner (`hw.mjs`, `patrol.mjs`, `playthrough.mjs`,
  `cutscenes.mjs`, `mouth.mjs`, `gpuprobe`, `title.mjs`) is built on Playwright and a page.
- **What breaks:** the harness, the filming, the playthrough videos (the screencast), the
  `?auto=` hooks. Also distribution: no more "open a link and play". Every player has to
  download, and on macOS that means the signing problem above.
- **Maintainability:** one target, but the tooling the project leans on hardest has to be
  rewritten first.
- **Story and voice risk:** high. The pipeline's checks run through the page.
- **"Too heavy":** the same as A natively. Not recommended.

### (C) Web stays the dev and harness target; native as a release target

- **Effort:** a playable macOS build with a minimal Rust HUD is about 8 to 12 agent-days. That
  covers input, a basic HUD, audio files for voice and music, saves, settings, and packaging.
  Then feature parity grows task by task.
- **What breaks:** nothing on the web. The native build lags the page until each part is ported.
- **Maintainability:** risky if the native shell becomes a second copy of main.js. To avoid
  that, every part ported to Rust must then be *used by the web build too*, so that C converges
  on A one feature at a time. Pure-data parts go first: saves through a `Store` trait, the key
  table, settings, the radio's schedule, and the HUD's JSON parsed into typed structs in the
  core. The visual parts follow once N9 says Bevy UI is affordable on the web.
- **Story and voice risk:** low. The story pipeline keeps running on the web build, as now.
- **"Too heavy":** the native build answers it for the author's machines as soon as it is
  playable. The web build keeps its own optimisation track (GP8, GP15).

### Native versus optimising the web build

| Cost on the Air | Web, optimised | Native |
| --- | --- | --- |
| GPU shading (13–31 ms at 720p today) | the same; reduced by quality and resolution | about the same |
| Render world CPU (about 2 µs a draw, single thread) | GP8 (fewer draws), GP16 (GPU culling, when Chrome and wgpu allow it) | 2 to 4 times cheaper, and on its own thread |
| Simulation and posing (about 2.6 ms) | GP15: a worker, with SharedArrayBuffer and cross-origin isolation; hard with Bevy on the web | its own thread, or parallel inside phases |
| Cell building hitches | smaller per-frame budgets; a worker (GP15) | a task pool (N7) |
| Uploads and pipeline compiles | ahead-of-time warm-up behind the loading bar | direct, with a shader cache on disk |
| Memory | 4 GB wasm32 limit | none in practice |

The web route can close maybe half the gap with a lot of effort (GP15 is weeks). Native gets
most of it at once on the CPU side, but none on the GPU side.

## 9. Recommendation

**Option C, converging on A.**

1. First measure (N1 to N3): run the spike against the web build on the Air at the gpuprobe
   spots and on a fast drive. If native is not clearly smoother, stop and optimise the web build.
2. If it is, make the core's host seam a Rust trait (N4), so the web and native back-ends are
   two implementations of one interface, not `cfg` blocks in `js.rs`.
3. Move cell generation onto a task (N7). It is synchronous in fixed-step mode, so the goldens
   hold. It helps the native build at once and prepares GP15 for the web.
4. Build the shared shell crate in Bevy UI, one part at a time, behind the trait (N8 to N13).
5. Package for macOS (N14), and only then consider Windows and Linux (N15).
6. Leave the Xbox aside (section 6).

## 10. Open questions for the author

1. Is the goal "smooth on my Air", or "a downloadable game for other people"? The first needs
   no signing. The second needs the 99 USD a year Apple Developer Program, or players clicking
   through Gatekeeper's warnings.
2. Should the web build stay the main way to play, with the native build for those who want it?
   Or is the web build only for the harness from now on?
3. Is it acceptable for the web build to draw its HUD into the canvas (Bevy UI) instead of
   HTML, if that costs a little frame time, for the sake of one UI?
4. Is the Xbox a wish or a requirement? If a requirement, it needs a different engine path (C++
   or a UWP-capable stack), well outside this codebase's direction.
5. Windows and Linux: wanted for players, or macOS only for now?
6. Fonts: are OFL fonts acceptable as stand-ins for Avenir Next Condensed and Georgia, which
   cannot be shipped?
