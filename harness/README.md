# Play-test harness

Drives the real WebAssembly build (the Bevy/WebGPU client) in headless Chromium: scripted keys and mouse, camera control,
slow motion, screenshots, a contact sheet per run, and a JSON snapshot of the simulation to assert on.
It exists so that changes can be judged by looking at the game, not by reading the code.

    cd harness
    npm install                      # once (Playwright)
    node hw.mjs build                # cargo test (both core crates) + wasm-pack build of the client, about 4 minutes (--no-test to skip the tests); stamps the version the page shows (pkg-webgpu/version.json)
    node hw.mjs test                 # the core's tests alone (both crates' test binaries at once)
    node hw.mjs list                 # scenarios
    node hw.mjs run player walkcycle # run scenarios -> out/webgpu/<name>/
    node hw.mjs do "tp -40 -30 0; orbit 0 2 1.6 1.5; shot face" --name face
    node hw.mjs serve 4173           # play by hand at http://127.0.0.1:4173
    node title.mjs --name after      # the title screen through tools/serve (compressed), loading and ready, at 1280x720, 1920x1080, 390x844 -> out/title/<name>/
    node firstvisit.mjs              # a first visit without ?auto in real time: title, click, a minute idle, Space, W, the save, a reload -> out/firstvisit/<name>/

`run`/`do` start their own web server on a free port, so nothing else needs to be running. Exit code
is 1 if an `expect`/`until` fails, a step fails, or the page logs an error.

## One client

The game has one client, Bevy on WebGPU, built into `executor-wasm/pkg-webgpu/`. Chromium gets
`--enable-unsafe-webgpu --enable-features=WebGPU` on top of the Metal ANGLE flags, and runs write to
`out/webgpu/<scenario>/`. The Fyrox/WebGL2 client is retired: `--client webgpu` is still accepted,
for old command lines, and any other value is refused. Each run prints the mean and lowest frame
rate over its shots (also `fps` in `report.json`). Notes below that say "on WebGL" are about that
retired client and are kept for the history of a fault.

`--browser firefox` (or `webkit`; `HW_BROWSER`) runs a scenario in Playwright's own build of
that browser instead (`npx playwright install firefox` once; WebGPU switched on by its prefs),
into `out/webgpu-firefox/<scenario>/`. `node browsers.mjs probe [--browser firefox]` reports what
a browser gives the game (the adapter, its features and limits) and the most the game uses of
each limit; `node browsers.mjs pages` checks the public beta's page pieces (`executor-wasm/beta.js`:
the version, feedback, debug info, credits, saves to a file, the page for a browser that cannot
run the game) with shots (`tasks/beta.md`).

`time <0-24>` changes the light, and `gfx <name> <value>` tunes the renderer live.
`ladjo-ref` shows the player full length and close up at 11:00 and 17:00 for review against the concept art, and the noon framings milestone 1 is judged by (`node ladjo-sheet.mjs [--concept <image>] [--before <folder>]` lays them out; the concept stays outside the repository). Scenarios `haze` and `dusk` show them off, and `materials` is for judging surfaces: close views
under raking light of the wagon, horse, player, townspeople, car paint, glass, road, brick and
slate at morning, noon and dusk; `photo-mats` shows the surfaces backed by photographic texture sets
(`assets/MAPS.md`, "Photographic surfaces": the prison, Mallone's warehouse outside and in, the quays, an
estate street, a shed yard, a terrace) at morning, noon and dusk; `garages` shows the council's
lock-up garages (the doors' atlas `map/src/tex/garage.rs`) on Beck Drive, Larch Walk and behind
Whinney Garth Shops, wide, close and after dark; `prison-gate` is HMP North Sands'
gatehouse, where the story opens (`map/src/town/gatehouse.rs`, `assets/prison_gate.py`), from
across the road, close on the gates, at the visitors' door, down the wall and from the air at
dawn, noon, dusk and night. For the light, weather and vegetation: `night` (an estate
street, the High Street, the Front and the pier at 22:00, police lights), `headlamps` (a car on
a dark lane), `wet` (the High Street after rain at dusk, at night with rain falling, and dry,
damp and wet at noon), `views` (Howe Top and Blea Rigg at first light, noon and dusk) and `veg`
(Hagg Wood, a hedgerow lane and the grass of The Green at boot height, with bursts for the wind);
`hedges` (the field hedges, `map/src/town/hedge.rs`: Cob Close's from Garth Road in the low sun,
a field hedge of Whinney Ings, a lane, a field corner, a gateway, sheep by a hedge, from the air). `fire` sets cars alight on The Green
and films them through the burn: the engine catching, the explosion, the wreck ablaze near, at 30 m
and 80 m, toward and away from the low sun, smouldering a minute later, at noon, at dusk, and three
at once at night (it checks the frame rate with three burning in view). `small-faults` goes back to
the small model and texture faults of the playthrough, each where it was seen (a damaged engine's
smoke; Abraham's hat; the shops' backs and
fronts; a knockdown; puddles; a moor track).

The WebGPU client has three quality presets, `low`, `medium` and `high` (`webgpu/src/quality.rs`
says what each changes; `tasks/performance/`, PF11): the player's choice on the menu's
"Graphics" button (kept in the browser, `executor-wasm/quality.js`), or `?quality=` in the page's
address, else `high` (`low` on a phone); `--quality low|medium` runs a scenario with it, and the snapshot's
`quality`, `quality_boot` and `quality_reload` say what is in use. Medium drops SSAO and contact
shadows, shortens the sun's shadows (3 cascades, 140 m) and the far map (1.6 km) and lights fewer
lamps (51 of 86); low also draws at 0.75 of the pixels each way, has 2 cascades to 80 m, a 1.3 km
far map, no headlamp or fire shadows, 21 lights, and, set at start-up only, no reflections of the
scene in wet ground and car paint, no puddles and no wind in trees and hedges. The grass tufts
stay at every preset. `--uncapped` lifts the browser's 60 frames a second so that
a run shows what frames cost (`fps` in the report is then the real rate).

`node load.mjs [--runs 3] [--pkg <folder>]` measures start-up: megabytes
downloaded by kind of file and seconds until the game is ready, on a local server with nothing
cached (`--pkg` serves another build in place of the present one, to compare).

The page's address also takes `?dpr=<ratio>` and `?mpix=<millions>` (the WebGPU client's render
resolution: by default a Retina window is drawn at its CSS size, `webgpu/src/screen.rs`) and
`?tex=png|bc|astc` (which copies of the shipped textures it downloads: by default the
block-compressed KTX2 files `tools/maps` makes, BC where the GPU takes it, else ASTC, else PNG).
A phone or tablet is drawn at up to 1.3 device pixels to a CSS pixel and a phone starts on `low`
(`?mobile=phone|tablet|desktop` says what the device is; [docs/mobile.md](docs/mobile.md)).

