# Chore-A-Gry (crate name `heatwave`; the town in the game is Skelby)

The title is Angloromani for "steal a horse", a satire on car-theft crime games. Parody the genre,
never a specific game: no borrowed names, characters, missions, art or logos.

An original Rust WebAssembly open-world game set in a fictional late-90s North East English town.
Textures and buildings are generated in code; the cars, the people, the street props and job
things, the trees, wagon, horse, trap, dog, hare, sheep and player are built by Blender scripts in
`assets/` and shipped as baked meshes and textures in `game/assets/` (`assets/CARS.md` and
`assets/PEOPLE.md` describe the parts; `map/src/meshgen.rs` lists the files, `render.rs` puts them
together and moves them).

Where things live:

- The core: everything that is not drawing, with no engine types (vectors are `nalgebra`), in two
  crates of the root workspace.
- `map/` (`chore_map`): the map, below the simulation and unable to use it (the compiler holds the
  line): `world.rs`, `town.rs`, `town/graph.rs`, `town/places.rs`, `footing.rs` (what anything
  stands on at a point: ask `footing::at(x, z, who, hint)`, never the ground, the roads or a deck
  yourself; a new thing to stand on is one more provider there: `map/MAP.md`, "What stands on
  it"); the town is a road network drawn
  in `map/data/network.txt` and turned into a graph by `roads.rs`, `roads/*.rs`, built tile by tile
  on it by `town/graph.rs`, driven and walked by `core/src/sim/graph.rs`, on the heights and fields
  of the other `map/data/` files read by `plan.rs`; it is judged by the picture
  `harness/roads-picture.sh` draws: see `map/MAP.md` before changing either; a new kind of place is
  a new file `town/places/<kind>.rs`, with a stand-in for the far map as well as a builder, one line
  in the table `places::KINDS` and one in the layout's `roads::sites::SITES`. Also procedural
  textures as pixel buffers (`tex.rs`), meshes as plain vertex data (`meshgen.rs`; `models.rs` is
  only the shared skeleton and the weapons) and the description of what must be drawn (`gfx.rs`: a
  small scene of nodes). What `chore_core`'s tests need of the map's test helpers is behind its
  feature `testkit`.
- `core/` (`chore_core`): the rest, over `chore_map`, whose modules it re-exports at the same
  paths (`crate::town::...`, `chore_core::tex::...` in the client; not `plan` and `signfont`,
  used as `chore_map::plan`). The simulation (`sim.rs`, `jobs.rs`, `animals.rs`, `ragdoll.rs`),
  the features and the story, the code that poses the scene every
  frame (`render.rs`, `beasts.rs`: all animation), and the shell the client runs (`app.rs`: the
  frame, snapshot, HUD, audio; `app/commands.rs`: its harness commands; `feature.rs`: how a feature
  is wired into it, each from its own file and listed in `app/features.rs`; `app/systems.rs`: the declared order of the step's systems,
  which the simulation is handed and does not name: a new
  system registers `(Phase, fn)` in a `STEPS` (or `PROMPTS`) list in its own file and adds that
  list in `app/systems.rs`, and its posing a `(Pass, fn)` in a `POSES` list in its `render/` file,
  added to `render::POSING`; neither edits `Sim::step` nor `Render::sync`; `js.rs`: the page
  bridge).
  All unit tests are in the two crates: `cargo test --workspace --release` (one crate's:
  `-p chore_map` or `-p chore_core`). Explain a golden re-bless in the commit message, not in the
  test (the test's doc comment says only what it pins and how to re-bless).
- `game/assets/`, `game/assets-webgpu/`: the baked models and textures only. The Fyrox (WebGL2)
  client that lived in `game/` and `executor/` (and the Rust sources of `executor-wasm/`) is
  retired and deleted: do not bring it back or keep fallbacks for it.
- `webgpu/` (`chore_client`, its own cargo workspace and `target/`): the client, Bevy on WebGPU,
  the only one and the reference.
  `mirror.rs` mirrors the core scene into entities, `mats.rs` builds PBR materials, `sky.rs` is the
  atmosphere, sun by time of day, mist, shadows and post-processing (`air.rs`: the air's medium, its mist changed without a rebuild), `paint.wesl` is car paint and glass, `assets.rs` downloads
  `game/assets/*` (colour atlases) and `game/assets-webgpu/*` (normal and roughness maps,
  compressed meshes: made by `tools/maps` from the delivered files, re-run it after a bake; a core test fails until you do; it also
  bakes `tex.rs`'s generated textures, so re-run it after changing those too) at start-up. Bevy 0.20 is newer than you remember: read
  `~/.cargo/registry/src/*/bevy-0.20.1/examples/` before using an API.
- `executor-wasm/` is the web page (`index.html`, `main.js`, `styles.css`); the client is built
  into `pkg-webgpu/` there.

A change to how something moves or what exists goes in `core/` (or `map/`); a change to how it is lit or shaded
goes in `webgpu/`.

Working in parallel (several agents' branches are merged the same day; these keep them apart):

- A new feature's state is a struct of its own, held by the feature (`eggs.rs`, `farmyard.rs`) or
  the shell (`daytime.rs`), not a field of `Sim` with `impl Sim` methods: those join the knot.
  State that must be reached in the middle of a step is kept with the world (`sim::Parts`; read
  with the feature's own `of`, as `record.rs` and `prejudice.rs`). The simulation never calls a
  feature by name: it tells what happened (`sim::Event`, heard through `app::systems::HEARS`)
  and asks the lists it is handed (`STEPS`, `PROMPTS`, `USES`, `KEPT` for what a save keeps).
- The story neither writes into `Sim` nor names its fields: the director holds a `sim::Cued`
  (it reads by the questions of `sim::Known`, `core/src/sim/known.rs`, and has one way in,
  `cue`). A scene that needs something new of the town adds a `Cue` in `core/src/sim/cue.rs`, in
  the scene's terms and in the group it belongs to; one that needs to know something new, a
  question in `Known`'s group for it. A feature asks the same questions where one answers it,
  and asks for what is seen and heard with `Sim::show`.
- The simulation's people, vehicles and the player are nobody's fields outside `core/src/sim/`:
  read by a question of `sim::Known` (`him()` is a copy: assigning to it changes nothing), change
  by a verb of the simulation in the caller's terms (`sim/verbs.rs`, or beside the mechanics it
  works) or a `Cue`, own what you bring in by `sim::Mine<T>` (`bring_person`, `bring_car`, `mine`,
  `send_off`; `take_on` is not a lock, so it is the word to look for in review), and only harness
  commands, dev tools and tests go by `Sim::rig()`. The three are private to `sim/`: the compiler
  holds it, and `tools/maint/direct.py` stops the run if they are opened again. So are its map
  and its camera: ask `world()`, `shot()` (where the camera is) and `looks()` (the way he looks),
  all copies or read-only; make the town where you put something with `make_town_at`, point the
  follow camera with `look_along`, and hold the picture for a frame with `frame(Shot)`.
- A feature is a file of its own and one line in each list it joins (`app::features::all`, `app::systems`' `STEPS`,
  `render::POSING`, `places::KINDS`): a line an entry, at the end where the order is behaviour;
  `mod` lines in alphabetical order; a new task a new file in its `harness/tasks/` folder.
- The told goldens (`core/src/app/golden/*.told`) are a line a field and no hash, so branches that
  move different fields merge. A new snapshot field or page call names its channel in the same
  commit (`app/tests/told.rs`: the test fails until it does). Re-bless with `TOLD_BLESS=1`, read
  the diff (only the fields you meant), and say which moved and why in the commit message ("the
  map moved" will do). A `.told` file a merge left in conflict: take either side and re-bless.
- Do not reformat, reorder or move what you are not changing; a tidy-up is its own commit, last.

Judge visual and gameplay changes with the play-test harness, not by reading code:

    cd harness && node hw.mjs build && node hw.mjs run smoke

`harness/README.md` documents the scenario steps, game commands, snapshot fields and where things
live (the commands and fields one subsystem to a file in `harness/docs/`). `harness/tasks/` is the
backlog, one file per area (a folder of sub-area files for the busy ones: `visual/`, `playthrough/`, `performance/`, `building-site/`;
`harness/tasks/README.md` lists them); each task names the scenario and shot that shows the problem
and how to tell it is fixed. Only one build at a time, and not while a scenario run is being timed.

Deploying the beta to the VPS (https://choreagry.com/, static files behind nginx; `tools/deploy/`,
beta task B13): the site is set up once by hand (`server-setup.sh` with sudo: `/var/www/choreagry`,
one `conf.d` site beside the other sites', gzip_static, `application/wasm`, the cache rules of
`tools/serve/serve.mjs`, no access logs, Let's Encrypt). Each release is a commit of `main` that has
passed the tests, built on the Studio and sent from there (it holds the deploy key):

    CAG_SLOT=play harness/remote.sh build --client webgpu --no-test
    CAG_SLOT=play harness/remote.sh sh 'sh tools/deploy/deploy.sh'

`deploy.sh` stages exactly what `serve.mjs` serves (never `voice/raw`, the scripts or `.git`),
gzips it, and rsyncs all but the page first and the page last, so a player never gets a new page
with an old build. A page-only change (no Rust or asset change) can go up on its own: copy the
changed `.js`/`.css` to `/var/www/choreagry` (`ssh ws@choreagry.com`) and remake their `.gz`
(`gzip -9 -k -f`); the wasm and assets stay as they are, and the scripts' `no-cache` means a reload
sees the change. Verify with `curl --compressed https://choreagry.com/<file>`.

Do not copy any existing game's characters, vehicles, art, names or maps; real car models may inspire
shapes but carry no badges.

`docs/STORY.md` is the story and the plan for turning it into play (missions, dialogue, cut scenes,
Romanes learning, sound). Read it before writing any character, mission or line of dialogue, and
follow its representation rules. Scenes are text files in `story/`, checked, compiled in, voiced and
tested by the story pipeline (`node harness/story.mjs`; `docs/STORY_PIPELINE.md`, with a page per scene
feature in `docs/story/`).
