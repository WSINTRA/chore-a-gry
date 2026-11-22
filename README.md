# Chore-A-Gry

*Chore a gry* is Angloromani for "steal a horse": the title is a send-up of the big car-theft
games, set in Skelby, a fictional North East English town, where the prize ride is a cob and a trap.

An original open-world sandbox set in a fictional North East English coastal town in the late 1990s,
written in Rust and compiled to WebAssembly. One engine-free core (`core/`) holds the game; two
clients draw it: [Fyrox](https://fyrox.rs) on WebGL2 (the default, and the reference) and
[Bevy](https://bevyengine.org) on WebGPU (physically based sky, sun by time of day, mist, sharper
shadows; see "The two clients" below). You play a Romanichal lad in a flat cap, waistcoat and red neckerchief whose wagon and
piebald cob are on the green by the estate. (The crate and folder are still called `heatwave`.)

The middle of the map is a designed place, about 3 km square: Skelby, with its Front, amusements
and pier, terraces climbing Staithe Bank to the High Street, market place, church and bus station,
Skel Beck and the works, scrapyard and football ground on the flat beyond it, council estates and
tower blocks on the edges, and farms, woods, a viaduct and two moors round it. It is stored as
text files in `core/map/` (land use, heights, named areas, landmarks, road classes and the roads
that are left out, street names; the format is in `core/MAP.md`) and compiled in: edit a file,
rebuild, and the map changes. `M` shows the map. Skel Beck winds down to the Coble Landing and
out across the sands; a branch line comes over the viaduct to a small station; fields, woods and
moor run across the roads the plan leaves out, and every street, lane and path has a name, on a
plate at its corner, on the fingerposts and under the district on the screen. The places have
their people: traders and browsers at the market, queues at the bus station and the stops, a
crowd at Beck Lane on an afternoon, dealers at the fair, drinkers outside the pubs of an evening,
anglers on the pier; and a green minibus, the 12 Circular, goes round the main roads.
Beyond the plan the land is endless and procedural, as the whole map used to be: every 80 m block
is derived from its coordinates, the same every time, and the two are blended over the plan's
outer blocks. Land too far off to be loaded is drawn at low detail from the same plan and rules.

A second design of the same town, off the lattice, is behind `?roads=new`: a road network drawn
as curves in `core/map/network.txt` (A-roads and roundabouts, a bypass with slip roads, terraces
in small grids at their own angles, estates of loops and closes, a meandering beck, a harbour)
with the houses following their streets. It can be driven and walked, with traffic and people on
it, but the jobs, the bus and the street signs are not on it yet, so it is not the default
(`core/MAP.md`, "The road network").

The town is generated in code at start-up: brick, pebbledash, slate, pantile and tarmac textures
with normal maps, complete house and shop fronts with sign-writing, the sky. What moves about in it
is modelled in Blender by the scripts in `assets/` and shipped as baked meshes and atlases: the cars
(supermini, city hatch, saloon, hot hatch, 4x4, panel van, panda car, police van: wheels that roll
and steer, doors that open, an interior you can see the driver in), ten townspeople, two bobbies and
an armed officer, the street furniture and the things the jobs are about. The player and the people
are skinned: each is one mesh weighted to the joints the animation already drives (`assets/MAPS.md`,
"Skinned characters"), so knees, hips, elbows, shoulders and necks bend as one body in both clients.
Traffic drives on the left.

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
127.0.0.1`). `executor-wasm/assets` and `executor-wasm/assets-webgpu` are links to `game/assets`
(the delivered models and colour atlases) and `game/assets-webgpu` (normal and roughness maps at
the sizes shipped, and compressed meshes: made from the delivered files by `tools/maps`, see
`harness/README.md`), which the WebGPU client downloads
from; a host that does not follow links needs that folder copied there.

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
| Esc | pause |

Horse-and-traps share the roads with the cars (about one vehicle in fifteen in town, more on the
lanes) and can be taken like any motor. A trap cannot burn or blow up: knocked about enough it sheds
a wheel and stops, and gunfire close by makes the horse bolt; the horse is never hurt. Cobs are
tethered on greens and verges and turned out loose in some pastures, and on other pastures men
course a hare with a running dog (she always gets away).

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
  - `roads.rs`, `roads/*.rs`, `map/network.txt` - the free-form road network (`?roads=new`): the graph, its generators, the ground graded to it; `town/graph.rs` builds the tiles on it, `sim/graph.rs` drives and walks it
  - `plan.rs`, `map/*.txt`, `MAP.md` - the designed heartland as editable text, and its reader (`tools/townplan.py` drafts the closed roads and the street names)
  - `crowd.rs` - the people at places and what they do there; `bus.rs` - the town bus and its route
  - `world.rs` - the map: districts, heights, road classes (plan first, procedural outside it), cell bookkeeping, collision queries
  - `town.rs` - builds each cell: houses, flats, shops, works, parks, seafront, roads by class; `town/places.rs` the plan's landmarks; `town/water.rs` the beck and the Coble Landing; `town/rail.rs` the branch line; `town/lanes.rs` boundaries and what fills a closed street; `town/signs.rs` name plates, fingerposts and signs; `town/far.rs` the low-detail stand-ins for distant cells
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
- `harness/` - the play-test harness (`README.md` there), scenarios and the backlog (`TASKS.md`)

## Tests

    cargo test -p chore_core --release

`executor-wasm/index.html?auto=drive` (or `walk`, `rampage`) runs scripted input without pointer lock,
for automated checks. `?tp=x,z,yaw` starts the player somewhere else, and `?tp=x,z,yaw,1` also parks
one of every vehicle and a row of characters next to the player for looking at the models.