`node gpu/gpuprobe.mjs [--toggles] [--profile] [--size WxH] [--repeat N] [--dpr 2] [--url <page>]`
`[--toggle-list a,b] [--query k=v] [--pre <commands>]` measures what a frame of
the WebGPU client costs at eight heavy spots: frame and wasm time, GPU time per pass (timestamp
queries it adds itself), draws, triangles, GPU memory, and each renderer feature turned off in
turn; `node gpu/report.mjs --import out/gpu/data` builds `out/gpu/report.html` from it
(`tasks/gpu.md`). It also stands at `the-green`, `gas-works-dusk`, `gas-works-night`,
`police-chase`, `cut-scene` and `garth-road-moto` (moving: a spot's steps may hold a key, `key w down`).

`node gpu/drive.mjs [--route garth|centre|south|west|moto[,..]] [--kmh 120] [--laps 2] [--profile]`
`[--pkg <dir>] [--fixed] [--quality low] [--overlay] [--base <url>]` finds the hitches of a fast
drive (`tasks/performance/`): every presented frame of a fixed route driven on rails at a set
speed (`cartp lane` before each frame; `moto` rides the scrambler down Garth Road with the throttle
held, steered from the page with A and D), with the pipelines, buffers and uploads asked of the GPU
in it; the 1% lows, frames over 33/50/100 ms, and with `--profile` (a build with symbols, as for
`gpuprobe --profile`) what the main thread did in the slow frames, each of the worst ten on its
own. The game steps by the wall clock as in play (`&step=real` in the page's address; `--fixed`
keeps the harness's 1/60 s a frame). `--overlay` puts the frame-time overlay up (below) and keeps
its hitches and their causes. Writes `out/gpu/drive/<tag>.json`, `.svg` (frame times along the
drive) and `.cpuprofile`; `--analyse <tag>` attributes a saved run again. Every run also takes a
census of GPU buffers (PF19): buffers made a second and a frame's upload (`churn`), the buffers
made and the writes grouped by the buffer's label, size and usage (rates a second, the top
fifteen printed, sixty in the JSON's `census`), and how many were `destroy`ed; with `--stacks` (on
a build with symbols, `--pkg`) the JSON keeps the call stacks of the first two of each group,
which name the Bevy system or material that made them.

`node gpu/clockcost.mjs [--hour 21] [--secs 180] [--speed 1] [--stopped] [--place "the green"]`
finds what the running time of day costs (`tasks/playthrough/popping.md`, P82): he stands in one
place in free play with the clock running, and every presented frame is recorded with what was
written to the GPU in it (the frames over 50 ms, the single writes of a megabyte or more by the
texture's or buffer's label, the writes by label). `node gpu/clockcost.mjs --day --check` is the
regression check: a whole day and night at sixty times the speed, and it fails if anything is
written a megabyte or more at a time again and again. Results in `out/gpu/clock/`.

`node gpu/daylight.mjs [--check] [--view p74|green|lane] [--span evening|morning]` measures how
light the picture is through dusk and dawn (`tasks/playthrough/light.md`, P74): from fixed
cameras, with everything standing still, a shot every quarter of an hour from 19:00 to 24:00 and
from 03:00 to 07:00 and the mean brightness of each (whole, sky, ground). `--check` fails if the
picture ever gets lighter as the evening goes on or darker as the morning comes (a dip and rise),
or if 21:00 has no more light than the night. Shots, numbers and a contact sheet in
`out/gpu/daylight/<tag>/`.

The frame-time overlay: `?perf=1` in the page's address, or the key left of 1 (` or §; with
Shift, the counts start again), in play or under the harness (`hwTest.perf(true)`; it is never up
in a run that does not ask). It shows the frame rate now, the mean and the 1% low, the worst frame
of the last 10 s, the last 300 frame times with lines at 33 and 50 ms, the frames over 50 and 100
ms, and what the last of those was doing: far-map chunks made, tiles built, a GPU upload or new GPU
buffers, else the game's own frame or what was outside it (`executor-wasm/main.js`, `perf`; the
core's part is `core/src/app/perf.rs`). Down, it costs nothing: no loop, no element, no timing.

### A drive on the Air

