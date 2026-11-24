# Play-test harness

Drives the real WebAssembly builds in headless Chromium (either client: the Fyrox/WebGL2 one, which
is the default, or the Bevy/WebGPU one with `--client webgpu`): scripted keys and mouse, camera control,
slow motion, screenshots, a contact sheet per run, and a JSON snapshot of the simulation to assert on.
It exists so that changes can be judged by looking at the game, not by reading the code.

    cd harness
    npm install                      # once (Playwright)
    node hw.mjs build                # cargo test (core) + wasm-pack build of the WebGL client (--no-test to skip the tests)
    node hw.mjs build --client webgpu   # ... of the WebGPU client (about 4 minutes); --client all for both
    node hw.mjs list                 # scenarios
    node hw.mjs run player walkcycle # run scenarios -> out/<name>/
    node hw.mjs do "tp -40 -30 0; orbit 0 2 1.6 1.5; shot face" --name face
    node hw.mjs run smoke --client webgpu   # the same scenario on the WebGPU client -> out/webgpu/smoke/
    node hw.mjs serve 4173           # play by hand at http://127.0.0.1:4173  (add ?client=webgpu)

`run`/`do` start their own web server on a free port, so nothing else needs to be running. Exit code
is 1 if an `expect`/`until` fails, a step fails, or the page logs an error.

## Two clients, one set of scenarios

Both clients run the same `chore_core::app::App` (simulation, animation, commands, snapshot), so every
scenario, step, command and snapshot field works on either. `--client webgl` (default) runs the
Fyrox build in `executor-wasm/pkg/` and writes to `out/<scenario>/`; `--client webgpu` runs the Bevy
build in `executor-wasm/pkg-webgpu/` (the page is opened with `?client=webgpu`, Chromium gets
`--enable-unsafe-webgpu --enable-features=WebGPU` on top of the Metal ANGLE flags) and writes to
`out/webgpu/<scenario>/`, so the two can be laid side by side. `out/reference-webgl/` holds the WebGL
shots taken before the WebGPU client existed. Each run prints the mean and lowest frame rate over
its shots (also `fps` in `report.json`). `HW_CLIENT=webgpu` in the environment is the same as the flag.

Two things exist only on the WebGPU client: `time <0-24>` changes the light (the WebGL client keeps
its one morning and just records the hour), and `gfx <name> <value>` tunes the renderer live.
Scenarios `haze` and `dusk` show them off, and `materials` is for judging surfaces: close views
under raking light of the wagon, horse, player, townspeople, car paint, glass, road, brick and
slate at morning, noon and dusk. For the light, weather and vegetation: `night` (an estate
street, the High Street, the Front and the pier at 22:00, police lights), `headlamps` (a car on
a dark lane), `wet` (the High Street after rain at dusk, at night with rain falling, and dry,
damp and wet at noon), `views` (Howe Top and Blea Rigg at first light, noon and dusk) and `veg`
(Hagg Wood, a hedgerow lane and the grass of The Green at boot height, with bursts for the wind). `fire` sets cars alight on The Green
and films them through the burn: the engine catching, the explosion, the wreck ablaze near, at 30 m
and 80 m, toward and away from the low sun, smouldering a minute later, at noon, at dusk, and three
at once at night (it checks the frame rate with three burning in view).

The WebGPU client has a quality setting, `?quality=low|high` in the page's address (high is the
default); `--quality low` runs a scenario with it. Low turns off: reflections of the scene in wet
ground and car paint (wet roads only darken and gloss), puddles, wind in trees, hedges and
grass, grass tufts and flowers, headlamp shadows and contact shadows, and all but the nearest 21
of the lights after dark (high: 86). `--uncapped` lifts the browser's 60 frames a second so that
a run shows what frames cost (`fps` in the report is then the real rate).

`node load.mjs [--client webgpu|webgl] [--runs 3] [--pkg <folder>]` measures start-up: megabytes
downloaded by kind of file and seconds until the game is ready, on a local server with nothing
cached (`--pkg` serves another build in place of the present one, to compare).

## The town and where to stand in it

