# Chore-A-Gry (crate name `heatwave`; the town in the game is Skelby)

The title is Angloromani for "steal a horse", a satire on car-theft crime games. Parody the genre,
never a specific game: no borrowed names, characters, missions, art or logos.

An original Rust WebAssembly open-world game set in a fictional late-90s North East English town.
Textures and buildings are generated in code; the cars, the people, the street props and job
things, the trees, wagon, horse, trap, dog, hare, sheep and player are built by Blender scripts in
`assets/` and shipped as baked meshes and textures in `game/assets/` (`assets/CARS.md` and
`assets/PEOPLE.md` describe the parts; `core/src/meshgen.rs` lists the files, `render.rs` puts them
together and moves them).

Where things live:

- `core/` (`chore_core`): everything that is not drawing, with no engine types (vectors are
  `nalgebra`). The simulation (`sim.rs`, `jobs.rs`, `animals.rs`, `ragdoll.rs`), the map
  (`world.rs`, `town.rs`, `town/graph.rs`, `town/places.rs`; the town is a road network drawn in
  `core/map/network.txt` and turned into a graph by `roads.rs`, `roads/*.rs`, built tile by tile on
  it by `town/graph.rs`, driven and walked by `sim/graph.rs`, on the heights and fields of the other
  `core/map/` files read by `plan.rs`; it is judged by the picture `harness/roads-picture.sh` draws:
  see `core/MAP.md` before changing either; a new kind of place is a new file
  `town/places/<kind>.rs`, with a stand-in for the far map as well as a builder, one line in
  the table `places::KINDS` and one in the layout's `roads::sites::SITES`), procedural textures as pixel buffers (`tex.rs`), meshes as plain vertex
  data (`meshgen.rs`; `models.rs` is only the shared skeleton and the weapons), the description of what must be drawn (`gfx.rs`: a small scene
  of nodes), the code that poses it every frame (`render.rs`, `beasts.rs`: all animation), and the
  shell the client runs (`app.rs`: the frame, snapshot, HUD, audio; `app/commands.rs`: its harness
  commands; `feature.rs`: the features wired into it, each from its own file, and the declared
  order of the step's systems: a new system registers `(Phase, fn)` in a `STEPS` (or
  `PROMPTS`) list in its own file and adds that list in `feature.rs`, and its posing a
  `(Pass, fn)` in a `POSES` list in its `render/` file, added to `render::POSING`; neither edits
  `Sim::step` nor `Render::sync`; `js.rs`: the page bridge).
  All unit tests are here: `cargo test -p chore_core --release`. Explain a golden re-bless in the
  commit message, not in the test (the test's doc comment says only what it pins and how to re-bless).
- `game/assets/`, `game/assets-webgpu/`: the baked models and textures only. The Fyrox (WebGL2)
  client that lived in `game/` and `executor/` (and the Rust sources of `executor-wasm/`) is
  retired and deleted: do not bring it back or keep fallbacks for it.
- `webgpu/` (`chore_client`, its own cargo workspace and `target/`): the client, Bevy on WebGPU,
  the only one and the reference.
  `mirror.rs` mirrors the core scene into entities, `mats.rs` builds PBR materials, `sky.rs` is the
  atmosphere, sun by time of day, mist, shadows and post-processing, `paint.wesl` is car paint and glass, `assets.rs` downloads
  `game/assets/*` (colour atlases) and `game/assets-webgpu/*` (normal and roughness maps,
  compressed meshes: made by `tools/maps` from the delivered files, re-run it after a bake; a core test fails until you do) at start-up. Bevy 0.20 is newer than you remember: read
  `~/.cargo/registry/src/*/bevy-0.20.1/examples/` before using an API.
- `executor-wasm/` is the web page (`index.html`, `main.js`, `styles.css`); the client is built
  into `pkg-webgpu/` there.

A change to how something moves or what exists goes in `core/`; a change to how it is lit or shaded
goes in `webgpu/`.

Judge visual and gameplay changes with the play-test harness, not by reading code:

    cd harness && node hw.mjs build && node hw.mjs run smoke

`harness/README.md` documents the scenario steps, game commands, snapshot fields and where things
live (the commands and fields one subsystem to a file in `harness/docs/`). `harness/tasks/` is the
backlog, one file per area (a folder of sub-area files for the busy ones, `visual/` and `playthrough/`;
`harness/tasks/README.md` lists them); each task names the scenario and shot that shows the problem
and how to tell it is fixed. Only one build at a time, and not while a scenario run is being timed.

Do not copy any existing game's characters, vehicles, art, names or maps; real car models may inspire
shapes but carry no badges.

`docs/STORY.md` is the story and the plan for turning it into play (missions, dialogue, cut scenes,
Romanes learning, sound). Read it before writing any character, mission or line of dialogue, and
follow its representation rules. Scenes are text files in `story/`, checked, compiled in, voiced and
tested by the story pipeline (`node harness/story.mjs`; `docs/STORY_PIPELINE.md`, with a page per scene
feature in `docs/story/`).
