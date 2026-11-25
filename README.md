# Chore-A-Gry

*Chore a gry* is Angloromani for "steal a horse": the title is a send-up of the big car-theft
games, set in Skelby, a fictional North East English town, where the prize ride is a cob and a trap.

An original open-world sandbox set in a fictional North East English coastal town in the late 1990s,
written in Rust and compiled to WebAssembly. One engine-free core (`core/`) holds the game; two
clients draw it: [Fyrox](https://fyrox.rs) on WebGL2 (the default, and the reference) and
[Bevy](https://bevyengine.org) on WebGPU (physically based sky, sun by time of day, mist, sharper
shadows; see "The two clients" below). You play a Romanichal lad in a flat cap, waistcoat and red neckerchief whose wagon and
piebald cob are on the green by the estate. (The crate and folder are still called `heatwave`.)

The map is a designed place: Skelby, a North East coast town of about 3 km with the country round
it, with its Front, amusements and pier, terraces at their own angles climbing Staithe Bank to the
High Street, market place, church and bus station, Skel Beck and the works, scrapyard and football
ground on the flat beyond it, the harbour and its quay, council estates of loops and closes and
tower blocks on the edges, a bypass on its embankment and bridge, and farms, woods, a viaduct and
two moors round it. Its roads are drawn as curves in `core/map/network.txt` (A-roads and
roundabouts, the bypass with its slip roads, old main roads that bend and meet at angles, estates
and terraces laid out by generators inside drawn outlines) and the houses follow their streets;
the lie of the land, the fields and the names of the country come from the other text files of
`core/map/` (the format is in `core/MAP.md`). Edit a file, rebuild, and the map changes. `M`
shows the map. Skel Beck winds down to the harbour; a branch line comes over the viaduct to a
small station; every street, lane and path has a name, on a plate at its corner, on the
fingerposts and under the district on the screen. The places have their people: traders and
browsers at the market, queues at the bus station and the stops, a crowd at Beck Lane on an
afternoon, dealers at the fair, drinkers outside the pubs of an evening, anglers on the pier; and
a green minibus, the 12 Circular, goes round the main roads and stops at its shelters. Beyond the
town the lanes run on some miles into open country. Land too far off to be loaded is drawn at
low detail from the same network and rules.

The town is generated in code at start-up: brick, pebbledash, slate, pantile and tarmac textures
with normal maps, complete house and shop fronts with sign-writing, the sky. What moves about in it
is modelled in Blender by the scripts in `assets/` and shipped as baked meshes and atlases: the cars
(supermini, city hatch, saloon, hot hatch, 4x4, panel van, panda car, police van: wheels that roll
and steer, doors that open, an interior you can see the driver in), ten townspeople, two bobbies and
an armed officer, the street furniture and the things the jobs are about. The player and the people
are skinned: each is one mesh weighted to the joints the animation already drives (`assets/MAPS.md`,
"Skinned characters"), so knees, hips, elbows, shoulders and necks bend as one body in both clients.
Traffic drives on the left.

## What you need to install

To build and play it yourself (macOS, Linux or Windows):

| Tool | Why | Install |
| --- | --- | --- |
| **Git** | to clone this repo | from your OS, or https://git-scm.com |
| **Rust** (stable, via rustup) | the game is Rust | https://rustup.rs, then `rustup target add wasm32-unknown-unknown` |
| **wasm-pack** | builds the two browser clients | `cargo install wasm-pack` (or https://rustwasm.github.io/wasm-pack/installer/) |
| **Node.js** 20 or newer | the build-and-serve script (`harness/hw.mjs`) and `tools/serve` | https://nodejs.org |
| **A browser** | Chrome or Edge for WebGPU (`?client=webgpu`); any recent browser for WebGL | |

Developed on Rust 1.100, wasm-pack 0.15 and Node 26; anything recent should do. The first build
downloads and compiles the dependencies, so allow 10–20 minutes and a few GB of disk; later builds
take a minute or four. You do not need Blender, ffmpeg or Python to play: the models, textures and
music are already in the repo. Those are only for re-baking models (`assets/*.py`), the story and
voice pipeline (`harness/story.mjs`, ffmpeg) and the author's tools (`tools/signoff`,
`tools/voicebooth`, Python).

## Play

    cd harness && npm install                      # once
    node hw.mjs build                              # the WebGL client (about a minute after the first build)
    node hw.mjs build --client webgpu              # the WebGPU client (about four minutes)
    node hw.mjs serve 4173
    # open http://127.0.0.1:4173            (WebGL)
    # open http://127.0.0.1:4173/?client=webgpu

or by hand: `wasm-pack build --target web --release` in `executor-wasm/` (WebGL) and
`wasm-pack build --target web --release --out-dir ../executor-wasm/pkg-webgpu` in `webgpu/`, then
serve the `executor-wasm/` folder with any static server (`python3 -m http.server 4173 --bind
127.0.0.1`). To share it with a play-tester over Tailscale Funnel, use `node tools/serve/serve.mjs`
instead: it sends brotli copies (`tools/serve/README.md`). `executor-wasm/assets` and `executor-wasm/assets-webgpu` are links to `game/assets`
(the delivered models and colour atlases) and `game/assets-webgpu` (normal and roughness maps at
the sizes shipped, and compressed meshes: made from the delivered files by `tools/maps`, see
`harness/README.md`), which the WebGPU client downloads
from; a host that does not follow links needs that folder copied there.

The hosted copy sits behind `gate/`, a tongue-in-cheek bitcoin turnstile (a free first hour, 20p
an hour, or £1 for good). Running it yourself as above has no paywall at all; `gate/README.md` says
how the gate works and how to host it.

| Input | Action |
| --- | --- |
| W A S D | move / drive |
| Mouse, left click | look and aim, fire |
| Shift, Space | sprint, jump (Space is the handbrake in a car) |
| F | get in or out of any vehicle, or up on a horse and trap (it takes a moment: he goes round to the driver's door; F again backs out) |
| on the trap | W trots (about 20 km/h), Shift canters while the horse's wind lasts (35), Space holds him to a walk or pulls up, S backs |
| 1-4 or wheel | pistol, SMG, shotgun, launcher |
| 1-4 at a work board | take a job, or buy at the wagon's yard (boards are blue squares on the map, the wagon gold) |
| X twice | jack the current job in |
| M | the map of Skelby, on and off |
| R, N | in a motor: the radio off and on, the next track |
| Esc | pause |

Horse-and-traps share the roads with the cars (about one vehicle in fifteen in town, more on the
lanes) and can be taken like any motor. A trap cannot burn or blow up: knocked about enough it sheds
a wheel and stops, and gunfire close by makes the horse bolt; the horse is never hurt. Cobs are
tethered on greens and verges and turned out loose in some pastures, and on other pastures men
course a hare with a running dog (she always gets away).

In anything with an engine the radio is on: Skel FM, 96.4, playing the author's own tracks
(`assets/music/`, served as `executor-wasm/music`; `story/music.txt` names them). It is broadcast, so what is on goes by the clock and a second motor finds the same track
further on; the station ident and the track's title come up as words on the screen, the music
drops under dialogue, and of an evening it can be heard, muffled, outside the pubs' doors. There
is no radio on the horse and trap, and none at all when the music folder is missing.

Work is found at the wagon on the green and at noticeboards round the town. Money and your name are
kept in the browser (localStorage); "Reset saved progress" on the title screen wipes them.

## The two clients

| | WebGL (`?client=webgl`, default) | WebGPU (`?client=webgpu`) |
| --- | --- | --- |
| Engine | Fyrox 1.0, `game/` + `executor-wasm/` | Bevy 0.20, `webgpu/` |
| Browser | anything with WebGL2 | needs WebGPU: Chrome/Edge 113+, Safari 26+, Firefox 141+ (Windows; other platforms behind a flag). Without `navigator.gpu` the page falls back to the WebGL client |
| Assets | compiled into the wasm (73 MB; colour atlases and meshes only) | colour atlases (32 MB) from `assets/`, normal and roughness/metallic maps (15 MB) and zlib-compressed meshes (9 MB) from `assets-webgpu/`, downloaded behind a progress bar on the title screen and cached by the browser, procedural textures generated behind the same bar; the wasm is 28 MB (7 MB gzipped) |
| Cars and people | the same models, colour only; window glass is the painted pane, no lamps at night, no light column on job markers | the models' normal, roughness and metallic maps (cloth, leather, brass, iron, coat and chrome answer the light differently), lacquered paint with metallic flake on the silver, see-through glass that mirrors the sky with the driver visible behind it, head and tail lamps after dark, a column of light over job destinations |
| Light | one fixed morning sun, painted sky | physical atmosphere and sun for any hour (`time <0-24>` in the harness), sky-lit shadows, haze and morning fog on the low ground, cascaded shadows, bloom, TAA, SSAO; after dark street lamps, shop fronts, headlamps, tail lamps and police lights light the street |
| Weather and green things | dry; trees at one level of detail | wet roads with puddles that mirror the scene (`gfx wet`), rain (`gfx rain`), trees at three levels of detail that move in the wind, hedges with sprays, grass tufts and flowers near the camera |
| Quality | - | `?quality=low` drops reflections, puddles, wind, grass tufts, light shadows and most lights (see `harness/README.md`) |

Both run the same simulation, animation, HUD, audio, input and saved progress: the page
(`executor-wasm/index.html`, `main.js`, `styles.css`) is shared and only chooses which wasm to load.
Headless Chromium needs `--enable-unsafe-webgpu --use-angle=metal --enable-gpu --ignore-gpu-blocklist
--enable-features=WebGPU` for WebGPU (the harness passes them).

The WebGPU client is a separate cargo workspace (`webgpu/Cargo.toml`, its own `Cargo.lock` and
`target/`): Fyrox and Bevy bring different versions of the same large dependencies, so one lock
file and one target directory would couple their upgrades and slow both builds for no shared
compiled code. The core is a path dependency of both. It uses `nalgebra` (the version Fyrox
re-exports), so nothing in the simulation had to change; the Bevy client converts to `glam` in one
file (`webgpu/src/mirror.rs`).

## Layout

- `core/` - `chore_core`, everything that is not drawing (no engine types):
  - `roads.rs`, `roads/*.rs`, `map/network.txt`, `MAP.md` - the road network: the graph, its generators and plots, the ground graded to it and its bridges, points beside the roads (`spots.rs`); `town/graph.rs` builds the tiles on it, `sim/graph.rs` drives and walks it
  - `plan.rs`, the other `map/*.txt` - what lies under the network: heights, fields, the country's names, the street names
  - `crowd.rs` - the people at places and what they do there; `bus.rs` - the town bus and its route
  - `world.rs` - the map's queries: districts, heights, the level of a bridge's deck, cell bookkeeping, collision
  - `town.rs` - the builders: houses, council blocks, flats, shops, works, garages, seafront; `town/graph.rs` each tile on the road graph; `town/places.rs` the landmarks; `town/water.rs` cobles; `town/rail.rs` the viaduct's rails; `town/signs.rs` name plates, fingerposts and signs; `town/far.rs` bits of the low-detail stand-ins
  - `tex.rs` - procedural textures: tiling surfaces, facade atlases, sign lettering, sky
  - `meshgen.rs` - mesh building, the HWM model loader and the list of shipped models (cars, people, props), the palette; `models.rs` - the skeleton the characters share and the weapons
  - `sim.rs` - the simulation (vehicles, people, police heat, weapons, props) and its tests
  - `jobs.rs` - the work: job framework and twelve job types (three tied to places: market day, match day, to the fair), boards, reputation, owned vehicles, saved progress
  - `animals.rs` - horses on greens and in fields, the coursing; `ragdoll.rs` - Verlet ragdoll
  - `gfx.rs` - the description of what must be drawn: a scene of nodes with meshes and material ids
  - `render.rs`, `beasts.rs` - pose that scene from the simulation every frame (all animation)
  - `app.rs`, `js.rs` - the frame loop, harness commands and snapshot, and the bridge to the page
- `game/` - the Fyrox client (`lib.rs` plugin, `backend.rs` materials and scene mirror); `game/assets/` - shipped models and atlases
- `executor-wasm/` - Fyrox browser entry point, and the page both clients share: HUD, minimap, synthesized audio (`main.js`)
- `executor/` - desktop executor (`cargo run -p executor --release`; no HUD or audio there)
- `webgpu/` - the Bevy client (`lib.rs`, `mirror.rs`, `mats.rs`, `paint.wesl`, `sky.rs`, `lights.rs`, `surfaces.rs`, `ground.wesl`, `leaf.wesl`, `grass.rs`, `rain.rs`, `assets.rs`)
- `tools/maps/` - makes `game/assets-webgpu/` from the delivered assets (run it after a Blender bake)
- `harness/` - the play-test harness (`README.md` there), scenarios and the backlog (`tasks/`, one file per area)

## Tests

    cargo test -p chore_core --release

`executor-wasm/index.html?auto=drive` (or `walk`, `rampage`) runs scripted input without pointer lock,
for automated checks. `?tp=x,z,yaw` starts the player somewhere else, and `?tp=x,z,yaw,1` also parks
one of every vehicle and a row of characters next to the player for looking at the models.