The town is built on the road network of `core/map/network.txt` (`core/MAP.md`), which moves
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
and the frame rate), `signs` (a name plate, a fingerpost, a town sign, a bus stop close up).
Fighting and the town's answer to him: `boxing` (the moves in slow motion, a hit taken, a
knockdown and getting up, three men taking turns, onlookers, the police), `fair-fight` (the ring
behind a pub and on the Fair Field, the bill, the count, the purse), `gang` (a lookout ringing
ahead, Mallone's ground on the map, his lads, his fronts, his motors boxing a car in, backing off).
The docks and the warehouse escape (`core/src/docks.rs`, `core/src/stealth.rs`): `docks` (Mallone's
warehouse on the staithe from the road and the air, the gate, the north yard, the quay and cranes,
the kennel, a walk along the quay, the same at night under the sodium lamps), `warehouse` (in at
the door and through every room: loading floor, lit and dark aisles, the back, office, store room;
day and night), `stealth` (seen in the light / not crouched in the dark, running heard, a thrown
bolt pulling a guard off his round and back, the dogs let out, the heap set alight, the alarm and
being caught), `escape` (the captivity start, the door holding, the key, out by the van and out
over the water, up a ladder).

    CAG_SLOT=<yours> harness/roads-picture.sh       # the network as map pictures -> out/roads/ (look at town.png first)
    CAG_SLOT=<yours> harness/remote.sh sh 'cargo test -p chore_core --release graph_ -- --nocapture'
## Output (`out/<scenario>/`, or `out/webgpu/<scenario>/`)

- `NN-label.png` - one file per `shot`
- `contact.png`  - every shot of the run on one sheet; look at this first
- `report.json`  - per-shot simulation snapshot, `state` records, check results, console errors

## The loop

1. Pick a task from `TASKS.md` (or write one: what is wrong, which shot shows it, how to tell it is fixed).
2. Run the scenario named in the task and look at `contact.png`, then individual shots.
3. Change the code (`core/src/*.rs` for what happens and how things move, `webgpu/src/*.rs` or
   `game/src/backend.rs` for how a client draws it, `executor-wasm/main.js` for the page).
4. `node hw.mjs build`, re-run the same scenario, compare the shots with what the task describes.
5. Run `node hw.mjs run smoke` before finishing; it must pass.
6. Update `TASKS.md`: mark the task done with one line on what changed, and add any new problems you saw.

Do not run two builds in parallel, or a build during a scenario run you want frame rates from.

## Using the build machine (Mac Studio)

A faster machine on the local network does the heavy work; files are still edited, and
screenshots still read, in this checkout. `harness/remote.sh` syncs the working tree there, runs
the command, and brings the results back (`harness/out/`, the built clients, `game/assets/`):

    harness/remote.sh status
    CAG_SLOT=<yours> harness/remote.sh build --client webgpu --no-test    # about 3 min first time, much less after
    CAG_SLOT=<yours> harness/remote.sh run smoke districts --client webgpu
    CAG_SLOT=<yours> harness/remote.sh do "tp -40 -30 0; shot x" --name x --client webgpu
    CAG_SLOT=<yours> harness/remote.sh test                                # core unit tests
    CAG_SLOT=<yours> harness/remote.sh blender run assets/vardo.py         # bake there, assets come back

Each slot is its own folder and build output on the remote machine, so agents working at the same
time should each pick a slot name and keep to it: their builds then run in parallel and never see
each other's half-built output. Always run scenarios through `remote.sh run` after a remote build
(a local `node hw.mjs run` would use whichever client was fetched back last). Commands appear as
windows in the `chore-a-gry` tmux session on that machine.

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
| `reload` | reload the page in the same browser context: saved progress (localStorage) survives, everything else restarts |
| `hud on\|off` | show or hide the HUD overlay in screenshots |
| `radio tone [s]\|next\|on\|off\|key KeyR\|KeyN\|duck 1\|0` | the car radio (`executor-wasm/main.js`): `tone` puts three test tones of `s` seconds in place of the author's tracks (the build machine has no `assets/music`), `key` presses the real key, `duck` is what a line of dialogue does. Snapshot fields `radio_ready radio_tracks radio_on radio_heard` (0 none, 1 in a motor, 2 from a pub door) `radio_track radio_idx radio_pos radio_vol radio_hud radio_duck radio_playing`; scenario `radio` |
| `map big\|small\|<px per m>` | the page's map: `big` is the whole-town map in the middle of the screen (the `M` key), `small` the round one, a number its scale (1.15 is the game's) |
| `shot <label> [x y w h]` | screenshot, optionally clipped to a rectangle in pixels |
| `burst <label> <count> <gap s> [x y w h]` | a series of shots, for looking at motion |
| `state [label]` | record the snapshot in the report and print it |
| `expect <field> <op> <value>` | assert on the snapshot. Ops: `== != > < >= <= ~` (`~` = contains). A field the snapshot does not carry fails, whatever the op (`app::SNAPSHOT_KEYS` lists them all; some, like the `job_*` fields, are only there at times) |
| `until <field> <op> <value> [timeout s]` | wait until true, fail on timeout (default 15 s of the game clock); a field that never turns up fails |

Game commands (executed inside the game; implemented in `App::command`, `core/src/app.rs`). A
command the game does not know, or one without the numbers it needs, logs an error and so fails
the run:

