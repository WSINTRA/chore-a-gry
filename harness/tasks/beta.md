# The public beta

Everything to do before the first public beta, each with its state: **done** (here, with what was
done), **done elsewhere** (another task's), **author** (only the author can do it), **open**
(work still to do). The beta is a set of static files on a small VPS (Nginx); about ten players a
month would be a good start. Ids B1, B2, ... never change.

The page's beta pieces are `executor-wasm/beta.js` (+ `beta.css`), the controls `controls.js`,
the two settings to fill in `executor-wasm/config.js`. Their checks:
`node harness/browsers.mjs pages` (shots and `report.json` in `harness/out/browsers/pages-<browser>/`);
what a browser gives the game and what the game uses of it: `node harness/browsers.mjs probe
[--browser firefox]`.

## Before the first tester

- [x] **B1 The music's and the voices' licence (decided by the author, 2026-11-27).** The music
  (both EPs, the story's cues, the busker's set) and the voice recordings are original work by the
  author, dedicated to the public domain under CC0 1.0
  (https://creativecommons.org/publicdomain/zero/1.0/). Recorded in `CREDITS.md` and `game/assets/CREDITS.txt` (the credits screen). The code, the story
  and the art keep their terms. The blocker is cleared; the one item of the audit still open is
  the copied angloromani.com word list, before the repository is made public (below).
- [x] **B2 Fill in `executor-wasm/config.js` (done here, 2026-12-01).** `FEEDBACK`:
  `mailto:will@formasimplex.com` — "Send feedback" opens the player's mail app, the build's version
  in the subject (no blank tab). The title screen also says the game is open source (MIT), pull
  requests welcome at https://github.com/WSINTRA/chore-a-gry. `BETA`: the beta's number (1). The
  build stamps the commit and its date beside it. Checked by `browsers.mjs pages`.
- [ ] **B3 The representation read-through (author, then a Romani reader).** `docs/STORY.md` rule
  6: "Before release, have Romani readers and speakers review the script, the voices and the
  history." For a beta: the author reads every scene a tester can reach against rules 1-5, and, ideally, someone from the Romani community reads the script and
  the Romanes (story/words.txt, the Lav wordbook's spellings). Open question 5 in STORY.md (who
  reviews, and when) is still open. If a Romani reader cannot be found before the beta, say in the
  testers' note that the review is still to come and ask for comments on it.
- [ ] **B4 The unrecorded lines (author).** 18 takes are not recorded, all in scenes whose lines
  are still drafts: `scramblers` (12: Dazza, Kev, Shaun) and `ride-along` (6: the trap's driver
  and his wife). Scripts: `voice/scripts/scramblers.txt`, `ride-along.txt` (and by actor in
  `voice/scripts/_by_actor/`). Either record them (then `harness/remote.sh lipsync`) or ship the
  beta with those scenes silent and subtitled, and say so in the known issues.
- [x] **B5 A browser that cannot run it is told so (done here).** Before the big download the
  page asks for an adapter and checks what the game needs of it (`beta.js` `preflight`, `NEEDS`);
  if WebGPU is missing, no adapter is offered (or asking fails), or the adapter falls short, a
  page in the title's colours says what is wrong, what to try in this browser (by browser and
  system), which browsers run it, with Copy debug info and Send feedback, and no stack trace. The
  same page comes up if the game panics, fails to download or loses the GPU while playing
  ("The game has stopped": reload). `?unsupported=nogpu|noadapter|short|panic` shows each.
  Checked by `browsers.mjs pages`: no `navigator.gpu`, `requestAdapter` giving null and failing,
  a short adapter, a panic; the wasm is not downloaded in the first four.
- [x] **B6 The version (done here).** "Beta 1 · <commit> · <date>" small at the foot of the title
  screen and the pause menu, in the debug info, on the "cannot run" page and in the credits;
  `node harness/hw.mjs build` writes it to `executor-wasm/pkg-webgpu/version.json` (from git, or
  from `CAG_GIT`, which `remote.sh build` passes: the build machine has no `.git`); `+` after the
  commit means built with uncommitted changes. `BETA` is in `config.js`.
- [x] **B7 Feedback and debug info (done here).** "Send feedback" and "Copy debug info" on the
  title screen, the pause menu and the "cannot run" page. The debug info goes to the clipboard
  only (or a box to copy by hand where the browser will not allow it, e.g. plain http): version,
  time, browser and system, user agent, WebGPU, the adapter (vendor, architecture, device,
  description), the backend (Metal / Direct3D 12 / Vulkan, from the system), its features and
  the limits the game needs, quality and the page's settings, window, screen and pixel ratio, the
  frame-time overlay's counts if it has been up (PF5: mean, 1% low, worst, frames over 50 and
  100 ms, the last hitches and their causes), where he is (district, street, position, in a
  vehicle), the story (scene, scenes done, the line on screen, the job), the save's size, the last
  eight errors (console errors, uncaught errors, WebGPU validation errors). Feedback must be on
  https for the clipboard (B13).
