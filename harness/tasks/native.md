# Native build (a stand-alone macOS program beside the web build)

**Read `docs/NATIVE.md` first.** It has the research, the spike, the Xbox verdict (not
realistic) and the choice: option C. The web build stays the dev and harness target. A native
build is added as a release target. Every part of the page ported to Rust is then used by the web
build too, so the two converge on one shell (option A) and no UI is kept twice.

**Before you start.** N1–N3 decide whether the rest is worth doing. Get the author's go-ahead
after N3, and answers to the open questions in `docs/NATIVE.md` section 10.

**Rules for every task.**
- No cargo on the laptop. Build on the Studio in your own slot:
  `CAG_SLOT=<yours> harness/remote.sh sh 'cd webgpu && cargo build --release --bin chore_native'`.
- The wasm build must keep building and `node hw.mjs run smoke` must pass. Anything native-only
  goes behind `cfg(not(target_arch = "wasm32"))`.
- The core's tests and the told golden must not change unless a task says so. In fixed-step mode
  (`?auto=test`) everything stays synchronous.
- Measure the native build with the window drawn at 1280×720 and one pixel a point, as the page
  draws a Retina window (`webgpu/src/screen.rs`).

Measure first:

- [ ] **N1 Run the spike on a Mac with a screen.** The spike (`webgpu/src/bin/native.rs`,
  `docs/NATIVE.md` section 4) builds on the Studio. Run it on the Studio's own display and on the
  MacBook Air: `cd webgpu && cargo run --release --bin chore_native`. Fixed when: the town is
  drawn as it is in the web build at the start (Garth Road, noon). Shot: a screenshot of each
  beside `out/webgpu/smoke/` at the same spot. Also fix the one shader error the spike logs.
  The environment-map helpers in `fire.wesl`, `character.wesl`, `paint.wesl` and
  `reflect.wesl` branch on `MULTIPLE_LIGHT_PROBES_IN_ARRAY` alone; also require
  `ENVIRONMENT_MAP`, and return no sky light without it. Check the web build's `materials` and
  `fire` scenarios after the fix. The log must then show no `pipeline_cache` errors.
- [ ] **N2 Native against web, on the Air.** Add three things to the spike:
  - a frame-time log (Bevy's `FrameTimeDiagnosticsPlugin`, plus a per-frame CSV of the slowest
    frames);
  - `CAG_QUERY` support for `tp` (`hw.dbg`'s start override), so it can stand at gpuprobe's
    spots;
  - a scripted drive, using the `?auto=drive` hook's keys.

  Run it at `centre-street`, `high-street-night` and `fair-crowd`, and on a 60 s fast drive down
  the High Street and the bypass. Run the web build the same way (`gpu/gpuprobe.mjs`, and the
  same drive with `--uncapped`). Fixed when: `docs/NATIVE.md` has a table of mean frame, 99th
  percentile frame and the count of frames over 33 ms for both builds on the Air.
- [ ] **N3 Decide.** With N2's numbers, write in `docs/NATIVE.md` whether native is clearly
  smoother on the Air (fewer hitches over 33 ms when driving, not only a better mean). If it is
  not, close N4 onwards and move the effort to the web build (`gpu.md` GP8, GP15, N7 alone).

The seam:

- [ ] **N4 The host as a trait.** `core/src/js.rs` is a set of free functions with a wasm and a
  no-op body. Make it a `Host` trait (input, HUD and panels, sound, persistence, harness) with
  three implementations:
  - the page (wasm, as now);
  - the test recorder (the told stream);
  - native (Bevy resources).

  Keep the function names, so `the_page_bridge_agrees_with_main_js` still checks the page. Fixed
  when: the told golden is byte for byte the same, smoke passes, and the native spike runs
  through the trait.
- [ ] **N5 Saves and settings.** Add a `Store` behind the host: localStorage on the web,
  `~/Library/Application Support/Chore-A-Gry/` natively (the `directories` crate). The settings
  (`quality`, `tex`, `dpr`/`mpix` as a render scale) come from a file natively and from the
  address on the web. Fixed when: a native save is written, survives a restart, and the scenario
  `reload` (the web save) still passes.
- [ ] **N6 Input natively.** Add keyboard, mouse (cursor grab), wheel and the `js::KEYS` table on
  Bevy's input. Add an Xbox controller through `bevy_gilrs`, with a mapping table beside
  `js::KEYS`. Do the same for the web (the page's Gamepad API), so both builds take a pad.
  Fixed when: the native build is playable on foot, in a car and on the trap, with keys and with
  a pad.

Threads:

- [ ] **N7 Town cells off the frame.** `World::ensure` (`map/src/world.rs`) builds cells inside
  the frame. Build each cell's `Parts` as a task (Bevy's `AsyncComputeTaskPool` natively; on the
  web, keep it in the frame until GP15), and hand them over when done. In fixed-step mode and in
  tests, wait for the task in the same frame. Fixed when:
  - `a_cell_generated_twice_is_identical` and the told golden hold;
  - scenario `boundaries` passes;
  - N2's fast drive on the native build has no frame over 33 ms from cell building (log which
    frames got cells).