| Command | Meaning |
| --- | --- |
| `tp <x> <z> [heading]` | move the player (leaves any car, clears a ragdoll) |
| `face <heading>` | turn the player. Heading 0 faces +z (south), 1.571 faces +x (east, the sea) |
| `look <yaw> [pitch]` | aim the normal follow camera |
| `orbit <deg> <dist> <cam height> <target height>` | camera on a circle round the player: 0 = facing them, 90 = their left side, 180 = behind. `orbit off` to stop |
| `photo <x y z> <tx ty tz>` | fixed camera at a point looking at a point; each y is height above the ground there. `photo off` to stop |
| `aerial <height> [back] [bearing]` | high camera over the player looking down at them: `height` m above the ground, `back` m behind (default 0.6 x height), looking along compass `bearing` (0 north, 90 east, the sea). Cells load round the player, so `tp` first. `aerial off` |
| `place <name>` | stand on the pavement (or verge) of the road in front of a named place, facing it (any part of its name: `place hartwell`, `place market`); follow with `orbit 180 <dist> <height> <target height>` to frame it |
| `street <name>` | stand on the pavement half way along the longest stretch of a named road, looking along it (`street high street`, `street keld road`) |
| `placecam <deg> <dist> <cam height> <target height> <name>` | stand in front of a named place and fix the camera on it: `deg` round from straight out of its front (anticlockwise on the map), `dist` from its middle, the heights above the ground. `photo off` to stop |
| `speed <f>` | time scale: 0.2 = slow motion, 0 = frozen, 1 = normal |
| `seed <n>` | every random choice from here on (traffic, dispatch, people, crowds, fights, the gang, the animals, the effects) comes from seed `n`. Every run opens on the same seed (`app::SEED`), so this is only for trying other draws |
| `time <0-24>` | hour of the day (default 6.25, the low morning sun over the sea). On both clients it decides who is about at the places (`core/src/crowd.rs`: morning 5-11, day 11-17, evening 17-22, night); on the WebGPU client the sun, sky, mist, exposure, lit windows and street lamps follow it too; sunset is about 20.5 |
| `gfx <name> <value>` | WebGPU client only: change a renderer setting while it runs. Names (`webgpu/src/sky.rs`, `Tune`): `ev` (exposure offset in stops), `mist` (per km at noon), `mist_h` (m), `bloom`, `glow`, `window_day`, `window_night`, `lamp_day`, `lamp_night`, `shadow_far`, `shadow_near` (m), `env`, `ambient`, `ssao` (0/1), `taa` (0/1); materials: `maps` (0 = the Blender models as they were before their normal and roughness maps), `ao` (1 = also bind the maps' occlusion channel; needs maps made with `tools/maps --full`), `nflip` / `nflip_gen` (1 = flip the green of the models' / the generated normal maps, to check the convention), `paint_rough`, `paint_var`, `paint_coat`, `coat_rough`, `flake`, `skyline` (car paint, see `webgpu/src/paint.wesl`), `glass_rough`, `glass_tint`, `ground_refl`, and `r<texture id>` (roughness multiplier of one generated texture, `gfx r0 0.8` = tarmac); weather: `wet` (0 dry .. 1 just rained on: darker, glossier ground with puddles; default 0.3), `puddles`, `rain` (0-1: streaks in the air, rings on the puddles), `ssr` (0 = wet ground and paint mirror the sky only), `ssr_steps`, `ssr_thick`, `ssr_reach`; air: `mist` (haze per km), `mist_h`, `mist_dawn`, `fog` (morning fog on the low ground, per km), `fog_h`; after dark: `lights` (0 = lamps glow but light nothing), `light_n` (multiple of the light budget), `lamp_lm`, `spill_lm`, `head_lm`, `tail_lm`, `blue_lm`, `head_shadow`, `contact`, `moon`, `ambient_night`, `stars` (0 = no stars or moon's disc); day colour: `fill_grey` (the flat fill's colour, 0 sky blue .. 1 grey), `wb` and `wb_g` (white balance by day, warmer and greener: what keeps paving in shade grey), `shade_sat` (colour kept in the darker parts by day); vegetation: `wind` (0 still, 1 a breeze), `leaf_glow`, `grass` (0 = no tufts); fire and smoke (`webgpu/src/fire.rs`, `FireTune`): `flame` / `flame_night` (brightness of flames, embers, sparks by day / after dark, screen units: 3 / 1.4), `ember` (embers, multiple of `flame`), `smoke_lit` (sun and sky on smoke, 1 = physical), `smoke_glow` (fire light on the smoke above it), `smoke_alpha`, `soft` (metres over which smoke and flames fade into what they meet), `heat` (shimmer over flames, 0 = off; high quality only), `fire_lm` (a car fire's light, Bevy lumens), `fire_shadow` (1 = the nearest fire casts shadows). On both clients, the effects themselves (`core/src/fx.rs`, `Tune`): `fx_smoke` (puffs a fire gives off, multiple), `fx_smoke_life`, `fx_smoke_size`, `fx_flame` (flame size), `fx_embers`, `fx_wind` (m/s aloft: how far the column leans), `fx_lod` (metres: beyond, fewer larger puffs), `fx_max` (sprites at most), `fx_light` (fire light power) | |
| `lineup` | park one of every vehicle and a row of characters (the ten townspeople, two bobbies, an armed officer) beside the player |
| `show <door 0-1> [steer -1..1]` | hold the doors of every parked car that far open and its front wheels on that lock, for looking at them; `show off` |
| `burn` | burn out the nearest vehicle that nobody is in (a wreck, long burnt out: a last thread of smoke) |
| `ignite [x z]` | set alight the nearest vehicle that nobody is in (to the player, or to a point): it burns from the engine bay for 3.2 s, goes up, burns as a wreck for about a minute, smoulders, and is cleared away after about three (`core/src/fx.rs`) |
| `spawn hatch\|mini\|sedan\|sports\|jeep\|van\|police\|swat` | put a vehicle 5 m in front of the player |
| `spawn bus` | put the bus on its route a leg or so short of the stop nearest the player (any other bus goes) |
| `spawn trap [coat]` | a horse and trap 5 m in front of the player, standing square across him, heading to his left. Coat: 0 piebald, 1 bay, 2 skewbald, 3 grey. Stand within 4.4 m of its middle for F to work (`tp` closer after spawning) |
| `mount` | sit the player on the nearest vehicle at once (no getting-in sequence) |
| `traffic trap [n]` | put `n` NPC horse-and-traps on lanes near the player |
| `watch trap [deg dist height]` | camera circles the nearest NPC trap: 0 = ahead of it, 90 = its left side, 180 = behind. `watch off` to stop |
| `watch bus [deg dist height]` | the same round the bus |
| `bolt [s]` | frighten the horse of the trap the player is driving for `s` seconds |
| `goto loose\|green\|verge\|course\|trap` | stand at the nearest pasture with loose horses, green with a tethered cob, lane verge with one, coursing field (a few steps from the men, facing them), or NPC trap. Searches the whole map, so the place need not be loaded yet |
| `goto plate\|fingerpost\|stop\|townsign\|board` | stand 2.6 m in front of the nearest street name plate, fingerpost, 12 Circular bus stop flag, town sign or work board (within 2 km), facing it |
| `course` | start a course now at the nearest coursing field (a hare breaks, the dog is slipped) |
| `course cam [side height]` | tracking camera beside the dog, looking at dog and hare. `photo off` to stop |
| `ped [cop\|swat] [look]` | put a character 3 m in front of the player (several are stood side by side); `look` picks who: for pedestrians `look % 10` is the model (0 tracksuit, 1 shell suit, 2 black-and-white shirt, 3 red-and-white shirt and shorts, 4 old lad, 5 puffer jacket, 6 long coat, 7 workman, 8 hoodie, 9 denim) and the tens pick one of eight heights; for `cop` 0 is the hi-vis jacket and 1 the jumper |
| `act <who> <what> ...` | make a figure perform, for close-ups (`core/src/gesture.rs`, `Puppets`). `who`: `player`, `ped` (the townsperson nearest the player, who then stands still), `all` (everyone made to act so far), `off` (let them all go). `what`: `face <expression>`, `gesture <g>` (again from its start), `hand <pose> [left\|right]`, `pose <pose>`, `look player\|cam\|ped\|left\|right\|up\|down\|ahead\|off`, `say "<text>" [secs]` (the mouth to the line's rhythm), `open <0-1>` / `shut` (the mouth), `eyes shut\|open`, `cam <deg> <dist> [height] [x z]` (a camera on them: 0 in front, 90 their left; height above their feet, 1.62 the eyes; `x z` moves what it looks at off their middle, x to their left and z ahead, for a hand; `cam off`). Names as in `docs/STORY_PIPELINE.md`, "Performance" |
| `heat <1-5>` | raise the police heat level |
| `knock <vx> <vz> <vy>` | knock the player over (ragdoll) |
| `goto wall [height] [back]` | stand `back` m (3.4) out from the face of the nearest wall (within 150 m) about `height` m high (0.95: a garden wall; 1.35 a hedge), square to it with open ground between, the follow camera behind him so that W walks at it (scenario `moves`; walls move when the town is re-laid, so find them this way) |
| `goto open [r]` | the nearest flat open ground with nothing solid and no vehicle within `r` m (8) |
| `rush <dist> <speed>` | a driverless hatchback `dist` m in front of the player coming straight at him at `speed` m/s, a touch of throttle on (for dodging it; scenario `moves`) |
| `hp <n>` | set the player's health |
| `cash <n>` | set the player's cash |
| `weapon <0-3>` | give the player a gun (0 pistol, 1 SMG, 2 shotgun, 3 launcher: `sim::WEAPONS`) and draw it |
| `job start <kind> [seed]` | start a job from where the player stands, whatever their name is worth. Kinds: `chippy scrap lift hay tarmac boot moor fetch gry stall match fair` (the last three are tied to places: market day on Skelby Market Place, a match-day fare to Beck Lane, a cob driven from Cob Close to the Fair Field). The seed picks the destinations |
| `job goto` | put the player (and the vehicle they are in) on the nearest target still to do; beside it when the target is a vehicle to get into or a spot to walk to |
| `job cancel` | drop the current job |
| `job board [camp\|<name>]` | stand at the nearest work board, the wagon's, or the board of a named place (`job board drovers`) |
| `job approach [m]` | put the vehicle the player is in on the road `m` metres (130) short of the nearest target, in the lane that leads to it |
| `job timer <s>` | set the current job's clock |
| `rep <n>` | set the player's name (reputation points) |
| `own van\|jeep\|springs\|tune` | give a vehicle or an upgrade |
| `progress save\|reset` | write progress to localStorage now / wipe it |
| `cartp <x> <z> [heading]` | move the vehicle the player is in (and stop it) |
| `cartp lane <x> <z> <heading>` | the same, onto the middle of the nearest lane going the heading's way |
| `story start\|reset\|stop\|skip\|seek <s>\|play\|next\|choose <n>\|goto\|mount <vehicle>\|flag <f> [0]\|learn <word>\|book on\|off` | the story director (`docs/STORY_PIPELINE.md`, "Harness"): jump to a scene, skip a stage, hold a cut scene at a time, answer, go where the stage wants |
| `carhp <n>` | set the health of the vehicle the player is in |
| `box spar <brawler\|boxer\|big\|coward\|mixed> [n]` | put `n` men 4 m in front of the player who are after him (fists; `core/src/fight.rs`) |
| `box venue [name]` / `box bout [style] [name]` | stand in the ring of a fair-fight venue (the Fair Field, `behind <pub>`; the nearest without a name) / and start the fight on the bill there (or with a style) |
| `box auto on\|off` / `box edge <f>` | the player fights by himself (walks in, jab, cross, hook, body, guard up for what he sees coming) / what his punches are worth, as a factor |
| `box lock` / `box ko` / `box gun 0\|1` / `box wind <f>` / `box daze <f>` / `box foe wind\|daze\|guard <f>` | square up to the nearest / put the man he is squared up to on the floor / give or take a gun / set his own or his man's wind, head (0 clear .. 1 down) or guard |
| `gang threat <0-5>` / `gang known all\|<turf>` / `gang goto <beckfoot\|docks\|howe\|carr\|skip\|club>` / `gang chase <cars>` / `gang lookout` / `gang off` | Mallone's organisation (`core/src/gang.rs`): set the threat (on his ground it is his turf's), show his ground on the map, stand on a turf or in front of a front, send his motors after the player wherever he is, put a lookout 14 m in front of the player, call it all off |
| `stealth captive` / `stealth patrols` / `stealth off` | the warehouse (`core/src/stealth.rs`): the captivity start (in the store room with nothing, the door locked, four guards on their rounds, the dogs penned, the van at the bays) / the guards and dogs without the captivity / take them away and forget it all |
| `stealth at <lx> <lz> [heading]` / `stealth cam <lx> <ly> <lz> <tx> <ty> <tz>` | stand him (the follow camera behind him, so W walks along the heading), or fix a camera, at a point of the warehouse's own frame (metres from the middle of its floor, x east, z south towards the quay; heights above the ground; `photo off` to stop). The plan is `core/src/docks.rs` (`NODES` are the guards' path points, `ROUNDS` their rounds, `SPOTS` what F does) |
| `stealth guard <lx> <lz> <heading> [round]` | one more guard at a point of that frame: standing at it facing `heading`, or walking round `0`-`3` (`docks::ROUNDS`: the floor, the back and store door, the quay, the gate and north yard) |
| `stealth give <item> [delay]` | what Sophi leaves him, `delay` seconds from now: `key` (the default: 1.2 s at the door, silent), `knife` (3 s, a little noise), `word` (2.2 s), or any other name (2 s); F at the store room's door with it opens it (`stealth::ITEMS`) |
| `stealth noise <kind> [lx lz]` / `stealth throw` / `stealth dogs` / `stealth fire` / `stealth drop` / `stealth lighter` / `stealth lights on\|off` / `stealth crouch on\|off` / `stealth unlock\|lock` / `stealth alert` | a noise (`step run land throw break fight gun dogs fire engine door`) where he is or at a point / throw a bolt as T does / let the dogs out / the heap at the back alight / the pallet pulled off the rack / the lighter from the office desk / the floor's strip lights / crouch / the store room's door / every guard on to him |
| `prej search` / `prej shop <name>` / `prej board [n]` / `prej mayhem <n>` / `prej estate <n>` / `prej flag released\|fought\|fair 0\|1` | prejudice (`core/src/prejudice.rs`): a stop and search now, stand a few steps from a shop's door, stand in front of a Gazette billboard, set the ordinary people he has hurt, his standing with the estate, what the Gazette knows |