- [x] **B8 Saves to a file and back (done here).** "Export save" downloads
  `chore-a-gry-save-<date>.txt` (three header lines and the save); "Import save" takes such a file
  (or a bare save), checks it (`beta.js` `checkSave`), says what it would replace with what
  (money, jobs, scenes), asks, keeps the old one aside (`<key>-before-import`) and reloads on it.
  A save that is not one (at start-up) is put aside (`<key>-unreadable`) and the game starts fresh,
  with a note on the title screen; old saves (v1 from before the story and the gang) still load.
  Checked by `browsers.mjs pages`.
- [x] **B9 Credits in the game (done here).** "Credits" on the title screen and the pause menu
  (and the old "Credits" link) opens a screen with `game/assets/CREDITS.txt`, which now names
  the music, the Romanes sources, the Blend Swap models (with what was changed), the Poly Haven and
  ambientCG textures, the software, Blender and Rhubarb, and links `THIRD-PARTY.txt` (the
  notices of the ~330 Rust libraries in the wasm, made by `tools/notices/notices.mjs`).
- [x] **B10 The controls for a new player (done here; G9 still open).** The title screen and the
  pause menu list the keyboard and mouse controls (five lines, and 12 more under "More controls";
  crouch added) and, while a controller is in use, the pad's (eight and six), all from one
  table, `executor-wasm/controls.js` (a row's `keys` and its `pad`). With a pad the menu's d-pad
  order takes in Copy debug info, Credits and Export save (B closes the credits); not Send
  feedback (a new window) nor Import save, which asks by `confirm()` (as the reset). A new game
  shows one line of keys (WASD, mouse, F, Esc; or the pad's) at the foot of the screen the first time he is in
  play after the opening scene, until he moves or 15 s (not under the harness). The fight's keys
  show at his first fight (as before). Still open: G9 (`gameplay.md`), the first job explained in
  one line.
- [ ] **B11 Known issues for testers (author to edit; draft below).**
- [ ] **B12 Browsers: test on the author's machines (author).** The harness runs Chromium;
  the author has only played on Firefox. Before the beta: play ten minutes in Chrome (or Edge) on
  the Air, and, if one can be borrowed, a Windows PC with Chrome and with Firefox. Copy the debug
  info from each into this file. See "Browsers" below for what was measured here.
- [ ] **B13 Deployment (later, its own task).** Static files on the VPS: https (the clipboard and
  WebGPU's secure context need it: WebGPU is only offered to https pages and localhost), brotli or
  gzip for the wasm (31.6 MB raw), `application/wasm`, cache rules as `tools/serve/serve.mjs`
  sets them (no-cache for the page and the build, five minutes for assets), the files
  `tools/serve` serves and nothing else (not `voice/raw`, the scripts or `.git`), no access logs
  kept longer than needed (B14).
- [x] **B14 Privacy (done 2026-11-30: the server keeps no access logs, `tools/deploy`; the menu says so under the credits).** The game sends nothing: no
  analytics, no tracking, no fonts or scripts from other sites, no cookies; the save is in the
  browser's localStorage; debug info and saves leave only by the player's hand. The page fetches
  only its own files. Left for the server: whether Nginx keeps access logs (IP addresses), and a
  one-line privacy note on the page or in the testers' note ("nothing is collected; the server
  keeps ordinary access logs for N days"). If feedback is a form on another site, that site's
  terms apply to what testers send.
  **Changed by the anonymous stats (telemetry.js, `docs/TELEMETRY_PLAN.md`), from the release that
  turns config.js `STATS` on:** the page then sends anonymous counts to the site's own
  `/api/beacon` (the build, the load's timings, the browser's and graphics card's kind, the frame
  rate, scrubbed errors, scenes reached and secrets found), with a per-visit id held in memory
  only. The sentinalysis daemon on the game server turns the address into a same-day hash and
  drops it and the user agent before anything leaves the server; raw records are kept 90 days.
  Off with the menu's "Share anonymous stats", Global Privacy Control, Do Not Track or
  `?stats=0`; the title screen's privacy line says so. Everything else above still holds. The
  privacy line, beta.js's header and this note must ship in the same release as `STATS` on.
- [ ] **B15 Performance (done elsewhere: PF tasks).** The target: a steady frame rate on the
  Air with no frame over 50 ms (`performance/`). PF1-PF4 are in progress (far map, mesh
  allocator, one tile a frame); PF5 (overlay, `drive.mjs --air`) is done. Before the beta: a
  `drive.mjs --air` run after PF1-PF4 are merged, on Chrome and (by hand, B12) Firefox, and the
  quality the Air should default to (PF11).
- [ ] **B16 Bugs a tester would meet early (open).** From the backlog, the ones in the first
  half hour: G9 (the first minute: the starter car a block away, the first job not explained),
  P27 (cars parked on pavements in `01-out`), P59 (passers-by appearing 55 m away), P37 (small
  model faults: Abraham's bowler), P53-P56 (staging of the first scenes); and the stutter at
  speed (PF1-PF4) on the first drive. None stops play.
  Added from batch `gpu-2026-11-27` (2026-11-27), in the first half hour: P82 (an 83 ms hitch
  every 2-3 s in free play while the clock runs), P77 (the HUD's watch
  unreadable by day), P68 (the camera left overhead or against his shoulder after 02's acts),
  P65 (speakers off screen or from behind in 01, 02, 03), P71 (a trap through a car in 03, a
  scrambler inside the cob in 02), P74 (dusk darker than the night, which the running clock now
  shows); later, P64 (working through 05:00 on a job loses a day of the calendar).
- [ ] **B17 Phones and full screen (page done here; the frame rate open, author to try).** The
  author ran it on a Pixel 7 (GrapheneOS, Vanadium, WebGPU on) with a Bluetooth Xbox pad over the
  LAN through an HTTPS proxy: it runs, not yet well enough to ship (Vanadium's JIT is off by
  default: being tried). Decided: phones play in landscape only; a full-screen button like a
  video player's; no touch controls for now (a controller, or a keyboard). Done
  (`executor-wasm/mobile.js`, `mobile.css`; harness/docs/mobile.md): the button on every platform
  (the menu's top-right corner, small and fading in play, Alt+Enter, the pad's menu order; the
  root element, so the HUD stays; iOS told to Add to Home Screen); landscape (a phone or tablet
  upright in play gets "Turn your phone sideways" and the game is held; full screen on Android
  locks the orientation); safe areas (`viewport-fit=cover`); the HUD at 863x360 to 1024x768 and
  21:9; phones drawn at 1.3 device pixels to a CSS pixel (0.98 on low) and started on `low`; the
  no-controller note under PLAY; the "cannot run" page's advice for phones. Checked by scenario
  `mobile` and `node harness/phones.mjs` (emulated: Pixel 7 three ways, iPhone 15, a 21:9 phone,
  iPad Mini, desktop). The author's Pixel 7 run (2026-11-28, landscape, the pad only): all of it
  worked but full screen, which never came. Cause, read from the page (no device here): nothing
  asked for it. The pad's A is not a gesture a browser takes, the tap on PLAY did not ask, and
  the only ways in were the 44 px corner button on the menu and a 38 px button in play that is
  invisible until the screen is touched, wants a second tap within 3 s, and from the pad's A
  only said so in a note that went after 7 s. Done: a tap on PLAY or RESUME goes full screen
  and locks landscape by that tap; started from the pad, a large "Tap for full screen" prompt
  stays in play until tapped or dismissed (and comes back once if full screen is left, and on
  the pause menu); a refusal is on the prompt and in the debug info ("Full screen asked: ...");
  `manifest.json` (`display: fullscreen`, landscape) for Install / Add to Home screen;
  `phones.mjs` checks all of it with `requestFullscreen` spied on. Still to do: the author to
  try it on the Pixel 7 (harness/docs/mobile.md, "On a phone or tablet held with a controller":
  tap PLAY; or press A, then tap the prompt once; then Copy debug info if it is not full
  screen), whether Vanadium grants `screen.orientation.lock` and honours the manifest from the
  home screen, the frame rate on the Pixel 7 (open it with `?perf=1`, which puts the frame-time
  overlay up without a keyboard, play a minute, Copy debug info), and touch controls (a later
  decision).
- [ ] **B18 A feedback form (page and service done here; the author to deploy the service).**
  The author's decision (2026-12-05): "a small bun TS service with sqlite inside a docker
  container", on the VPS. "Feedback" on the title screen, the pause menu and the "cannot run"
  page (it replaces B2's mailto) opens a form over the page (`executor-wasm/feedback.js`): free
  text, a 1-5 for fun, an optional name or email, and "include game details" (on by default:
  the build, the story's scene and stage, position, district and street, the time of day and the
  day, browser and user agent, GPU and backend, quality, screen, and the page's last 200 lines of
  log) with "What's sent" showing the post exactly. The game is held while it is open (`hw.active`)
  and the keys typed are kept from it. It posts to `/api/feedback` (config.js `FEEDBACK`); with
  no service there it says only "Feedback isn't available right now". The service is
  `tools/feedback/` (Bun, `bun:sqlite`, Docker, an nginx snippet; its README has the deploy steps,
  which need sudo). Checked by scenario `feedback` (a stand-in service: `page stub feedback`),
  `browsers.mjs pages` (no service), `bun test` and `tools/feedback/test/docker-check.sh`.
  Still to do: the author deploys the service (README, "Deploying it on the VPS") and the page with
  the next release; decides how long entries are kept (`FEEDBACK_RETENTION_DAYS`; kept until
  deleted for now); and the privacy line on the title screen now says feedback keeps only what is
  sent (B14).

## Browsers

Sources read on 2026-11-27 (the gpuweb wiki's Implementation Status, last edited 2026-10-02, is
the most current summary; caniuse lumps Firefox in as "disabled" and is out of date per system):

| Browser | System | WebGPU | Since | Source |
| --- | --- | --- | --- | --- |
| Firefox | Windows | on | 141 (July 2025) | mozillagfx.wordpress.com, 2025-07-15; gpuweb wiki |
| Firefox | macOS, Apple silicon | on | 145 on macOS 26 Tahoe; 147 (2026-01-13) on every supported macOS | Firefox 147 release notes; bugzilla 1992212, 1993341 |
| Firefox | macOS, Intel | off (Nightly only; `dom.webgpu.enabled` opts in) | - | bugzilla 2004105 (no milestone); MDN BCD |
| Firefox | Linux | off (Nightly only; "expected in 2026") | - | gpuweb wiki; bugzilla 2006676 (no milestone) |
| Firefox | Android | off | - | gpuweb wiki; MDN BCD |
| Chrome, Edge | Windows (x64), macOS, ChromeOS | on | 113 (2023) | gpuweb wiki; MDN BCD (Edge mirrors Chrome) |
| Chrome | Windows on ARM | behind a flag | - | gpuweb wiki |
| Chrome | Linux | on for Intel Gen12+ (144, 2026-01) and NVIDIA on Wayland (147, 2026-04); else flags | 144 / 147 | developer.chrome.com "New in WebGPU 144" and "147-148" |
| Chrome | Android 12+ | on (Qualcomm, ARM; Imagination from 139 on Android 16) | 121 | gpuweb wiki |
| Safari | macOS 26, iOS 26, iPadOS 26 | on | 26 (Sept 2025) | web.dev 2025-11-25; gpuweb wiki |
| Safari 26 | macOS 15 Sequoia | off | - | WebKit bug 299237 |

So a tester on a Mac with Apple silicon can use Firefox 147+, Chrome, Edge or Safari 26 (on
Tahoe); on Windows, Chrome, Edge or Firefox 141+; on Linux, Chrome with newer Intel or NVIDIA
(Wayland) graphics, else nothing without flags; on an Intel Mac, Chrome or Edge (or Safari 26 on
Tahoe), not Firefox. Phones and tablets run it with a controller, held sideways (B17). The "cannot run"
page says this, by the visitor's browser (`beta.js` `BROWSERS` and `advice`: keep them up to date).

Measured on the Studio (M2 Ultra, macOS), 2026-11-27, same build:

| Browser | How | Loads in | smoke | Standing frames | Differences |
| --- | --- | --- | --- | --- | --- |
| Chromium 159 (Playwright) | headless, `hw.mjs run smoke`, `browsers.mjs probe` | 10.5 s | 8/8, 58 fps mean, 48 min | 52-60 | the reference |
| Firefox 159 (Playwright's build) | headless | - | - | - | `navigator.gpu` is there but `requestAdapter` gives nothing: the "No graphics card" page. Headless Firefox has no GPU |
| Firefox 159 (Playwright's build) | `--headed` (a window on the Studio's screen) | 29.7 s | 8/8, 60 fps mean, 58 min | 59-60 | none seen: shots match Chromium's (day and night); no errors, no WebGPU validation errors; same features requested, same limits used |
| Firefox 161 (the installed, branded one) | puppeteer-core over WebDriver BiDi, a throwaway profile, headed | 29.3 s | (four spots, 10 s each, the overlay on) | mean 60, 1% low 41-54, worst 19-34 ms, none over 50 ms | as above; it does not say the adapter's vendor or architecture (Chrome says "apple, metal-3"), so the debug info says "the browser does not say" |

So Firefox draws the game the same and as fast standing still, but takes three times as long to
start (wasm compilation and the GPU process; worth a `load.mjs`-style look, and on the Air). Not
measured: driving at speed in Firefox (`drive.mjs` uses Chromium's DevTools protocol), and Chrome
on the Air. Ways to test Firefox: `hw.mjs run <scenario> --browser firefox --headed` and
`browsers.mjs probe|pages --browser firefox --headed` (Playwright's Firefox; `npx playwright
install firefox` once, 108 MB); the branded Firefox can be driven by puppeteer-core
(`browser: 'firefox', executablePath: '/Applications/Firefox.app/Contents/MacOS/firefox'`), which
is how the 161 row was made (a one-off script, not in the repository: Playwright cannot drive a
branded Firefox); or by hand with `?perf=1` and Copy debug info.

Firefox's WebGPU (wgpu, like the game's own renderer) compared with Chrome's: MDN's data marks
`texture-compression-bc`/`-astc`, `float32-filterable` and `timestamp-query` unsupported, but
Firefox's own source exposes them whenever the adapter has them (`dom/webgpu/Adapter.cpp`), and
Playwright's Firefox 159 on the Studio does offer all four (measured below); the game needs none
of them (B5). Known Firefox issues: frame-rate decay over long sessions (bugzilla
2029256), system stutter on Apple silicon with 147 (2011082, unconfirmed), writeBuffer failing
with a wasm heap over 2 GB (2022805), and extra latency from its GPU process (1870699).

What the game needs of WebGPU: it asks for everything the adapter has (Bevy's default
`WgpuSettingsPriority::Functionality`: the adapter's own features and limits) and requires
nothing, so a browser is refused only by what it uses. Measured by `browsers.mjs probe` at the
start, the Market Place, the docks, an estate and at night (Chromium 159 and Firefox 159, the
Studio, 2026-11-27; identical in both; re-measured after PF3 was merged): 18 sampled textures
and 6 storage textures bound to one shader stage (WebGPU promises every adapter 16 and 4), 13
samplers, 7 storage and 7 uniform buffers per stage, 4 bind groups, 4 colour attachments,
textures up to 2048 (3D 64), buffers up to 32 MB (before PF3 capped the mesh slabs at 32 MB, one
of 459 MB, over the 256 MB promised), and 16 optional features requested (BC, ASTC, ETC2,
`float32-filterable`, `timestamp-query`, `shader-f16` ... each used only if there). So an adapter
that offers only WebGPU's minimum limits cannot run it: `beta.js` `NEEDS` asks for 18 sampled and
6 storage textures per stage (the rest at WebGPU's minimums, so as not to refuse weaker GPUs),
and refuses an adapter short of them with the "a little short" page. Apple silicon (Chrome: 48
sampled, 8 storage; Firefox: 64, 32) is well above; Windows and Linux desktop GPUs normally are;
phones may not be. Re-measure after any renderer change.

## Licences and credits

Every file from outside the project, as of 2026-11-27. "OK" means fine to give away free, in
public, as it is now.

| What | Where | Licence | Free public release | What it asks |
| --- | --- | --- | --- | --- |
| The code, scripts, story, the project's own models and textures | everywhere | MIT (`LICENSE`) | OK | the MIT notice with copies of the code |
| The music: two EPs, the story's cues, the busker's set (original work by the author) | `assets/music/` (served as `music/`) | CC0 1.0 (B1) | OK | none (credited) |
| The voices (the author's recordings) | `voice/takes/` | CC0 1.0 (B1) | OK | none (credited) |
| Bus Shelter (oparaskos / Jok3r098) | `bs_shelter` | CC BY 3.0 | OK | credit, licence link, say it was changed: in `CREDITS.txt` (done) |
| Prison (nathanblanchard12) | `bs_prison` | CC BY 3.0 | OK | as above (done) |
| Russian Bus Stop (singroff) | `bs_busstop` | CC0 | OK | none (credited); its packed pictures (a pharmacy advert, Moscow maps) are left out |
| Crane (yazjack) | `bs_dockcrane` | CC0 | OK | none (credited) |
| 11 photographic texture sets (Poly Haven, ambientCG) | `surf_*` | CC0 | OK | none (credited) |
| Bevy, wgpu and ~330 Rust libraries in the wasm | `pkg-webgpu/` | MIT, Apache-2.0, BSD-2/3, Zlib, MIT-0, Unicode-3.0, Unlicense, 0BSD, CC0 (permissive; no copyleft) | OK | their notices with the binary: `THIRD-PARTY.txt` (done; re-make it when the lock file changes) |
| Bevy's tonemapping tables (AgX, Tony McMapface, Blender Filmic) | inside the wasm | as Bevy (MIT/Apache) | OK | covered by Bevy's notice |
| Rhubarb Lip Sync | the build machine only | MIT | OK: not shipped; its output (`story/mouth/visemes.txt`) is ours | credited as a courtesy |
| Blender | tool only | GPL | OK: output is not covered | credited as a courtesy |
| Playwright, ffmpeg (the harness) | not shipped | Apache-2.0 / LGPL | OK: not shipped | none |
| Fonts | none shipped (system fonts by name) | - | OK | - |
| Sounds | synthesised in `main.js` | MIT (ours) | OK | - |
| The title picture | `executor-wasm/title/varder-at-dawn.jpg` | ours (a frame of the game) | OK | - |
| The Lav wordbook's spellings | `story/lav-wordbook.txt` (repository only; the game uses ~30 words) | the site's (not stated) | OK for the game (words and spellings are facts, credited) | **still open:** if the repository is made public, ask angloromani.com before publishing the copied list, or drop it from the repository |

No asset is NC or SA: the four Blend Swap models in the game are CC0 or CC BY. The NC and SA
models on the shortlist in `assets/blendswap/CREDITS.md` are not in the game; if one is ever
added, the game must stay free (NC) and the changed model be shared under the same licence (SA).

## Known issues for testers (draft, B11)

    Chore-A-Gry, beta 1: known issues

    - Browsers: it needs WebGPU. Chrome or Edge on Windows, macOS or ChromeOS; Firefox 141+ on
      Windows or 147+ on a Mac with Apple silicon; Safari 26 on macOS 26. Not Firefox on Linux or
      on Intel Macs yet. If it won't start, the page says why: use "Copy debug info" and send it.
    - It is a big download the first time (up to about 150 MB; kept after). Allow a few minutes
      on a slow line. In Firefox it takes longer to start than in Chrome.
    - Keyboard and mouse, or an Xbox (or other standard) controller: press a button once so the
      browser sees it.
    - Phones and tablets: it runs on a recent phone (Chrome on Android 12+, Safari on iOS 26)
      with a controller connected, held sideways; there are no touch controls yet. It is slow on
      phones for now and starts on the "low" graphics setting. Use the full-screen button (top
      right; on an iPhone, Share then "Add to Home Screen").
    - Full screen: the button in the corner of the menu, or Alt+Enter.
    - Driving fast can stutter as the town is built ahead of you; we're on it.
    - Some lines have no voice yet (the lads on the scramblers, riding along on a trap); they
      are subtitled. Some lines are still drafts.
    - Things to look out for: cars parked on pavements, people appearing near you, a few hats
      and props floating.
    - Your progress saves in this browser as you go. "Export save" in the pause menu keeps a
      copy; clearing the browser's site data wipes it.
    - No accounts, no cookies, no ads. The page sends anonymous counts (how it loads and runs,
      errors, how far you get) to our own server only; your IP address is never stored. Turn it
      off with "Share anonymous stats" in the menu or `?stats=0`. Debug info leaves only if you
      paste it.
    - The Romani characters, the Romanes words and the history are still to be read by Romani
      readers; if anything reads wrong to you, please say.