On the author's MacBook Air, with the game built (`executor-wasm/pkg-webgpu/` there) and served
(`node tools/serve/serve.mjs`, http://127.0.0.1:4173), in a second terminal:

    cd harness && npm install && node gpu/drive.mjs --air

(`npm install` once: Playwright, two packages, 19 MB, no browser download.) A window opens on the
Air's own screen, at its own size and pixel ratio and the display's frame rate, in Google Chrome
if it is installed (else Playwright's Chromium, which `npx playwright install chromium` fetches
once if it is not there: 150 MB), on high with the overlay up; it drives Garth Road and then the
town centre at 120 km/h, there and back, about four minutes. Leave the machine alone meanwhile.
For each route it prints the summary (frames, p50/p99/worst ms, the 1% low, frames over 33, 50
and 100 ms), the target line (no frame over 50 ms: met or missed, and how), the overlay's causes
of the frames over 50 ms, and a row for `tasks/performance/`; the results are in
`harness/out/gpu/drive/garth-120-air.json` and `centre-120-air.json` (every frame) and the `.svg`
pictures beside them. `--route moto` (or `garth,centre,moto`) adds the scrambler, `--quality low`
the low setting (tags `-low-air`), `--size 1280x720 --dpr 2` a set window.

## The town and where to stand in it

The town is built on the road network of `map/data/network.txt` (`map/MAP.md`), which moves
when it is edited, so scenarios stand the player by name rather than by coordinates wherever
they can: `place <name>` (in front of a named place), `street <name>` (on a named road),
`placecam` (a camera on a place), `goto plate|fingerpost|stop|townsign|board` (the nearest such
thing), `job board <name>`, `cartp lane` (onto a lane), `job approach` (short of a job's
target), `spawn bus` and `watch bus`. Scenarios about the town itself: `new-aerial` (the tour
from the air and the big map), `new-streets` (the start, a terraced street and its back alley,
the High Street, a crescent, a close, a roundabout, the docks, the bypass), `new-drive`
(driving, traffic at a roundabout and a junction, people on the pavements), `bypass-bridge`
(the grade-separated junction from the air, driven over and under), `bus` (the 12 Circular
doing two stops), `boards` (every work board), `estate` (a dense council estate, for the look
and the frame rate), `signs` (a name plate, a fingerpost, a town sign, a bus stop close up), `backyards` (shop yards and coal houses on Coble Row, sculleries and yard doors along a back alley, nobody inside a wall). `parked`: the cars at the kerb (`core/src/sim/parking.rs`) on terraced streets, Garth Road, an estate and the centre, day and night, a burnt-out wreck, and one got into and driven off.
`town-hall`: Skelby Town Hall at the head of Bank Top (its tower from along Bank Top, the High Street, Staithe Bank and The Ship Launch, the porch, the box office and its bills close to, the dials after dark, the tower from Howe Top). `front`: Skelby Pier and the Vertical Pier on the Front (the deck walked, ridden and driven onto and stood on, from the sands and the promenade; the Vertical Pier's stair climbed, its look-out, its silhouette from along the coast and over the town). `boundaries`: walking and driving across the tiles' edges (Seam Row, Garth Road, the High Street), nothing coming or going near the camera in view (`pops`, `core/src/sim/pops.rs`); `green-horses`: the horses on The Green stay while he stands and walks 40 to 80 m from them (`horses_near`).
Fighting and the town's answer to him: `boxing` (the moves in slow motion, a hit taken, a
knockdown and getting up, three men taking turns, onlookers, the police), `fair-fight` (the ring
behind a pub and on the Fair Field, the bill, the count, the purse), `fight-feel` (the HUD's one
bar each and the key strip in his first fight only, a heavy punch's wind-up, the hit-pause, a
blocked one), `hit-reactions` (how a man takes each punch, from in front and the side in slow
motion: jab, cross, hook, body shot, blocked, a stumble, a knockdown each way and getting up, a
passer-by hit covering up), `viaduct-fight` (11-the-viaduct's fight as a set piece: its camera, the town behind
the far man, no map), `gang` (a lookout ringing
ahead, Mallone's ground on the map, his lads, his fronts, his motors boxing a car in, backing off).
The docks and the warehouse escape (`map/src/docks.rs`, `core/src/stealth.rs`): `docks` (Mallone's
warehouse on the staithe from the road and the air, the gate, the north yard, the quay and cranes,
the kennel, a walk along the quay, the same at night under the sodium lamps), `warehouse` (in at
the door and through every room: loading floor, lit and dark aisles, the back, office, store room;
day and night), `stealth` (seen in the light / not crouched in the dark, running heard, a thrown
bolt pulling a guard off his round and back, the dogs let out, the heap set alight, the alarm and
being caught), `escape` (the captivity start, the door holding, the key, out by the van and out
over the water, up a ladder). `quay-edge`: a hatch and a van driven at the harbour's edge (the
Coble Landing, the docks' quay, the docks' yard, the harbour mouth) at several speeds and
angles; the coping stops them on the quay, upright (`car_tilt`, `car_wet`). `moor-ground`: a
jeep driven off Keld Lane onto the moor at Cold Keld and up and down The Quarry's slopes, and a
horse and trap across the slopes by Rigg Foot Farm; the far map's ground stays under the ground
drawn close to, the camera above it, no hoof in it (`far_gap`, `cam_ground`, `hoof_sink`,
`ground_rescues`).

    CAG_SLOT=<yours> harness/roads-picture.sh       # the network as map pictures -> out/roads/ (look at town.png first)
    CAG_SLOT=<yours> harness/remote.sh sh 'cargo test -p chore_map --release graph_ -- --nocapture'
## Output (`out/<scenario>/`, or `out/webgpu/<scenario>/`)

- `NN-label.png` - one file per `shot`
- `contact.png`  - every shot of the run on one sheet; look at this first
- `report.json`  - per-shot simulation snapshot, `state` records, check results, console errors

## The loop

1. Pick a task from `tasks/` (one file per area, or a folder per sub-area for the busy ones such as `tasks/visual/`; `tasks/README.md` lists them) (or write one: what is wrong, which shot shows it, how to tell it is fixed).
2. Run the scenario named in the task and look at `contact.png`, then individual shots.
3. Change the code (`core/src/*.rs` and `map/src/*.rs` for what happens and how things move, `webgpu/src/*.rs` or
   `webgpu/src/mirror.rs` and `mats.rs` for how the client draws it, `executor-wasm/main.js` for the page).
4. `node hw.mjs build`, re-run the same scenario, compare the shots with what the task describes.
5. Run `node hw.mjs run smoke` before finishing; it must pass.
6. Update the task's file in `tasks/`: mark the task done with one line on what changed, and add any new problems you saw.

Do not run two builds in parallel, or a build during a scenario run you want frame rates from.

## Using the build machine (Mac Studio)

A faster machine on the local network does the heavy work; files are still edited, and
screenshots still read, in this checkout. `harness/remote.sh` syncs the working tree there, runs
the command, and brings the results back (`harness/out/`, the built clients, `game/assets/`):

    harness/remote.sh status
    CAG_SLOT=<yours> harness/remote.sh build --no-test    # about 3 min first time, much less after
    CAG_SLOT=<yours> harness/remote.sh run smoke districts
    CAG_SLOT=<yours> harness/remote.sh do "tp -40 -30 0; shot x" --name x
    CAG_SLOT=<yours> harness/remote.sh test                                # core unit tests
    CAG_SLOT=<yours> harness/remote.sh blender run assets/vardo.py         # bake there, assets come back

For looking at a change (not timing it), build in the `iterate` profile (`webgpu/Cargo.toml`:
release split into 16 codegen units and incremental, and no `wasm-opt`): a one-line core change
then rebuilds in about 14 s instead of 112 s (under two minutes for its first build in a fresh
slot). Its wasm is 42.6 MB rather than 31.6 MB and starts about a second later; frame rates and `gpuprobe` numbers are not the shipped
game's, so take them, and `load.mjs` times, from a plain (release) build.

    CAG_SLOT=<yours> harness/remote.sh build --no-test --iterate          # or CAG_ITERATE=1 harness/remote.sh build --no-test

Viseme tracks (`harness/tasks/mouth.md` M3) come from Rhubarb Lip Sync (MIT), which runs only
through its own subcommand, always in slot `lipsync` (no `CAG_SLOT`):

    harness/remote.sh lipsync                 # the takes with no track, or one made from another recording
    harness/remote.sh lipsync --take 01-out.l1  # only that take (repeatable)
    harness/remote.sh lipsync --all           # every take again
    harness/remote.sh lipsync --check         # every take in voice/manifest.json has a track (exit 1 if not)

On the build machine it fetches the 1.13.0 macOS release from the project's GitHub release once
into `~/eggbox/cag-cache/rhubarb-1.13.0/` (outside every work folder), checks the zip's SHA-256
against the value pinned in `remote.sh` on every run (the release publishes none: it was taken at
the first download, the size matching the release's), unpacks it and takes the quarantine
attribute off that folder only. Then `harness/lipsync.mjs` decodes each take to 16 kHz WAV with
ffmpeg, writes its line (from `voice/scripts/`, each Romanes word by its respelling) to a
dialogue file, runs `rhubarb -q -f tsv --extendedShapes GHX -d <txt> <wav>`, 8 takes at a time,
and writes `story/mouth/visemes.txt`, which comes back here: one line a take, `<take> <first 8
hex of the take file's SHA-1> <time in 1/100 s><shape>...` (`0X14B19C31A...`). The hash says
which recording a track was made from, so a re-recorded take is done again on the next run. Commit
the file; the game compiles it in (`core/src/story/mouth.rs`). All 231 takes take about twelve
minutes.

Each slot is its own folder and build output on the remote machine, so agents working at the same
time should each pick a slot name and keep to it: their builds then run in parallel and never see
each other's half-built output. Always run scenarios through `remote.sh run` after a remote build
(a local `node hw.mjs run` would use whichever client was fetched back last). Commands appear as
windows in the `chore-a-gry` tmux session on that machine.

## Integration tests (`integration/`)

Tests that run the game against real services, on the Studio, after a build. Each prints a
PASS/FAIL summary and exits non-zero on a failure, and tears down what it started even when it
fails.

- **`integration/telemetry.sh`**: the anonymous stats end to end through a real sentinalysis
  daemon and hub (built from the read-only checkout `~/formasimplex/sentinalysis-gh/version2`)
  into a throwaway Postgres database, checked through the hub's insights API and Postgres, plus a
  wrong Origin and an opted-out run ([docs/telemetry.md](docs/telemetry.md)):

      CAG_SLOT=telemetry harness/remote.sh build --no-test
      CAG_SLOT=telemetry harness/remote.sh sh 'sh harness/integration/telemetry.sh'

  Its configs, the hub's and daemon's logs and the insights it read are left in
  `out/integration/telemetry/` (on the Studio's slot); `IT_KEEP=1` keeps the database too.

The page's own unit tests (no build needed): `node --test harness/telemetry/` (the stats' event
builders against the server's contract fixtures, `telemetry/fixtures/v1/`).

## Scenario steps

One step per line (or separated by `;` with `do`). `#` starts a comment; the first line of a
scenario file is its description.

**Game time.** The harness opens the page with `?auto=test`, which puts the game in fixed-step
mode (`App::fixed_step`): every frame is exactly 1/60 s of game time however long it really
took, the game starts when it is ready (not while it loads), and every run opens on the same
random seed (`seed`). Every timed step counts the game's clock, not the wall clock: `wait`,
`hold`, `fire`, `tap`, `click`, `mouse`, `burst`'s gap, the pause after a game command and the
timeout of `until`. The clock is the snapshot's `clock` field (`App::clock`): seconds of frames
run, which `speed` does not slow, so under `speed 0.2` allow five times as long as before. On a
slow frame rate a run takes longer in real time and does the same. Only `fps` (and the page's
own `radio` and `map` steps) follow the wall clock. Playing by hand stays on real time.

| Step | Meaning |
| --- | --- |
| `wait <s>` | wait `s` seconds of the game clock (see "Game time" below) |
| `key <k> down\|up` | hold or release a key. Keys: `w a s d shift space fire f 1 2 3 4 x z rollleft rollright` (`z` rolls the way he is steering, forward if neither A nor D is held; `rollleft` / `rollright` roll outright, as a double tap of A or D does: use them with `tap`); for the fists `alt` (the right mouse button: the rear hand), `q` (square up / stand down), `c` or, squared up, `z` / a double tap of A or D (slip, with `a`/`d`; alone a duck), `v` (shove), `g` (put a gun away); for stealth `t` (throw a bolt where the camera looks) and `c`, which crouches (C again, Shift or Space stands him up) whenever his hands are down. The fight's keys belong to the fight only while his hands are up (squared up, a punch just thrown, or somebody coming for him): then Space is the guard (no jump), Q squares up, C slips and V shoves; otherwise Shift, Space, Q, C and V are free for moving about. The mouse buttons punch whenever no gun is drawn |
| `hold <k+k..> <s>` | hold keys for a time, then release them (`hold w+shift 2`) |
| `tap <k>` | one press (`tap f` enters or leaves a vehicle) |
| `fire <s>` / `click` | hold fire / one shot |
| `mouse <dx> <dy> [s]` | move the mouse by pixels, spread over `s` seconds (turns the camera) |
| `wheel <n>` | scroll the weapon wheel |
| `release` | release every held key |
| `pad connect\|disconnect\|release`, `pad <button> down\|up`, `pad tap\|hold ...`, `pad stick left\|right <x> <y> [s]`, `pad trigger lt\|rt <v> [s]` | the stand-in controller (`executor-wasm/gamepad.js`, [docs/pad.md](docs/pad.md)); scenario `gamepad` |
| `reload` | reload the page in the same browser context: saved progress (localStorage) survives, everything else restarts |
| `hud on\|off` | show or hide the HUD overlay in screenshots |
| `radio tone [s]\|next\|on\|off\|key KeyR\|KeyN\|duck 1\|0` | the car radio (`executor-wasm/main.js`): `tone` puts three test tones of `s` seconds in place of the author's tracks (the build machine has no `assets/music`), `key` presses the real key, `duck` is what a line of dialogue does. Snapshot fields `radio_ready radio_tracks radio_on radio_heard` (0 none, 1 in a motor, 2 from a pub door) `radio_track radio_idx radio_pos radio_vol radio_hud radio_duck radio_quiet` (the story has the floor or its score is on: the radio is silent and shows no caption, `radio_heard` is 0) `radio_caption` (the caption is up) `radio_playing`, and the story's score: `score_cue` (the file the game last asked for, `""` once stopped) `score_on score_playing`; scenarios `radio`, `radio-story` |
| `page key <code>`, `page click <css selector>`, `page ready`, `page type <text>`, `page stub feedback`; `page stub telemetry [down]`, `page stats flush`, `page hide`, `page show`, `page leave` (the anonymous stats: [docs/telemetry.md](docs/telemetry.md)) | the page itself, as a person would use it: a real key (`page key F9`, the dev menu), a click on an element (`page click [data-jump="02-the-green"]`), waiting for the game to be up again after the page reloaded itself (a dev save loaded), text typed where the focus is (waits in real time, so it works while the game is held: the feedback form), and a stand-in for the feedback service (`tools/feedback`: health and POST answered, the posts kept in the report's `feedback`). A scenario's line `#@ query <params>` opens the page with them (`#@ query dev=1`) |
| `layout play\|talk\|cut\|off` | the HUD's layout (`executor-wasm/main.js` `layoutHud`): every panel that can be up at once in that kind of moment shown together with long text (`play`: a narration over play with the prompt, a toast, the result banner, the objective, the speedometer and the radio; `talk`: a line and its choices over the HUD; `cut`: a letterboxed line under a title with SPACE SKIPS); `off` gives the HUD back to the game. The page's snapshot field `hud_overlap` names the pairs of HUD boxes that sit on each other (`none`); scenario `hud-layout` |
| `size <w> <h>` | resize the window (the page's viewport) to `w` by `h` pixels |
| `map big\|small\|<px per m>` | the page's map: `big` is the whole-town map in the middle of the screen (the `M` key), `small` the round one, a number its scale (1.15 is the game's) |
| `shot <label> [x y w h]` | screenshot, optionally clipped to a rectangle in pixels |
| `burst <label> <count> <gap s> [x y w h]` | a series of shots, for looking at motion. A shot itself takes game time (the game runs on while the picture is read back): about 0.28 s of the clock for a full 1280x720 shot on WebGPU, about 0.1 s clipped, so for faster motion slow the world with `speed` first (scenario `lips`) |
| `state [label]` | record the snapshot in the report and print it |
| `expect <field> <op> <value>` | assert on the snapshot. Ops: `== != > < >= <= ~` (`~` = contains). A field the snapshot does not carry fails, whatever the op (`app::SNAPSHOT_KEYS` lists them all; some, like the `job_*` fields, are only there at times) |
| `until <field> <op> <value> [timeout s]` | wait until true, fail on timeout (default 15 s of the game clock); a field that never turns up fails |
| `until <field> <op> <value> <timeout s> or <field> <op> <value>` | as `until`, but the second condition also ends the wait (logged, not checked): for a wait something in the game may cut short, followed by an `if` on what happened |
| `if <field> <op> <value>` ... `else` ... `end` | the steps between run only if the snapshot says so at the `if` (the same ops as `expect`; `else` optional, blocks may nest): for a scenario that checks either of two honest outcomes, as `trot-match` does a panda car calling the match off |

Any game command (below) is a step too. The game hands its list to the page at start-up
(`App::commands`, `hwTest.commands()`), and `hw.mjs`, `cutscenes.mjs`, `mouth.mjs` and
`playthrough.mjs` pass a step named by one to the game, so a new command works in all of them at
once.

## The animation audit (`anim.mjs`)

A periodic audit of every animated action, not a per-merge check: never in `cargo test`'s
default run, the scenario runs or the deploy. `node anim.mjs` plays each action headless in the
core (the ignored test `animqa`, `core/src/render/animqa.rs`). It measures the figures as drawn:
- pops;
- jerk;
- foot sliding and ground contact;
- hands on grips and reins, hips on seats;
- joint sanity;
- lean against the turn;
- timings and liveliness.

It compares them with `anim/baseline.txt` and writes `out/anim/report.md`, worst first. `--screen` adds a few actions measured on the real client's picture, with contact sheets. `--only 'moto.*'` scopes a run; `--bless` re-baselines (two runs: the tolerances come from the run-to-run noise). On the Studio: `CAG_SLOT=animqa harness/remote.sh anim`. See [docs/anim.md](docs/anim.md).

## Game commands and snapshot fields

Game commands are executed inside the game (`App::command`, `core/src/app/commands.rs`, which lists them
in `app::COMMANDS`); the snapshot fields are what `expect` and `until` read (`app::SNAPSHOT_KEYS`).
Both are documented one subsystem to a file in `harness/docs/`, each with a `## Commands` table
and a `## Snapshot fields` section. A command the game does not know, or one without the numbers
it needs, logs an error and so fails the run. The core tests
`the_command_list_agrees_with_its_readme` (the files' command rows and the game's commands,
`App::commands`, name the same ones) and
`every_snapshot_field_is_listed_and_documented` (every key is in one of the files) keep them in
step. A new subsystem adds a file there and a line here, rather than editing the others.

| File | Commands | Snapshot fields |
| --- | --- | --- |
| [game.md](docs/game.md) | the player, the camera, the hour: `tp face look orbit photo aerial place street placecam speed seed time gfx`; vehicles and people: `spawn mount cartp carhp show burn ignite lineup ped heat knock hp cash weapon`; `goto plate` and the other signs | where he is, his health, cash and car, heat, counts, the camera, the hour, `place`, `street` |
| [animals.md](docs/animals.md) | `spawn trap`, `spawn bus`, `traffic`, `cobs`, `watch`, `ride meet`, `bolt`, `goto loose` and the other fields, `goto sheep`, `sheep`, `course` | the trap and horse, riding along (`riding`, `ride_*`), horses, sheep, coursing, the bus |
| [jobs.md](docs/jobs.md) | `job rep own progress` | `rep`, the boards, the `job_*` fields |
| [story.md](docs/story.md) | `story act`; `node cutscenes.mjs` (cut-scene videos) and `node mouth.mjs` (lip sync measured against the takes; scenario `lips`) | the `story_*` fields, `mouth` and `mouth_other` |
| [fight.md](docs/fight.md) | `box` | `fists`, the `box_*` fields, `bout` |
| [gang.md](docs/gang.md) | `gang` | the `gang_*` fields |
| [stealth.md](docs/stealth.md) | `stealth` | the guards (`g0_*` ..), noise, the door, the ways out |
| [prejudice.md](docs/prejudice.md) | `prej` | the search, the shops, the Gazette |
| [record.md](docs/record.md) | `record` | the run record and the Gazette's front pages made from it |
| [blend.md](docs/blend.md) | `snap` (the snap measure starts again) | `snap_*` (the worst turn of a joint in a frame, the player's and the people's near the camera), `blends` |
| [animq.md](docs/animq.md) | `animq` (the movement-quality probe); `node anim-quality.mjs` plays a fixed suite of movements and measures them: foot sliding, gait against human norms, root lag and balance, snaps, responsiveness, the shape of transitions, joint limits, the camera's framing; baselines to compare with | `aq` (the figures as drawn, every frame while the probe is on) |
| [moves.md](docs/moves.md) | `goto wall`, `goto open`, `rush` | `move`, `stamina`, jumps, rolls |
| [farm.md](docs/farm.md) | `farm` (the farms' vehicles: stand by one, put one down, ride, hitch, drop) | `farm`, `farm_*` (the farm near him, its vehicles, what he has taken, what he is on), `tow`, `tow_*` (the trailer) |
| [plant.md](docs/plant.md) | `plant` (the building site's dumper: one under him, one parked at a point, its skip tipped); `spawn dumper` | `plant_*` (the dumper he is on, its skip, the site's dumpers) |
| [site.md](docs/site.md) | `site` (the building site's people: stand at a place of it, see to its people now, the watchman in front of him) | `site_*` (its hours, who is about, the watchman and his dog) |
| [moto.md](docs/moto.md) | `moto` (the scramblers: a rec, a left bike, ride, aim, knock off, throw) | `moto_*` (the bike he is on, bikes about), `car_soft`, `scram_*` (the lads), `dumps_gone` |
| [dev.md](docs/dev.md) | `dev` (invulnerable, no police, save now); the dev menu (`?dev=1`, F9) and `story jump`, `story tp`, `story list` | `dev_god dev_noheat`, the page's `dev_*` |
| [eggs.md](docs/eggs.md) | `eggs` (the mushroom and the clock trees, the bag of dust and the Genie, the man by the yard; the arcade pair behind the pub) | the `eggs_*` fields |
| [derby.md](docs/derby.md) | `derby` (the van count, a van to drive on, the round now or off, by a wreck, his van driving itself) | the `derby_*` fields |
| [police.md](docs/police.md) | `stinger lay\|chase\|throw\|pull\|clear\|hole`; the rule `arms` | `cops_truncheon`, `cops_squared`, `cops_aiming`, `armed_officers`; `stinger*`, `tyres_flat`, `tyres_holed` |
| [scooters.md](docs/scooters.md) | `scooter` (the mobility scooters: one under him, one parked, an old lad riding one); `spawn scooter` | `scoot_*` (the scooter he is on, the riders about, those come off theirs and taken) |
| [proficiency.md](docs/proficiency.md) | `prof` (the Pavement Proficiency: a cone course for the scooter laid, ridden by a bot, taken up; `?prof=1` in play) | the `prof*` fields |
| [races.md](docs/races.md) | `races unlock\|lock`, `race route list\|show\|drive\|look\|stop\|hide` (the scooter race routes: opened by the Pavement Proficiency, one shown by its cone gates, the bot that rides it) | `race_*` (open or not, the route shown, the checkpoints passed, the bot) |
| [pad.md](docs/pad.md) | none: the runners' step `pad` drives a stand-in controller (the layout, dead zones, prompts, rumble, checking a real pad) | the page's `pad_*`, `menu_open`, `more_open` |
| [mobile.md](docs/mobile.md) | none: phones and tablets (landscape only, the render scale, a phone's preset, safe areas) and full screen; `#@ device <name>` emulates one in a scenario, `node phones.mjs` shoots them all | the page's `mobile_*`, `rotate_*`, `fs_*`, `render_*` |
| [firsts.md](docs/firsts.md) | `firsts reset` (the first-time hints of the controls: none told yet) | `firsts`, `first_hint`, `firsts_new`, `hints`, `on_home`, `on_home_hold`, `on_homes`; the page's `toast_text`, `toast_last`, `big_text`, `map_route` |
| [telemetry.md](docs/telemetry.md) | none: the page's anonymous stats (`?stats=1` under the harness; the steps `page stub telemetry`, `page stats flush`, `page hide`, `page show`, `page leave`; the integration test against a real sentinalysis daemon and hub) | the page's `telemetry_*` |
| [patrol.md](docs/patrol.md) | none: `node patrol.mjs` sweeps the map for visual bugs (every place, junction, bridge, district edge; shots, sheets, manifest, findings report, repro scenarios) | none |
| [playthrough.md](docs/playthrough.md) | none: `node playthrough.mjs` plays every story scene through at real speed (walked, driven, ridden; one by one or `--continuous`), films it as MP4, logs the game, checks the log for bugs and writes a report with videos, timelines and findings | none |

The page adds the `radio_*` fields itself (the `radio` step above). The snapshot is sent every
frame under the harness (`App::snapshot`, `core/src/app.rs`); add a field there, to
`SNAPSHOT_KEYS` and to a file here when a task needs to assert on something new.

## Blender asset pipeline

Detailed models are built in Blender by scripts in `assets/` and shipped as a mesh file plus a baked
texture; the game never needs Blender at run time.

    node harness/blender.mjs serve            # headless Blender with the bridge on port 9877
    node harness/blender.mjs run assets/vardo.py --port 9877
    node harness/blender.mjs status           # the Blender the user has open (port 9876)
    node harness/blender.mjs exec "import bpy; result = {'objects': len(bpy.data.objects)}"

`blender.mjs` talks to the Blender Lab "MCP" add-on's socket bridge. Use the headless one (9877) for
builds and bakes; the user's own Blender (9876) only when they should see the result.

- `assets/hwm.py` - the kit: bmesh primitives (box, lathe, sweep, tube, grid, skin), materials with
  grain and wear, and `finish()`, which unwraps everything into one atlas, bakes colour and ambient
  occlusion, exports `game/assets/<name>.{hwm,png}` and renders previews to `assets/out/`.
- `assets/vardo.py` - the wagon and hearth (one static part). `assets/horse.py` - the cob, as 14
  rigid parts with pivots, animated in `beasts.rs` (`animate_horse`); it bakes the piebald coat and
  three more on the same unwrap (`finish(variants=...)` -> `horse_{bay,skewbald,grey}.png`).
  `assets/cart.py` - the trap (body and two wheels). `assets/hound.py`, `assets/hare.py` - the
  running dog and the hare. `assets/trees.py` - trees.
- `assets/cars.py` (`assets/CARS.md`) - the eight vehicles: body, paint, four wheels, two front
  doors, roof-light lenses, the van's rack. `assets/people.py`, `assets/props.py`
  (`assets/PEOPLE.md`) - the townspeople and police on the player's parts and pivots, and the
  street and job props. `assets/prison_gate.py` - the details of HMP North Sands' gatehouse
  (the masonry is the town's, `map/src/town/gatehouse.rs`), the gate leaves and wicket as parts
  of their own. `assets/town_hall.py` - Skelby Town Hall, the whole building as one model
  (modules baked once and set down many times on one atlas; its parts are its levels of
  detail; placed by `map/src/town/places/townhall.rs`). The game takes its part lists from the `.hwm` files and the seat, lamp and
  wheel numbers from `car_<kind>.json`, so a re-export with the same part names needs no code change.
- `assets/player.py` - the player, as 11 rigid parts on the game's skeleton (pivots must agree with
  `models.rs` HIP_Y, KNEE, SHOULDER_*, ELBOW, HAND). `quick=1 only=head views=head_front` renders
  unbaked previews in seconds (`assets/out/player_q_sheet.png`); a full bake takes about 4 minutes.
- Loop: edit the script, run it, **look at `assets/out/<name>_*.png`**, repeat; only then rebuild the
  game and check it in a scenario (`home` shows the wagon and horse).
- After a bake, run `cargo run --release --manifest-path tools/maps/Cargo.toml` (seconds; only
  what changed is redone, `--all` forces). What changed is told by content, not by file times:
  `game/assets-webgpu/sources.txt` keeps a hash of what each file there was made from, and the
  core test `the_webgpu_assets_are_made_from_the_delivered_ones` fails, naming the command, when
  `game/assets/` no longer matches it: commit `sources.txt` with the files. It writes
  `game/assets-webgpu/`, the files the WebGPU client downloads besides the colour atlases: `<name>_n.png` (normal map, x and y only, at the
  size shipped: 1024 for the player, wagon, horse and trees, 512 for cars, as delivered for the
  rest), `<name>_r.png` (roughness and metallic, occlusion channel blanked, 512 or 256) and
  `<name>.hwm.z` (the mesh, zlib). Sizes are in `normal_size` / `orm_size` in `tools/maps/src/main.rs`.
  It also bakes the textures `map/src/tex.rs` generates into `game/assets-webgpu/ktx2/gen/`
  (`tools/maps/src/gen.rs`; `-- --gen` does only that), which the client downloads instead of
  generating them at start-up: after changing `tex.rs` (a new texture included) re-run it and
  commit the folder; the core test `the_baked_textures_are_what_generate_makes` fails until you
  do. Until then the client generates what is not baked, as it does all of them under `?tex=png`.
  A model whose files are missing there fails the WebGPU client's loading with its name; a model
  without maps at all (`prop_beacon`) is listed in `webgpu/src/mats.rs` `maps_name`.
- Game side: `map/src/meshgen.rs` (`parse_hwm`, the `shipped!` list, sorted by name, that becomes
  `MODEL_FILES` and gives each model its atlas, the texture of the same name; `*_models()`,
  `car_info`, `split_glass`; the prop files by kind, `PROP_FILES`; the person models are the rows of `map/src/look.rs` `PEOPLE`),
  `map/src/tex.rs` (`tex::shipped_png`; a coat that shares a model's mesh is a line of its own in
  the texture table, `textures!`), placement in `town.rs` (`Gen::model0` for fixed
  scenery), moving parts in `render.rs`. The WebGL client compiles the files in (core features
  `embed-models` and `embed-textures`, `meshgen::embedded_png`); the WebGPU client downloads
  `assets/<name>.png`, the cars' `.json`, and `assets-webgpu/<name>.hwm.z`, `_n.png`, `_r.png` at start-up (`webgpu/src/lib.rs`, `load_step`),
  so a new file must be in the `shipped!` list to be fetched.
- Characters are either eleven rigid parts ("HWM2") or one skinned mesh ("HWM3": a mesh `skin`
  whose vertices each follow up to four bones, and a list of bones; the format is written out at
  `meshgen::parse_hwm_file`). The game tells them apart per file, so the two kinds can be mixed.
  For a skinned one `render::build_human` makes the same part nodes as ever, without meshes, and
  they are the bones (`body head thigh_l/r shin_l/r upper_l/r fore_l/r hand_r`, at the joints of
  `models::rest_joints`); the file's helper bones (`hip_*`, `knee_*`, `shoulder_*`, `elbow_*`,
  `neck`) are placed after every pose halfway between the two parts they join (`pose_helpers`).
  Both clients skin on the graphics card: `gfx::Scene::skinned` is the node, Bevy's `SkinnedMesh`
  and Fyrox's surface bones draw it. Scenario `joints` is for looking at every joint bent; the
  tests `shipped_skinned_characters_fit_the_games_skeleton` and
  `every_shipped_character_builds_and_a_skinned_one_starts_on_its_bind_pose` check a new file.
- `remote.sh` sends this checkout's `game/assets-webgpu/` to the build machine and does not bring
  it back, so after a bake make the WebGPU files there and fetch them before a WebGPU run:

      CAG_SLOT=<yours> harness/remote.sh sh 'cargo run --release --manifest-path tools/maps/Cargo.toml'
      rsync -az -e "ssh -p 2323 -o BatchMode=yes" ws@192.168.1.120:eggbox/cag-work/<yours>/game/assets-webgpu/ game/assets-webgpu/
- How a client shades them is the material id on each surface (`gfx::Mat`): `Tex` (the atlas),
  `Tint` (atlas times a colour: car paint, bins), `Glass` (see-through on WebGPU, the painted pane
  on WebGL: car windows, and the phone kiosk's part `glass`, kept apart from the rest of the
  model by `Gen::model0`), `Burnt` (wrecks), `CarLamp` (head and tail lamps after dark), `Beam` (the light column
  over a job marker; WebGPU only).

## Coordinates

The land has height: in code ask `footing::at(x, z, who, hint)` what something stands on there (`map/MAP.md`, "What stands on it"; `world::ground_y` is the bare land, for builders); `tp` and `photo` already follow the ground.
`cargo test -p chore_core --release map_overview -- --ignored --nocapture` prints every named
place with its coordinates and where `place` stands you, and the named roads with their ends.
`map/MAP.md` describes the map files.

x runs east (the sea is east of x = 262 or so; the coast curves), z south. Roads go where
`map/data/network.txt` draws them, so a scenario that drives by key should put the car on a lane
first (`cartp lane <x> <z> <heading>` snaps to the nearest one going that way) and keep to main
roads: Moor Road and the High Street (west to east along z = -560 or so), Staithe Bank, the Coast
Road (north to south along x = 50..100), Langrigg Road (north to south along x = -900), Garth
Road (x = -80, the start), the Skelby Bypass (south-west of the town, over Langrigg Road on a
bridge at (-905, 548)). The player starts at (-72.7, 16) on Garth Road beside a parked hot hatch
at (-75, 16). The Green, with the wagon and horse, is round (-40, -40). Horses: the player's cob
(-52.5, -51.5) and a neighbour's skewbald mare (-21, -60) on The Green, a tethered cob on some
greens and lane verges, loose cobs on Cob Close (-110, 456) and Lonnen Field (-1480, -440), five
tethered at the Fair Field (-290, 432) and nine more in a line behind them, so that every coat
(`map/src/coats.rs`) is there; coursing on Hare Ings (-1000, 205) (`goto loose`, `goto green`,
`goto verge`, `goto course`).

| Place | x, z | | Place | x, z |
| --- | --- | --- | --- | --- |
| Skelby Market Place | -595, -606 | | Hartwell's Yard (scrap) | -276, -996 |
| Skelby Post Office | -519, -610 | | Skelby Power Station | -39, -1092 |
| St Hilda's Church | -509, -719 | | Beckfoot Gas Works | -523, -1148 |
| Skelby Bus Station | -692, -509 | | Beck Lane Ground (football) | -780, -1034 |
| The Wagon and Horses | -589, -501 | | Skel Beck | winds about z = -920, x -2900..70, into the harbour |
| High Street | z = -555, x -880..-320 | | Skelby Viaduct | x = -1320, z -1120..-720 |
| Staithe Bank terraces | -200, -650 | | Raven Howe Mast (Skelby Moor) | -1880, -1320 |
| Staithe Fisheries (chippy) | -39, -504 | | Howe Top (trig point) | -1560, -1240 |
| Coronation Amusements | 130, -500 | | Blea Rigg Mine (engine house) | -1640, 840 |
| Skelby Pier | 196..318, -520 | | Langrigg School and field | -938, -145 and -1004, -132 |
| The Vertical Pier (its look-out: `tp 183 -443.8 0 30`) | 183, -440 | | | |
| Whinney Garth Shops | -125, 41 | | The Heights (tower blocks) | -980, -680 |
| Pigeon Bank Allotments | -110, 343 | | Howe Bank Estate and Parade | -763, -1267 |
| Howe Hill Cemetery | -424, 370 | | Fair Field (horse fair) | -290, 432 |
| Coble Landing (the quay by the harbour) | 112, -880 | | Skelby Station and the level crossing | -1351, -513; Moor Road crosses the line at -1320, -548 |
| Staithe Steps (path) | z = -650, x -392..84 | | Church Street | -400, -560 round the church to -652, -557 |
| Beck Lane / Beckside | x = -850 / z = -866 | | bus route 12 Circular | High Street, Staithe Bank, Coast Road, Beckfoot Road, Beck Lane |
| The Drovers Arms | -548, -116 | | farms | Nab (-120, 590), Ings (-680, 700), Low Carr (-1650, -500) ... |
| The Ship Launch | -183, -611 | | The Miners Arms | -1018, -338 |
| Savemore Supermarket | -433, -516 | | Kwik Valu | -1081, -512 |
| Skelby Bypass bridge | -905, 548 | | HMP North Sands | 172, -2130 |
| Mallone's Warehouse (the docks, `place mallone`) | 196, -1014 | | The Staithe (its quay) | 205, -985 |

In a plain `tp x z heading` shot the follow camera may not end up looking along the heading;
`orbit 180 ...` after it always does.

## Where things live

The core, two crates: `chore_map` in `map/src/` (`models.rs`, `roads.rs`, `plan.rs`, `town.rs`, `tex.rs`, `docks.rs`, and
`world.rs`, `meshgen.rs`, `gfx.rs`: the map, its textures and meshes and the scene description) and
`chore_core` in `core/src/` (the rest), which re-exports the map's modules (but `plan` and `signfont`) at the same paths:

- `models.rs` - the joints every character shares, the four weapon shapes (`weapon_geo`), the windbreak
- `render.rs` - poses the scene description (`gfx.rs`): cars (`car_surf`, `build_car`: tinted paint, wheels, doors, lamps, roof lights, wrecks, the simple far form), people (`person_surf`, `look_surf` (the model and size of a `look::Look`), `build_human`: rigid parts or one skinned mesh on the same part nodes, `pose_human`: walk/aim/sit animation, `pose_helpers`: the skin's joint bones, `seated_gait`: at the wheel), `board_pose` (getting in and out), the passenger of a lift, loads on a roof (`sync_load`), job markers (`build_marker`), `sync_trap`, `pose_ragdoll`, particles, the far terrain
- `beasts.rs` - the animals' nodes and gaits: `animate_horse` (graze, walk, trot, canter), `animate_dog`, `animate_hare`, the harness
- `animals.rs` - simulation of horses on greens and in fields and of the coursing, `find_place`, and their tests
- `roads.rs`, `roads/*.rs` + `map/data/network.txt` (`map/MAP.md`) - the road network: the graph, its district generators and plots (`layout.rs`, `patterns.rs`), the ground graded to it and its bridges (`ground.rs`), points beside the roads for whatever needs somewhere to be (`spots.rs`), the map pictures (`picture.rs`)
- `plan.rs` + the other `map/data/*.txt` - what lies under the network: heights, what grows in the fields, the country's names, where the viaduct and pier stand, the street names
- `sim/crowd.rs` - people at places: who stands, browses, queues, sits or kicks a ball where, by the part of the day (`place_spots`), and how they behave (`Sim::stay_update`); `sim/bus.rs` - the 12 Circular
- `town.rs` - the builders: houses, shops, flats, sheds, gardens, street furniture; `town/graph.rs` - each 80 m tile of the town on the road graph (ground, roads, junctions, bridges, plots, places, fields, the far stand-ins, the page's map); `town/places.rs` and `town/places/<kind>.rs` - the kinds of named place, a file each, and their table (`places::KINDS`); `town/water.rs` - cobles and the outfall; `town/rail.rs` - rails on the viaduct; `town/signs.rs` - name plates, fingerposts, town signs, bus stop flags; `town/far.rs` - shared bits of the low-detail stand-ins; `town/dress.rs` - where light comes from after dark (`Parts::lights`), trees at three levels of detail, hedge sprays
- `fx.rs` - fire, smoke, embers, sparks, debris, drops and soot: simulated particles and the fires of burning cars by the stage of the burn (`car_fires`), handed to a client as `gfx::Scene::sprites` (WebGPU) or posed as plain spinning nodes (WebGL); fire lights go into `Scene::lights` (`LightKind::Fire`)
- `tex.rs` - procedural textures and facade atlases
- `sim.rs` - gameplay simulation and its unit tests (the trap is `CarKind::Trap`; getting in and out is `Board` / `update_board`); `ragdoll.rs`; `sim/moves.rs` - the player on foot: sprint and breath, the high jump and what he can stand on (`footing`, `world::top_under`, `world::collide_circle_at`), rolls, the fall that ends in a ragdoll; `render/moves.rs` - his body for them, over `pose_human`
- `jobs.rs` - jobs, work boards, reputation, owned vehicles, the save string, and their tests
- `boxing.rs` (a fighter's state, the moves, the styles, the poses), `fight.rs` (punches landing, the guard and slips, opponents' heads, turns in a group, street fights and the police, fair fights and their venues, the fight camera, `box` commands), `gang.rs` (Mallone's turf, lookouts, threat, lads and motors, fronts, `gang` commands), `prejudice.rs` (stop and search, shopkeepers, the heat bias, the Gazette, `prej` commands), `driven.rs` (somebody else at the wheel), `ride.rs` (riding along beside the driver of somebody else's trap), `render/fightgfx.rs` (the Gazette's billboards, the ring, Mallone's boards); hooks marked `BOXING HOOK`, `GANG HOOK`, `PREJUDICE HOOK`, `DRIVEN HOOK`, `RIDE HOOK`
- `docks.rs` - the plan of the docks and Mallone's warehouse as data: rooms and ceilings, openings, racking, pallets, lights and the light at any point (`light_at`), the guards' paths and rounds, the things F does, the ladders; `town/docks.rs` builds it (the shell with its roof-lights, the racking and product, the store room and office, the quay, cranes, containers, kennel, cabin, sodium lamps, the chain-link fence and gate); `stealth.rs` - guards (sight cones, the meter, states), noise, crouching, distractions (thrown bolt, dogs, fire, a dropped pallet, the fuse), the store room's door and what opens it, the alarm, being caught, the ways out, and their tests; `render/stealthgfx.rs` - the door, the kennel's gate, the dogs, a fire's light. Hooks marked `STEALTH HOOK`
- `app.rs` - the frame loop, snapshot, HUD and audio feeds, `app/commands.rs` its harness commands, `feature.rs` the features wired into it (each in its own file: `fight::Fists`, `jobs::Work` ...); `js.rs` - the `window.hw` bridge
- `story.rs`, `story/*.rs` - the story pipeline (parse, check, voice scripts, scenarios) and the director that plays `story/` scenes

The client and the page:

- `webgpu/src/lib.rs` (boot, loading, frame, the quality setting), `mirror.rs`, `mats.rs`, `sky.rs` (light, atmosphere, haze and fog, time of day, post-processing, every `gfx` setting), `lights.rs` (street lamps, shop fronts, headlamps as real lights), `surfaces.rs` + `ground.wesl` (wet ground that mirrors the scene) + `leaf.wesl` (foliage in the wind), `grass.rs` (tufts near the camera), `rain.rs`, `paint.wesl`, `fire.rs` + `fire.wesl` + `heat.wesl` (the sprites of `fx.rs`: flames, lit smoke, embers, soot, heat shimmer), `assets.rs`
- `executor-wasm/main.js` - HUD, audio, input, loading the client, the `window.hwTest` hooks this harness calls; `executor-wasm/gamepad.js` - the controller (`docs/pad.md`)

The harness:

- `harness/lib/` - what every runner shares: `serve.mjs` (the static server: the page, a folder
  under a prefix, audio by ranges, the radio's track list), `browser.mjs` (Chromium with WebGPU,
  opening the game, its errors, filming by the screencast), `steps.mjs` (scenario steps, `expect`
  and `until`, the input and time steps), `snap.mjs` (the game on a page: snapshot, calls, waits on
  the game clock, `until`, letting a line finish), `args.mjs` (options; `--client webgpu` kept as
  a no-op)
- `anim.mjs` with `anim/` (`screen.mjs`, the screen layer; `png.mjs`; `baseline.txt`) - the
  animation audit (docs/anim.md); its pose layer is `core/src/render/animqa.rs`
- `hw.mjs`, `cutscenes.mjs`, `mouth.mjs`, `patrol.mjs`, `load.mjs`, `gpu/gpuprobe.mjs`, `gpu/drive.mjs` - the
  runners, each on `lib/`; `playthrough.mjs` with its parts in `playthrough/` (`script.mjs` what is
  played, `play.mjs` playing it, `page.mjs` the logger and driver in the page, `route.mjs` routes
  on the road network, `film.mjs` the video, `analyse.mjs` the checks, `report.mjs` the report)