## Snapshot fields

`t clock fps x y z heading speed phase hp armor cash weapon dead ragdoll in_car car_kmh car_hp heat cars
humans cops props cells district prompt cam[3] cam_yaw cam_pitch time_scale hour nodes place street` (`t` =
the simulation's time, slowed by `speed`; `clock` = the game clock the timed steps count; `fps`
= frames per real second; `nodes` =
scene nodes being drawn; `district` is the plan's named area inside the heartland; `place` the
landmark the player is at, `""` if none; `street` the named road, lane or path he is on or beside (`world::street_at`); `humans` counts the people at places as well as passers-by) - refreshed four times a second (`App::snapshot`, `core/src/app.rs`). Add fields there when a task needs to assert on something new.

Jobs and progression (`Sim::jobs_snapshot`, `core/src/jobs.rs`): `rep tier jobs_done owned upgrades`
(`owned` is a bit mask: 1 hot hatch, 2 van, 4 4x4; `upgrades`: 1 springs, 2 tune), `at_board` and
`offers` (the list at the board the player stands at, e.g. `hay,scrap,moor*`; `*` = locked),
`job_last` (`done:scrap`, `failed:lift`, `cancelled:hay`) and `job_last_pay`. While a job is on:
`job` (its kind, `""` when none), `job_stage` / `job_stages`, `job_text`, `job_tx job_tz job_dist`
(nearest target still to do), `job_left` (targets left in the stage), `job_timer` (-1 = no clock),
`job_cond` (load / patience / stock / bodywork, -1 = none), `job_items`, `job_blocked` (police about:
cannot hand over), `job_lent` (van on hire), `job_in_car` (sat in the job's vehicle), `job_place`.

The story (`core/src/story/director.rs`): `story_scene story_stage story_stage_id story_n story_mode
story_cut story_shot story_line story_text story_flags story_known story_words story_done
story_control story_errors` (see `docs/STORY_PIPELINE.md`). Scenarios `story-<scene>` are made by
the story pipeline (`node harness/story.mjs`); edit the scene file, not the scenario.
`node cutscenes.mjs [scene...]` films those scenarios as videos for voice auditions (cut scenes and
conversations at real speed, the rest fast-forwarded, subtitles burned in, recorded takes on the
sound track) and writes `out/cutscenes/index.html` with every line under its video; `--page`
only rebuilds the page. Run it on the build machine: `CAG_SLOT=cutscenes harness/remote.sh sh
'cd harness && node cutscenes.mjs'`, then fetch `harness/out/cutscenes/`.

The bus (`core/src/bus.rs`): `bus_dist` (metres to the 12 Circular, -1 when it is not about),
`bus_wait` (seconds it has stood at the stop it is at, 0 when moving) and `bus_stop` (the name of
the stop it is standing at, `""` when it is not).

Bridges: `car_upper` (the vehicle the player is in is on a bridge's deck, not the road under it).

Fists (`Sim::boxing_snapshot`, `core/src/fight.rs`): `fists` (no gun drawn), `box_lock` (squared up),
`box_stance box_stamina box_guard box_daze` (his, 0..1; at 1 of daze he goes down), `box_move` (the
punch he is throwing), `box_block`, `box_last` (what became of the last punch: `jab:clean`,
`cross:blocked`, `hook:slipped`, `body:counter`, `you-hit`, `ko` ...), `box_foes` (men after him and
still in it), `box_turns` (of them, those whose turn it is), `box_foe box_foe_stamina box_foe_guard
box_foe_daze box_foe_dist box_foe_down` (the man he is squared up to: style and state), `box_kos
box_landed box_taken`, `box_wins box_losses` (fair fights), `box_street` (seconds of street fight),
`bout` (`gather round count won lost`, `""` for none), `bout_count`, `bout_result`, `onlookers`.

Mallone (`Sim::gang_snapshot`, `core/src/gang.rs`): `gang_threat` (0-5, its own, not police heat)
and `gang_threat_f`, `gang_turf` (whose ground he is on: `beckfoot docks howe carr`), `gang_known`,
`gang_cars gang_car_dist gang_lads gang_lookouts gang_seen` (a lookout has him and is on the phone),
`gang_backing` (they are letting him go), `gang_calls`, `gang_last`, `gang_front` (the front he is at).

Stealth (`Sim::stealth_snapshot`, `core/src/stealth.rs`): `stealth` (guards or the captivity are
on), `guards` (standing), `guard_states` and `guard_sus` (each guard's state, `patrol suspicious
investigating alert searching fighting down`, and his meter 0..1, comma separated), `g0_state ..
g3_state`, `g0_sus`, `g0_dist` (metres to him), `g0_lx g0_lz` (where he is in the warehouse's
frame), `g0_cause` (what he last saw or heard: `saw`, a noise's name), `detect` (the highest meter),
`seen_by` (guards seeing him now), `alerted`, `suspicious` (how many), `light` (the light on him,
0..1: `docks::light_at`), `crouch`, `swim`, `swum`, `room` (`floor store office`, `""` outside),
`indoor` (0..1), `door_locked`, `door_open` (0..1), `item` (what he has to open it with), `lighter`,
`lights_off`, `fires`, `dogs_free`, `dogs_on` (dogs on to him), `noise` (the last noise) and
`heard_by` (guards that heard it), `alarm`, `caught` (fights the guards started), `recaught`
(beaten and put back), `escape` (`vehicle`, `water`, `""`).

Prejudice (`Sim::prej_snapshot`, `core/src/prejudice.rs`): `search` (`approach search leave`),
`searches search_found heat_points heat_bias`, `shop shop_mode shop_standing shop_served
shop_refused`, `mayhem`, `gazette` (the headline on the billboards), `has_gun`.
The moveset on foot (`core/src/sim/moves.rs`, posed by `core/src/render/moves.rs`; scenario
`moves`): `move` (`ground crouch air land roll rollout`, `""` in a vehicle, getting in, or a
ragdoll), `stamina` (0..1, breath for sprinting) and `blown` (ran it out: a slower sprint until a
third is back), `air_h` (feet above the ground under him), `jump_peak` (the last jump's highest
point above where he took off), `land` (how the last landing went: `land rollout fall`), `on`
(`ground built vehicle`: what he stands on), `dodge` (in the part of a roll that shots tend to
miss), `roll_dist` (metres the last roll covered), `roll_side` (`left right forward`), `fov` (the
follow camera's field of view as a multiple of the usual), `ahead` (metres to the nearest solid
thing or vehicle straight in front of him at knee height, 10 if nothing is that close: `until ahead
< 1.0` jumps at a wall or a car wherever it is). Keys: Shift sprint (8.6 m/s for 5.5 s of
breath, back in 3.2 s; walking pace is 4.2), Space jump (2.2 m standing, 2.9 m from a sprint; onto
a wall, a shed or a car he jumps at, and along it; a drop of 7.5 m or more still ends in the
ragdoll), Z rolls: left with A held, right with D, forward otherwise (or a double tap of A or D; 3.4 m in 0.62 s, a fifth
of the usual chance of being shot for the first 0.45 s). Left and right are the camera's.

Horses, traps and coursing (`Sim::animals_snapshot`, `core/src/sim.rs`): `on_trap` (driving a horse
and trap), `gait` (0 standing, 1 walk, 2 trot, 3 canter; -1 when not on a trap), `wind` (0..1, what the
horse has left for cantering), `bolting`, `car_broken` (the trap has shed a wheel), `boarding`
(`approach reach in out clear`, empty when not getting in or out; test it with `~`, an empty string
cannot be written in a step), `traps` and `trap_dist` (NPC traps about and metres to the nearest, -1
= none), `horses`, `horses_loose`, `horse_dist`, and for the nearest coursing field `course`
(`wait law run check back`), `course_runs`, `course_gap` (closest the dog got to the hare in the
last course, metres), `hare_out`, `dog_kmh`.

Getting into a vehicle takes about a second now (up to two when the player has to go round to the
driver's door), and `in_car` only turns true once he is in the seat; `until in_car == true 4` still
holds. Under `speed 0.2` allow five times as long.

`cargo test -p chore_core --release jobs_overview -- --ignored --nocapture` prints the boards near home
and what each kind of job from the wagon looks like (targets, distance, clock, pay). `tp` now also
takes the player out of a vehicle properly; use `cartp` to move the vehicle with them.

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
  street and job props. The game takes its part lists from the `.hwm` files and the seat, lamp and
  wheel numbers from `car_<kind>.json`, so a re-export with the same part names needs no code change.
- `assets/player.py` - the player, as 11 rigid parts on the game's skeleton (pivots must agree with
  `models.rs` HIP_Y, KNEE, SHOULDER_*, ELBOW, HAND). `quick=1 only=head views=head_front` renders
  unbaked previews in seconds (`assets/out/player_q_sheet.png`); a full bake takes about 4 minutes.
- Loop: edit the script, run it, **look at `assets/out/<name>_*.png`**, repeat; only then rebuild the
  game and check it in a scenario (`home` shows the wagon and horse).
- After a bake, run `cargo run --release --manifest-path tools/maps/Cargo.toml` (seconds; only
  what changed is redone, `--all` forces). It writes `game/assets-webgpu/`, the files the WebGPU
  client downloads besides the colour atlases: `<name>_n.png` (normal map, x and y only, at the
  size shipped: 1024 for the player, wagon, horse and trees, 512 for cars, as delivered for the
  rest), `<name>_r.png` (roughness and metallic, occlusion channel blanked, 512 or 256) and
  `<name>.hwm.z` (the mesh, zlib). Sizes are in `normal_size` / `orm_size` in `tools/maps/src/main.rs`.
  A model whose files are missing there fails the WebGPU client's loading with its name; a model
  without maps at all (`prop_beacon`) is listed in `webgpu/src/mats.rs` `maps_name`. The WebGL
  client compiles in the colour atlas and mesh only and never sees the maps.
- Game side: `core/src/meshgen.rs` (`parse_hwm`, the `shipped!` list that becomes `MODEL_FILES`,
  `*_models()`, `shipped_png`, `car_info`, `split_glass`), a texture id in `core/src/tex.rs`
  (`T_VARDO`, `T_HORSE` and the other coats, `T_CART`, `T_HOUND`, `T_HARE`, `T_TREES`, `T_PLAYER`,
  and the ranges `T_CARS`, `T_PEOPLE`, `T_PROPS`), placement in `town.rs` (`Gen::model0` for fixed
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
  on WebGL), `Burnt` (wrecks), `CarLamp` (head and tail lamps after dark), `Beam` (the light column
  over a job marker; WebGPU only).

## Coordinates

The land has height: use `ground_y(x, z)` in code; `tp` and `photo` already follow the ground.
`cargo test -p chore_core --release map_overview -- --ignored --nocapture` prints every named
place with its coordinates and where `place` stands you, and the named roads with their ends.
`core/MAP.md` describes the map files.

x runs east (the sea is east of x = 262 or so; the coast curves), z south. Roads go where
`core/map/network.txt` draws them, so a scenario that drives by key should put the car on a lane
first (`cartp lane <x> <z> <heading>` snaps to the nearest one going that way) and keep to main
roads: Moor Road and the High Street (west to east along z = -560 or so), Staithe Bank, the Coast
Road (north to south along x = 50..100), Langrigg Road (north to south along x = -900), Garth
Road (x = -80, the start), the Skelby Bypass (south-west of the town, over Langrigg Road on a
bridge at (-905, 548)). The player starts at (-72.7, 16) on Garth Road beside a parked hot hatch
at (-75, 16). The Green, with the wagon and horse, is round (-40, -40). Horses: the player's cob
(-52.5, -51.5) and a neighbour's skewbald mare (-21, -60) on The Green, a tethered cob on some
greens and lane verges, loose cobs on Cob Close (-110, 456) and Lonnen Field (-1480, -440), five
tethered at the Fair Field (-290, 432); coursing on Hare Ings (-1000, 205) (`goto loose`,
`goto green`, `goto verge`, `goto course`).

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
| Skelby Pier | 196..300, -520 | | Langrigg School and field | -938, -145 and -1004, -132 |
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

Shared by both clients (`core/src/`):

- `models.rs` - the joints every character shares, the four weapon shapes (`weapon_geo`), the windbreak
- `render.rs` - poses the scene description (`gfx.rs`): cars (`car_surf`, `build_car`: tinted paint, wheels, doors, lamps, roof lights, wrecks, the simple far form), people (`person_surf`, `ped_model`, `build_human`: rigid parts or one skinned mesh on the same part nodes, `pose_human`: walk/aim/sit animation, `pose_helpers`: the skin's joint bones, `seated_gait`: at the wheel), `board_pose` (getting in and out), the passenger of a lift, loads on a roof (`sync_load`), job markers (`build_marker`), `sync_trap`, `pose_ragdoll`, particles, the far terrain
- `beasts.rs` - the animals' nodes and gaits: `animate_horse` (graze, walk, trot, canter), `animate_dog`, `animate_hare`, the harness
- `animals.rs` - simulation of horses on greens and in fields and of the coursing, `find_place`, and their tests
- `roads.rs`, `roads/*.rs` + `core/map/network.txt` (`core/MAP.md`) - the road network: the graph, its district generators and plots (`layout.rs`, `patterns.rs`), the ground graded to it and its bridges (`ground.rs`), points beside the roads for whatever needs somewhere to be (`spots.rs`), the map pictures (`picture.rs`)
- `plan.rs` + the other `core/map/*.txt` - what lies under the network: heights, what grows in the fields, the country's names, where the viaduct and pier stand, the street names
- `crowd.rs` - people at places: who stands, browses, queues, sits or kicks a ball where, by the part of the day (`place_spots`), and how they behave (`Sim::stay_update`); `bus.rs` - the 12 Circular
- `town.rs` - the builders: houses, shops, flats, sheds, gardens, street furniture; `town/graph.rs` - each 80 m tile of the town on the road graph (ground, roads, junctions, bridges, plots, places, fields, the far stand-ins, the page's map); `town/places.rs` - the landmarks (church, market, scrapyard, viaduct, pier ...); `town/water.rs` - cobles and the outfall; `town/rail.rs` - rails on the viaduct; `town/signs.rs` - name plates, fingerposts, town signs, bus stop flags; `town/far.rs` - shared bits of the low-detail stand-ins; `town/dress.rs` - where light comes from after dark (`Parts::lights`), trees at three levels of detail, hedge sprays
- `fx.rs` - fire, smoke, embers, sparks, debris, drops and soot: simulated particles and the fires of burning cars by the stage of the burn (`car_fires`), handed to a client as `gfx::Scene::sprites` (WebGPU) or posed as plain spinning nodes (WebGL); fire lights go into `Scene::lights` (`LightKind::Fire`)
- `tex.rs` - procedural textures and facade atlases
- `sim.rs` - gameplay simulation and its unit tests (the trap is `CarKind::Trap`; getting in and out is `Board` / `update_board`); `ragdoll.rs`; `sim/moves.rs` - the player on foot: sprint and breath, the high jump and what he can stand on (`footing`, `world::top_under`, `world::collide_circle_at`), rolls, the fall that ends in a ragdoll; `render/moves.rs` - his body for them, over `pose_human`
- `jobs.rs` - jobs, work boards, reputation, owned vehicles, the save string, and their tests
- `boxing.rs` (a fighter's state, the moves, the styles, the poses), `fight.rs` (punches landing, the guard and slips, opponents' heads, turns in a group, street fights and the police, fair fights and their venues, the fight camera, `box` commands), `gang.rs` (Mallone's turf, lookouts, threat, lads and motors, fronts, `gang` commands), `prejudice.rs` (stop and search, shopkeepers, the heat bias, the Gazette, `prej` commands), `driven.rs` (somebody else at the wheel), `render/fightgfx.rs` (the Gazette's billboards, the ring, Mallone's boards); hooks marked `BOXING HOOK`, `GANG HOOK`, `PREJUDICE HOOK`, `DRIVEN HOOK`
- `docks.rs` - the plan of the docks and Mallone's warehouse as data: rooms and ceilings, openings, racking, pallets, lights and the light at any point (`light_at`), the guards' paths and rounds, the things F does, the ladders; `town/docks.rs` builds it (the shell with its roof-lights, the racking and product, the store room and office, the quay, cranes, containers, kennel, cabin, sodium lamps, the chain-link fence and gate); `stealth.rs` - guards (sight cones, the meter, states), noise, crouching, distractions (thrown bolt, dogs, fire, a dropped pallet, the fuse), the store room's door and what opens it, the alarm, being caught, the ways out, and their tests; `render/stealthgfx.rs` - the door, the kennel's gate, the dogs, a fire's light. Hooks marked `STEALTH HOOK`
- `app.rs` - the frame loop, harness commands, snapshot, HUD and audio feeds; `js.rs` - the `window.hw` bridge
- `story.rs`, `story/*.rs` - the story pipeline (parse, check, voice scripts, scenarios) and the director that plays `story/` scenes

Per client:

- `game/src/lib.rs`, `backend.rs` - Fyrox plugin: camera, the one sun, materials, scene mirror
- `webgpu/src/lib.rs` (boot, loading, frame, the quality setting), `mirror.rs`, `mats.rs`, `sky.rs` (light, atmosphere, haze and fog, time of day, post-processing, every `gfx` setting), `lights.rs` (street lamps, shop fronts, headlamps as real lights), `surfaces.rs` + `ground.wesl` (wet ground that mirrors the scene) + `leaf.wesl` (foliage in the wind), `grass.rs` (tufts near the camera), `rain.rs`, `paint.wesl`, `fire.rs` + `fire.wesl` + `heat.wesl` (the sprites of `fx.rs`: flames, lit smoke, embers, soot, heat shimmer), `assets.rs`
- `executor-wasm/main.js` - HUD, audio, input, choosing the client, the `window.hwTest` hooks this harness calls