The shared shell (Bevy UI, one crate used by both builds; check N9 before switching the web
build over):

- [ ] **N8 The shell crate.** Add `shell/`: a Bevy plugin, with no web types, holding the UI and
  the audio. The HUD JSON (`App::hud_json`) and the panels' JSON become typed structs in the
  core, with serde-free parsing kept in the core as now. Ship two OFL fonts, credited in
  `CREDITS.md` (a condensed sans for the HUD, a serif for the day card and the paper). Fixed
  when: the native build shows health, cash, heat, weapon, the speedometer and the prompt.
- [ ] **N9 What a Bevy UI HUD costs on the web.** Turn on N8's HUD in the web build behind
  `?hud=rust`. Run `gpu/gpuprobe.mjs` at `centre-street` and `fair-crowd` with and without it on
  the Air. Fixed when: the cost in wasm ms is written here. Under 0.5 ms: the web build moves
  onto the shell part by part (N10–N13 each delete their main.js part). Over: the web build keeps
  the HTML until the cost is cut, and the native shell is the only Rust UI for now. Note that
  duplication in the task you are working on.
- [ ] **N10 The map.** Draw the small round map and the big map (`M`) from `places` and the blips.
  Bake the roads into an image per zoom; draw the blips and the arrow live. Fixed when: scenario
  `new-aerial`'s big-map shot matches the page's.
- [ ] **N11 The panels.** Port the job panel, the board list, the result banner and destination
  marker, the fight panel, and the stealth marks. Port `layoutHud` and `hud_overlap`. Fixed when:
  scenario `hud-layout` passes on the shell (`hud_overlap` is `none` at every size).
- [ ] **N12 The story's page.** Port the letterbox, fade, titles, and the subtitles with
  Romanes words as `[[word|gloss]]` (highlighted, glossed until known). Also the choices, the
  objective, floating labels, the wordbook and the day card. Fixed when: a scene from `story/`
  reads the same in both builds. `node harness/story.mjs` and `cutscenes.mjs` still pass on the
  web build.
- [ ] **N13 Sound.** Port main.js's WebAudio graph, node for node, onto the `web-audio-api`
  crate natively:
  - the engine (two saws, sub, exhaust noise, gearbox), tyre squeal, sirens, helicopter, guns,
    screams, hooves, two-strokes;
  - the busker's plucked-string stand-in, the match crowd, the soft clocks;
  - the radio's broadcast by the clock, the pub-door muffling, the captions.

  Play voice takes and music (Opus) and give `voicePos` from the playing take. Fixed when:
  - `mouth.mjs` measures the same lip sync on the web build;
  - the native build plays a scene's takes with the mouth in time;
  - the radio's snapshot fields (`radio_*`, `score_*`) come from the shell with the same names.

Shipping:

- [ ] **N14 A macOS app.** `cargo-packager` builds `Chore-A-Gry.app` with the assets in
  `Contents/Resources/`: one texture family (BC), not the PNG copies. Add an icon and a `.dmg`.
  Sign ad hoc unless the author joins the Apple Developer Program, in which case use Developer ID
  and notarise (`docs/NATIVE.md` section 7). Fixed when: the `.dmg` opens and plays on the Air
  from a fresh user account.
- [ ] **N15 Windows and Linux (only if the author asks).** Build them with DX12/Vulkan and the
  `x11`/`wayland` features. Check whether the goldens hold off macOS (`libm` differences,
  `docs/NATIVE.md` section 3). Fixed when: smoke-equivalent play works on a Windows PC.
- [ ] **N16 The harness against the native build.** A `harness` cargo feature opens a local
  socket. It speaks `lib/snap.mjs`'s calls (`cmd`, `snapshot`, keys, mouse, `clock`, `shot`
  through Bevy's `Screenshot`). `hw.mjs --native` starts the program and connects. Fixed when:
  `node hw.mjs run smoke --native` passes on the Studio.
