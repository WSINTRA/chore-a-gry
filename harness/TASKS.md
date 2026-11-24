# Backlog

Each task: what is wrong, the evidence (scenario and shot), and how to tell it is fixed. Run the
scenario before and after. Keep the list ordered by how much the fix improves what the player sees.
Mark finished tasks `[x]` with one line on what changed; add new findings at the bottom of a section.

## WebGPU (the Bevy client, `webgpu/`; run everything here with `--client webgpu`)

The game now has an engine-free core (`core/`) and two clients. Both run the same simulation and
the same animation code; a client only decides how the core's scene description is lit and shaded.
Compare `out/reference-webgl/<scenario>/` (Fyrox, before the split) with `out/webgpu/<scenario>/`.

Done:

- [x] **G1 Engine-free core.** `chore_core`: sim, jobs, animals, ragdoll, world, town, tex, mesh
  data, the scene description (`gfx.rs`), all posing and animation (`render.rs`, `beasts.rs`), the
  frame loop, harness commands and snapshot (`app.rs`). The Fyrox client is `backend.rs` + a plugin.
- [x] **G2 WebGPU client at parity for everything the scenarios show.** Town cells with normal and
  emission maps, atlases, palette geometry, alpha-cut foliage and railings; far terrain, sea, sand;
  cars, police lights, wrecks; trap, horse, driver, reins, wheels; people, player, ragdolls, getting
  in and out; horses, hound, hare; props, pickups, markers, rockets, tracers, particles, helicopter;
  camera. `smoke districts terrain home player walkcycle ragdoll vehicles trap enter-car coursing
  job-scrap job-gry` and every other scenario (27 of 27) pass on it at a mean of 53-62 fps per
  scenario (WebGL: 49-56, also 27 of 27). Not looked at on this client: the helicopter.
- [x] **G3 The look.** Physical atmosphere and sun, sky-lit shadows, ground mist (which is also
  what hides the edge of the loaded map: T1 is fixed on this client), 4 shadow cascades (first
  14 m), ACES tone mapping, bloom, TAA, SSAO, time of day (`time <0-24>`) with exposure, moon,
  windows and street lamps following it. Scenarios `haze` and `dusk`.
- [x] **G4 One page, two clients; assets over HTTP.** `?client=webgpu`; models and atlases are
  downloaded behind "LOADING… n%" on the title screen. The wasm is 27.7 MB (6.8 MB gzipped), plus
  52 MB of assets that the browser caches (24 MB before the cars, people and props, which are
  28 MB: 8 cars 15.7, 13 people 8.2, 16 props 4.2). The WebGL build compiles the same files in and
  went from 46.3 MB (28 MB gzipped) to 75.0 MB (51.5 MB gzipped).
- [ ] **G4c The WebGL wasm is 75 MB.** Every model and atlas is `include_bytes!` in it (core
  features `embed-models`, `embed-textures`). Fixed when: that client fetches `assets/*` too (the
  page can fetch them and hand the bytes over before `boot`, through the same
  `meshgen::provide_model` the WebGPU client uses, plus a `provide_png`), which takes its wasm
  back to about 22 MB; or, short of that, when the atlases are halved for it (cars 512, player
  1024: about 12 MB less).

- [x] **G4b Cars, people and props are Blender models on this client** with materials of their
  own (`mats.rs` `Mats::get`): tinted paint (polished), see-through tinted glass (alpha blend),
  burnt wrecks, lamps that come up with the dark, the beacon's light column. Models, atlases and
  the cars' `.json` are downloaded behind the same progress bar: 44 `.hwm`, 47 `.png`, 8 `.json`.
  Frame rate with thirty-odd detailed cars about is what it was (see V2 for the far form). The
  models' `<asset>_n.png` / `_r.png` maps are loaded too (G10).

Not at parity, or not right yet (each is small):

- [x] **G5 Street lamps glow but do not light the street.** Done: see "G20 done" below. As it was: `dusk` (`semis-2230`,
  `home-overview-night`): the lamp heads and windows are emissive only, so the road under a lamp
  is as dark as anywhere. Fixed when: lamps near the camera cast pools of light (point or spot
  lights for the nearest dozen, from the lamp positions `town.rs` already knows) and headlights
  light the road ahead of cars.
- [x] **G6 Night is only moonlight and a flat fill.** Done: stars and a moon's disc on a shell
  round the camera, fading in with the dark (`stars.rs`, `gfx stars`); the far map has lit
  windows, street lamps with orange pools, the Front's illuminations and the power station's red
  lights after dark (`town/far.rs` `lit`, `lit_soft`), so the town reads from Howe Top and from
  the air (`night`, `views`). Still: no sky glow over the works, the moon has no phases.
- [ ] **G7 The goalposts differ.** `player` (`left`, `back`): white on WebGPU, red-tinted on WebGL.
  White is what `town.rs` asks for; the WebGL tint looks like the Fyrox roughness quirk noted in
  `backend.rs`. Decide which is wanted.
- [x] **G8 Glare on the road looking into a low sun.** Was one mirror-bright streak (`trap`
  `standing-front`, `dusk` `semis-1900`; before-shots in `out/webgpu-before/`). The generated
  textures now have a roughness map: the uniform value (retuned for this client in `mats.rs`
  `roughness`: dry tarmac 0.9, paving 0.82, brick 0.9, slate 0.48, pantile 0.7), texels with their
  own (`tex.rs` `Img::gloss`: window panes 0.07-0.12, damp patches in the tarmac down to 0.56), and
  in every mip the spread of the normals it averages added to the roughness, so far tarmac no
  longer turns mirror-smooth as its normal map flattens. Reflectance is the physical 0.5. Into
  the sun the road is now a broad warm sheen with brighter damp patches (`materials`
  `road-east-am`, `road-west-dusk`). Still to judge by eye over more places: at noon the damp
  patches read as dark blotches (`materials` `paint-row-noon`), and grass has a slight sheen
  towards a low sun (`home` `wagon-panels`).
- [x] **G9 Particles are still the tumbling diamonds** (fire work: `core/src/fx.rs` simulates every
  effect and hands WebGPU sprites, drawn by `webgpu/src/fire.rs` + `fire.wesl`: noise-animated
  flame sheets with an HDR core and sooty tips, lit soft smoke (sun through the atmosphere, sky,
  fire light from below, depth-faded), embers and sparks kept a pixel wide, fireballs, debris,
  drops, soot on the ground, heat shimmer at high quality; WebGL keeps diamonds driven by the
  same simulation). A burning car burns by stage (engine bay, cabin, boot, spilt fuel, tyres),
  lights its surroundings (`LightKind::Fire`), explodes with flash, sparks, debris and a dust
  ring, burns as a wreck for about a minute, smoulders, and is cleared after about three minutes
  (was 45 s). Scenario `fire`; before shots in `out/before-fire/`. Still wrong: TAA smears the
  flames' flicker a little (sprites have no motion vectors); the scorch decal hides under grass
  tufts; distant columns get no aerial haze (the atmosphere's haze is applied to opaque depth only).
- [ ] **G9b The WebGL client ignores `time`.** By design (it is the fallback), but `dusk`/`haze`
  shots on it all show the same morning.

Next rendering tasks, in priority order:

1. **G10 Normal and roughness maps on the Blender assets.** Done: see "G10 done" below.
2. **G11 Skinned characters.** Done for the player and the thirteen people (the animals are still
   rigid parts: the horse's neck, the hound and the hare are what is left of this task). Each
   character is one mesh weighted to the parts the core already poses, which are now bones
   ("HWM3": `assets/hwm.py` header and `HumanSkeleton`, `assets/MAPS.md` "Skinned characters";
   `meshgen::parse_hwm_file`, `gfx::Scene::skinned`, `render.rs` `build_human` / `pose_helpers`).
   Nine half-turn helper bones (hips, knees, shoulders, elbows, neck) are derived by the core so
   bent joints keep their girth. Legs run as one tube from seat to hem, arms from shoulder to cuff,
   and the neck is the lower end of the head's skin. Both clients skin on the GPU (Bevy
   `SkinnedMesh` with `DynamicSkinnedMeshBounds`; Fyrox `AnimatedVertex` and surface bones), so
   the WebGL client did not need to keep rigid parts. Scenario `joints` (48 shots) is the close
   look; before shots are in `out/before-skin/`. Pairs: `before-skin/walkcycle/13-run-side3` and
   `webgpu/walkcycle/13-run-side3`; `.../21-aim-front` both; `webgpu/joints/07-run-legs-side2`,
   `37-people-walking2`. Frame rate on WebGPU is unchanged: capped 59-61 fps before and after on
   `people districts smoke traffic-traps`; uncapped (vsync off, build machine) 157-211 before and
   148-225 after, inside run-to-run noise, so no far form was added. Character meshes download
   2.43 -> 2.78 MB compressed; the WebGPU wasm grew 40 KB. Still wrong:
   - hip and shoulder are still two surfaces passing through each other (the leg tube into the
     seat, the sleeve into the yoke); they move together, but there is no single trouser or
     jacket surface, and at a deep crouch the lap is a sharp fold (`assets/out/player_skin_3q.png`);
   - the player's sleeve tops still stand proud of the waistcoat as round balls (`joints`
     `15-neck-to-his-left`): geometry, as before skinning;
   - wrists are rigid: the right hand turns at the palm and the cuff does not follow (`joints`
     `41-aim-pistol-left`); fingers do not move;
   - `bulge` (a helper moving outwards as a joint closes) is in the format and the core but zero
     in every file: knees and elbows have no kneecap or elbow point when bent;
   - a few vertices in each file have all-zero normals (mended at load in `meshgen.rs`); the
     exporter should not write them;
   - a ragdoll's limbs are placed joint to joint with fixed knee and elbow angles, as before;
   - not looked at closely: the bale in his arms (`job-hay`), the passenger (`job-lift`), TAA on
     fast limbs.
3. **G12 Compressed, streamed assets.** Partly done by G10 (maps shipped at the sizes needed,
   normal maps held as two channels, meshes zlib-compressed). Still: every atlas is PNG decoded in
   wasm and held as RGBA8 with mips (the player's colour alone is 22 MB of GPU memory), the colour
   atlases are 32 of the 57 MB of assets, and everything loads before play. Ship KTX2 (BC7 / BC5,
   which Metal, D3D and Vulkan desktops all have; no encoder is installed here: `toktx`, `basisu`
   and `astcenc` are absent, so it needs a Rust encoder crate added to `tools/maps`) or lossy
   WebP for colour, and load the maps of models not in the first view after play starts
   (`mats::add_maps` already patches a live material). Procedural textures (0.9 s of the 2.2 s
   of start-up work) could be generated in a worker.
4. **G13 Building geometry.** T3 on this client: recessed windows and doors, sills, gutters, bays.
   With SSAO and crisp shadows the flat fronts are now the weakest thing in `districts`.
5. **G14 Vegetation.** Done: see "G23 done" below. As it was: Trees are low-poly cards with hard alpha edges (`terrain`: `country-lane`,
   `fields-overview`); grass is a texture. Wants alpha-to-coverage or dithered foliage, wind,
   translucent leaves (`diffuse_transmission`), and grass tufts near the camera.
6. **G15 Level of detail.** Every cell is drawn at full detail out to 320 m and nothing beyond it
   but bare terrain. Wants low-detail cell stand-ins out to the horizon (the mist then only has to
   soften them), `VisibilityRange` on props and people, and shadow casters limited by distance.
7. **G16 Water.** The sea is a flat glossy plane; it wants waves (see Bevy's `atmosphere` example,
   which animates normals in a material extension) and foam at the shore. Scenario `water`.
   - [x] Phase 0: one level across each beck (`ground::beck_levels`, `water_level`), never rising
     downstream, the ground cutting the shoreline; the distant land on the 4 m lattice where a
     beck runs (it covered the water close to); the sea plane starts at the shore and no longer
     lies under the harbour. Test `becks_have_one_level_across_and_never_rise_downstream`.
     `water` 01, 04, 08, 11: one surface bank to bank.
   - [x] Phase 1: `Mat::Water(kind)`; WebGPU `water.wesl` (see-through by depth: peaty beck,
     grey-green harbour and sea, bed in the shallows, edge foam, drifting ripples, rain rings,
     the scene mirrored through `reflect.wesl`, which the wet ground now shares); WebGL the new
     colours. +0.45 ms a frame on the water tour (`--uncapped`). `water` 13, 18, 19 (cranes and
     warehouse in the harbour at noon, dusk, night), 03 (bed and foam), 22-23 (rings).
   - [x] Phase 2: the becks' squares carry their flow (tangents, flow-aligned uv; flow mapping in
     `water.wesl`, white below roads and piers); mud and shingle banks (`T_BANK`), stone in
     town; stone quay walls round the whole basin, the ground stepping down at its edge
     (`ground::land`, `graph::quay_square`). `water` 26-27 (ripples downstream), 28-29 (banks),
     14, 30-31 (walls). Not done: a ribbon mesh along the spline (the lattice squares keep the
     shoreline exact and carry the flow as well); P1-C, re-cutting the channel (with the stone
     banks the town reach no longer reads as a grassy V).
   - [x] Phase 3: pools and falls on the steeper becks (Hagg Beck, Whinney Gill, Ings Beck), white
     water below each fall; surf and swash at the sea's edge and a band of wet sand
     (`T_WETSAND`). `water` 36-39 (falls), 16 and 40-42 (surf). Not done: white-water sprites
     (the shader's white water stands in), Gerstner swell (no story scene is close to the sea).
   - [ ] Still wrong: Hagg Beck is narrow for the 4 m lattice, so its water shows in threads
     between the bank texture; the water vanishes under a road crossing on the level (no
     culvert mouth or bridge face is drawn); the flow is not shown on the distant becks; a
     swimmer's view from under the surface (single-sided) is untouched.

Done since:

- [x] **G10 done: the Blender models' maps drive the materials** (`webgpu/src/mats.rs`,
  `paint.wesl`; judge with the `materials` scenario, before-shots in `out/webgpu-before/`).
  - Every shipped atlas but `prop_beacon` (which has none) gets `<name>_n.png` as its normal map
    and `<name>_r.png` as roughness (green) and metallic (blue); the horse's coats share the
    piebald's pair. `gfx maps 0` shows the old look live.
  - Convention: tangents are computed in `meshgen::parse_hwm` (`hwm_tangents`: T towards +u,
    bitangent towards -v, area-weighted per vertex, unit-tested), which is the frame
    `assets/MAPS.md` asks for, so no green flip. Checked three ways: the unit test; numerically,
    at the bevelled hard edges of `prop_fridge`, `prop_bench` and `cart` the mapped normal leans
    towards the neighbouring face on 81-87% of edge texels as delivered and 40-79% flipped; and by
    eye with `gfx nflip 1` on the wagon. The generated textures were checked by eye on paving
    joints at 07:00 and 15:30 (`gfx nflip_gen 1` lights the wrong wall of the joint): also right.
    (`assets/MAPS.md` still says `parse_hwm` gives a placeholder tangent: out of date.)
  - Mips: colour averaged as light; normal maps as `Rg8Unorm`, vectors averaged and made unit
    again; roughness raised per mip by the spread of the normals under it.
  - Ambient occlusion: rendered both ways (`gfx ao 1`, with maps from `tools/maps --full`).
    Binding the red channel as occlusion on top of the colour, which already has the occlusion
    multiplied in, changes nothing in sunlight and only deepens shade that is already dark (the
    wagon's inside, the horse's belly). Kept colour-with-AO only, and the red channel is not
    shipped.
  - Car paint is a material extension (`Paint`): clear coat over the tinted pigment, metallic
    flake under it on the silver (little colour, mid brightness: `metallic_paint`), and below a
    skyline the coat mirrors a stand-in town (shaded roofs, then sunlit ground, lit from the
    sky's light of the hour) in place of more sky, which is what puts a horizon line along a
    flank. "Clear coat turns everything white" was a Bevy bug: with a normal prepass (SSAO needs
    one) the stock shader never sets the coat's normal, so its Fresnel term is 1; the extension
    sets it. Glass is the same extension: the mesh normal (the prepass normal behind a blended
    pane belongs to the seats), a mirror of the sky at full strength, less see-through the more
    it reflects. Chrome, alloy and lamp bowls are metallic through the map.
  - Download (`node load.mjs`): before the maps 78.1 MB and 3.3 s to ready; with the maps as
    delivered it would be 125 MB (the first cut that loaded them so took 7.5-8 s in the harness
    against 4.2-4.9 s before, on a busy machine); shipped 84.9 MB and 3.2 s. How:
    `tools/maps` writes `game/assets-webgpu/` (normal maps x/y only, 1024 for player, wagon,
    horse and trees, 512 for cars; roughness maps without the occlusion channel at 512 / 256;
    meshes zlib-compressed: maps 47.1 -> 14.7 MB, meshes 17.5 -> 9.2 MB), and loading does a
    hundredth of a second of work per frame instead of one file per frame. 2048 against 1024
    normal maps could not be told apart in the close-ups (`out/webgpu/materials-full/`).
  - Frame rate, old build against new, alternating runs: on the build machine both sit at the 60 fps cap in `smoke`, `districts` and `vehicles` (59-61 mean over three alternating runs each, lowest shot 56-58 before and 56-61 after), so no cost shows there; on the development machine, with other work running, `smoke` gave 27-47 before and 28-36 after, too noisy to separate (one early pair was 59 against 51, before the roughness maps' anisotropy was cut from 8 to 2). The cost of each feature on its own was not measured.
- [x] **G17 Real reflections.** Done for wet ground and car paint: see "G21 done" below. As it was: Paint, glass, chrome and wet road mirror the sky and a painted
  stand-in for the town, not the scene. Bevy's screen-space reflections need the deferred path,
  which the paint extension (forward only) and the frame budget were not tried against; a
  reflection probe is static. Fixed when: a wet road shows the houses and a car's flank the kerb.
  The stand-in skyline is a ragged line, which on a large flat panel (the van's side, close up)
  can read as a tide mark: `gfx skyline 0` turns it off.
- [x] **G20 done: light after dark** (`webgpu/src/lights.rs`, `core/src/town/dress.rs`; scenarios
  `night`, `headlamps`, `dusk`; before-shots in `out/before-light/`).
  - The core lists light sources (`gfx::Scene::lights`, from `Parts::lights` per cell and the
    cars in `render.rs`): every street lamp, pier lamp and floodlight, lit shop fronts (a colour
    per kind of shop; the amusements' bays in four colours of bulb), a share of house windows,
    headlamps (one beam a car), tail lamps, the police roof light that is lit this instant.
  - The client makes the nearest into Bevy spot and point lights from a pool: 40 lamps, 28 shop
    fronts and windows, 8 headlamp beams, 6 tail lamps, 4 police lights at high quality (10, 6,
    3, 0, 2 at low). Every light has a short range (lamp 30 m, shop 11 m, beam 60 m), so the
    clustered forward renderer charges a pixel for two or three; each fades out towards the
    distance of the first one that missed the cut, so nothing pops; beyond that a lamp is its
    emissive lantern. No street lamp casts a shadow (a wide downward cone needs a map each);
    the nearest headlamps do (`gfx head_shadow`), and lamps and beams within 40 m get
    screen-space contact shadows (`gfx contact`).
  - Night is darker than it was (moon 6 lux, not 60; fill 0.045), and the exposure is held open
    through twilight, so at 20:40-21:30 the sky still has colour over lamp-lit streets.
  - Strengths are in Bevy's lumens and were set by eye (`gfx lamp_lm` 1.4 M, `spill_lm`,
    `head_lm`, `tail_lm`, `blue_lm`): physical values came out about thirty times too dim at
    this exposure and that was not run to ground.
  - Lamps now stand every 30 m along every town road, sides in turn (`graph::edge_surface`);
    with 86 of them lit as real lights on high quality the `night` scenario holds 60 fps. Police lights were not seen sweeping walls in a shot (the `night` burst caught
    a parked car). The helicopter's lamp is not a light.
- [x] **G21 done: wet ground and reflections of the scene** (`webgpu/src/ground.wesl`,
  `surfaces.rs`, `paint.wesl`; scenario `wet`).
  - `gfx wet <0-1>` (default 0.3): tarmac, paving, setts and concrete darken and gloss, and
    puddles stand in the low spots of a noise over the map (more and larger the wetter; flat
    mirrors whatever the surface). `gfx rain <0-1>` puts rings on them and streaks in the air
    (`rain.rs`).
  - Wet ground and car lacquer mirror the scene: the mirror direction is marched through the
    depth prepass (Bevy's own `ssr::raymarch`) and, on a hit, the sky's reflection is exchanged
    for the colour drawn there LAST frame, read from the copy Bevy keeps of the opaque pass for
    refraction (`view_transmission_texture`; a speck of transmissive material in front of the
    camera makes sure the copy is taken). That is what lets it run in the forward pass on
    opaque surfaces that stay in the prepass; Bevy's own SSR needs the deferred path. Misses
    (off screen, the sky) fall back to the sky's reflection, and on paint to the old stand-in
    skyline, which is otherwise gone.
  - G8's "damp patches read as dark blotches at noon" is fixed at the source: the tarmac
    texture no longer has damp patches painted in (`tex.rs` `tarmac`); `wet` `noon-dry`.
  - Limits: nothing off screen is mirrored (a building behind the camera, the top of a tower);
    reflections are a frame late (not seen under TAA at a walk; not looked at in a fast turn);
    puddles do not know the kerbs or the camber.
- [x] **G22 done: the air** (`webgpu/src/sky.rs`; scenarios `views`, `far`, `haze`).
  - Found: Bevy 0.20.1 builds the medium's scattering table with its axes confused unless the
    table is square (`bevy_pbr/src/medium.rs`), and this client asked for 1024 x 256, so single
    scattering was nonsense and the sky was lit by multiple scattering alone. That was most of
    the milky white. It is 1024 x 1024 now (16 MB of table, rebuilt only when the hour or a
    setting changes), over 40 km of air instead of 100 so that it is finer near the ground.
  - Haze (`gfx mist` 0.22 per km, `mist_h`, `mist_dawn`) is thinner and a little blue; morning
    fog (`gfx fog`, `fog_h`) lies on ground below about 60 m and is gone by half past nine, and
    the moor tops stand clear of it. The table's steps are 39 m, so the fog cannot be a thin
    sheet in the beck valley alone: it covers the town too.
- [x] **G23 done: trees, hedges and grass** (`assets/trees.py`, `webgpu/src/leaf.wesl`,
  `grass.rs`, `core/src/town/dress.rs`; scenario `veg`).
  - Trees rebuilt in Blender at three levels of detail (3500 / 780 / 72 triangles for an oak),
    drawn by distance from the middle of each cell's trees (to 85 m, to 200 m, beyond) with
    Bevy's visibility ranges; the WebGL client draws the middle level. Wind in the vertex shader
    (leaves, hedge sprays and grass; bark stands still, so crowns move a hand's width against
    their boughs), the same in the depth and shadow passes; light through the leaves.
  - Hedges carry sprays of leaves breaking out of their top and faces; they are still boxes
    underneath (`veg` `hedge-close`).
  - Grass tufts and flowers are grown by the client on every `T_GRASS` and `T_FIELD` triangle
    within 40 m of the camera, in 8 m tiles, and sink into the ground over the last 14 m.
  - [x] Tufts came up through the tarmac wherever a road crossed grass ground (Garth Road,
    every estate street, country lanes): the ground under a road was grass, the road's surface
    drawn 4 cm above it. `graph::ground_cover` now covers everything under a road's corridor,
    junction, ring or turning head with tarmac (not under a bridge's span); verges and the
    green keep the tufts of their own grass strips (scenario `road-grass`).
  - Not judged in motion: the wind was only seen in bursts of stills, where it is slight.
- [ ] **G24 Still to do for the look.** Lights on the far land (G6); lamps mid-street (G20);
  hedges as volumes; trees' level of detail goes by cell, so a cell changes all at once (not
  seen to pop in stills); puddles that follow kerbs; reflections of what is off screen (a
  probe at the camera refreshed a face a frame would do); soft particles for rain splashes;
  the moor wants heather tufts as the green has grass.
- [ ] **G18 Not looked at closely with the maps on:** the washer's chrome door and the other
  white goods (`job-scrap` shows them small), the hound and hare, trees' leaf normals on back
  faces (the cards are two quads, so each side has its own normal), the helicopter.
- [ ] **G19 The paint row.** `materials` (`paint-row-*`): metallic flake is fine enough that it
  only shows within a few metres; the roughness map's wear is damped to 35% under the lacquer
  (`gfx paint_var`). Tune against reference photos of 90s paint if the cars are to carry a scene.

## Player character (the user's top priority)

- [x] **P1 Arm swing and idle pose.** `pose_human` rewritten: arms swing against the same-side leg
  with a relaxed elbow that folds as the arm comes forward, hang close to the torso, and the pistol
  hangs barrel-down at the thigh at idle. Speed and aim are eased in the renderer so poses do not snap.
- [x] **P2 Stride is too long.** Thigh swing is about 24 degrees at the player's walk and about 20
  at a pedestrian stroll; sprinting (speed passed through, not just `moving`) has a longer stride,
  forward lean, high knee and pumping bent arms. Body height comes from the lowest heel or toe, so
  feet stay on the pavement and the body bobs. Cadence is `sim::gait_rate(speed)`.
- [x] **P3 Aim pose.** Two-bone reach puts both hands on the pistol in front of the chest, pushed
  out along the line of fire; elevation follows the camera pitch (`aim-side`, `aim-down`, `aim-up`:
  the tracer leaves along the barrel). The body turns to the aim; the head is part of the torso mesh,
  so it faces the same heading but does not tilt with the pitch (see P9).
- [x] **P4 Body proportions and build.** Torso is a sculpted form (seat, belt line, belly, chest,
  trapezius slope, thicker neck); the shoulder cap is part of the upper arm and sits inside the
  shoulder line; fingertips reach mid-thigh; hip, knee and elbow joints are rounded so they stay
  closed when bent. Still slimmer in the arm than "stocky" suggests (see P8).
- [x] **P5 Head and face.** Head is one sculpted form with brow, sockets, cheekbones and chin; eyes
  with iris and upper lid, brows, nose with bridge and tip, two lips, ears, short back and sides with
  sideburns, gold hoop, and a flat cap with a full crown pulled down onto a short curved peak. It
  reads as a face now but is not handsome work yet (see P8).
- [x] **P6 Clothing detail.** Waistcoat is a separate shell with a V front, edge thickness, satin
  back with strap, welt pockets, four buttons and a watch chain; shirt collar, sleeves rolled above
  the elbow, belt and brass buckle; knotted neckerchief with two tails; boots have ankle, welt, sole,
  heel, toe-cap seam and laces. Not done: trouser crease.
- [x] **P7 Hands.** Open hand is a palm, curled fingers and a thumb (with a watch and ring on the
  left); the gun hand is a closed fist round the grip, and the pistol has a slide, frame, trigger
  guard, sight and grip, barrel in line with the forearm (down at idle, forward when aiming).
- [x] **P8 Face and build polish.** Superseded by the Blender-built player (B3): sculpted head with
  brow ridge, sockets, eyes with lids and lashes, nose with bridge, wings and nostrils, lips, strong
  chin, ears; stubble, brows and short back and sides painted into the baked texture. Compare
  `out/before-blender-player/player/` with `out/player/` (`head-front`, `head-3q`, `torso`).
- [x] **P9 Head does not move on its own.** The player's head is its own node (pivot at the top of
  the neck). It follows the follow-camera's yaw (about 50 degrees each way, given up when the
  camera is right behind his face) and part of its pitch, settles on the sights when aiming, drifts
  a little at idle and lolls in the ragdoll (`pose_human`, `Gait::look`). Pedestrians and police do
  not have it yet.
- [ ] **P10 Feet slide at the walk.** The player walks at 4.2 m/s (a gameplay number), which is a
  jog; with a natural 24 degree stride the feet cover about half the ground travelled. `walkcycle`
  at `speed 0.2` shows it. Fixed when: either the walk speed drops or the default gait at 4.2 m/s is
  a jog. Footstep sounds (`step_t`) are also not tied to the new cadence.
- [x] **P11 One gun model.** Four shapes built in code (`models.rs` `weapon_geo`): pistol, a stubby
  SMG with a long magazine and wire stock, a long shotgun with wooden stock and pump, a fat launcher
  tube. The aim pose follows the weapon (`pose_human`): pistol at arm's length in both hands, the
  long guns into the shoulder with the left hand forward, the launcher on the shoulder. Bobbies
  carry the pistol, armed police the SMG. `people` (`weapon-*`, `police-aiming`). Still wrong: they
  are boxes and prisms, not models; the left hand only roughly meets the fore-end; the fist was
  made for the pistol grip.

## Other characters

- [x] **C1 Pedestrians and police are the Blender people** (`assets/people.py`, `PEOPLE.md`):
  ten townspeople (`look % 10` is the model, in the order the looks always had; the tens of the
  look pick one of eight heights, 0.965-1.035; the two women are drawn at 0.93), two bobbies and
  the armed officer, on the player's parts and pivots, so `pose_human`, the ragdoll, the trap
  driver, the coursing men and getting in and out drive them unchanged. `vehicles` (`people*`),
  `people` (`crowd-*`, `four-close`, `police-*`). Still wrong: ten models is few in a crowd (two
  the same turn up side by side; a tint or a second texture per model would help); the people
  are skinned now (G11; `joints` `people-walking*`, `people` `four-close`) and the two women's faces
  were filled out (they were gaunt), though they are still plain work at 1,400 triangles a head;
  a ragdoll is always full size, so a woman grows 7% as she falls.
- [ ] **C2 Ragdoll joints.** `ragdoll` (`fall*`): limbs are straight rods because the ragdoll has no
  knees or elbows. Fixed when: knees and elbows bend during the fall and the pose on the ground
  looks slumped, with the get-up not snapping.

## Vehicles

- [x] **V1 Starter car is boxed in.** (kerb ahead of the spawn kept clear; `smoke` passes. The world still holds ~260 cars.)
  Original note: `smoke` fails `expect car_kmh > 15`: driving straight from the
  spawn hits a parked van after about 27 m. Also the world holds about 260 cars at start, which is
  far more than is ever visible. Fixed when: `smoke` passes and the car count is sane (under ~120)
  without streets looking empty.
- [x] **V2 Cars are the Blender models** (`assets/cars.py`, `CARS.md`; `render.rs` `car_surf`,
  `build_car`): all eight kinds, paint tinted by the car's colour (`Mat::Tint`: one material per
  kind and colour), real glass you can see the cabin and the driver through on WebGPU (the panes
  are told from the rest of the mesh by their inner twin, `meshgen::split_glass`; WebGL keeps the
  painted panes), roof lights that flash using the lens parts, head and tail lamps that glow from
  dusk to dawn on anything being driven (`Mat::CarLamp`; WebGPU), burnt-out wrecks (blackened, no
  glass or lamps, down on their tyres, a door hanging). Beyond 55 m a car is one node of three
  coarsened meshes (`meshgen::coarse`, 11 cm cells: about a quarter of the triangles), within it
  the full model. `vehicles` (every shot), `dusk`.
  Still wrong: the far form swaps in with a visible change of wheel shape if you look for it, and
  a jump of the camera that changes thirty cars at once costs a frame or two (`vehicles`
  `far-form` showed 19 fps for that one shot on one run, 52 on the next); lamps are discs in front of the lenses and light
  nothing (G5); no brake or reversing lights; wrecks keep whole tyres and the paint only darkens;
  the driver sits low and 10% small because the figures are longer in the body than the cabins
  (`driver-through-the-screen`); pedestrians and police still appear beside a car when they bail out.
- [x] **V3 Wheels turn and steer.** Hub-pivot wheel parts roll with `Car::odo` and the front pair
  steer with `Car::steer` (eased; 30 degrees at full lock); `show <door> <steer>` holds parked
  cars' doors open and wheels on lock for looking (`vehicles` `*-open`, `driver-steering`), `driving`.

## Town

- [x] **T1 Draw distance pop-in.** Beyond the loaded cells every block now has a low-detail
  stand-in out to 1.9 km (M3): what loads at 320 m replaces a box of the same size and colour
  rather than appearing against the sky. `far` (`town-from-above-the-viaduct`,
  `town-from-a-kilometre-nearer`, `town-on-arriving`).
- [ ] **T2 Streets are too wide and bare.** Partly done: roads have classes (`world::Road`,
  `core/MAP.md`): terraced streets are 10.4 m with wide flags and cars half on the pavement,
  estate roads 12.8 m with grass verges and the odd young tree, lanes 7.2 m with no markings,
  main roads keep 16 m with a hatched middle, bus-stop cages and shelters, and A-roads in the
  country have centre and edge lines; traffic keeps to a lane that suits each (`Road::lane`).
  `districts` (`semis`, `terraces`), `border`. Streets now have names and name plates (M10), and
  give-way lines are only painted where three roads meet and not across a main road that
  carries on. Still bare: no kerb drops, drains, road wear, speed bumps, parked-car rhythm
  outside houses; verges are plain strips.
- [ ] **T3 Houses are flat-fronted.** `districts` (`semis`, `terraces`): windows, doors and sills
  are paint on a plane. Fixed when: doors and windows are recessed, sills and lintels stand proud,
  semis have a bay or porch, gutters and downpipes are geometry.
- [ ] **T4 Texture repetition.** `districts`: every terrace bay is one of three tiles, and grass,
  tarmac and pebbledash tile visibly at distance. Fixed when: more variants and large-scale
  variation break up the repeats.

## Harness

- [ ] **H1 Compare runs.** Keep the previous run's shots and write a before/after sheet so a
  reviewer can see what a change did.

- [x] **S1 The first frame is complete.** Reported from play: the surroundings change during the
  first look round. What the code does: `Sim::new` already makes all 81 cells (9 x 9, `LOAD_R` 4)
  before the first frame, and `smoke` now checks `cells == 81` on its first snapshot; shots taken
  the moment the game is ready and six seconds later are the same (`do` run `firstlook`). Two real
  gaps were closed: a `?tp=` start moved the player after the cells were made, so that start did
  stream them in a few a frame (`App::new` now makes them all), and the WebGL client told the page
  it was ready before its first frame had put the meshes in the scene (now after). What still
  changes by design: walking over a block boundary (the start is 9.6 m from one) loads the next
  row 320 m away at two cells a frame and swaps bare far terrain for blocks (T1, L1); the mist
  hides most of it on WebGPU. If that is what was seen, the fix is G15 (low-detail stand-ins
  beyond the loaded radius) or loading one ring further than is drawn.
  `a_cell_generated_twice_is_identical` (`render.rs`) checks 361 cells come out the same twice.
  Start-up in the harness (local server, nothing cached) went from 2.7 s to 4.5 s on WebGPU and
  from 4.3 s to 5.6 s on WebGL; that is the 28 MB of new models and atlases, not the cells.

## Terrain and countryside (added with the hills)

- [x] **L1 Far terrain is one flat green.** Done with M3: distant land has each field in its own
  texture, lanes between, hedges, walls, hedgerow trees and woods. `far`, `terrain`
  (`fields-overview`, `moor-overview`), `map-aerial`.
- [ ] **L2 Big buildings on slopes stand on tall brick plinths.** `terrain` (`estate-slope-overview`):
  towers, parades and sheds take the highest corner as floor level. Fixed when: they step, or the
  ground is cut and filled so doors meet the pavement.
- [ ] **L3 Driving ignores gradient.** Cars tilt with the ground but hills do not slow or speed them.
- [ ] **L4 Crop field rows shimmer** at a distance (`terrain` `west-fields`).

## Blender-built assets

- [ ] **B1 Horse: finish the sculpt.** Partly done: the shoulders and quarters are now broad shallow
  masses running into the barrel with the tops of the legs inside them, the nostrils sit on the
  muzzle, and the horse walks, trots and canters (`beasts.rs`). Still wrong (`home` `horse`,
  `horse-shoulder`; `trap` `standing-side`): the barrel is a plain tube with no belly line or
  flank hollow, the quarter still shows as a raised panel in flat light, legs hinge visibly at
  knee and hock, and the mane is one piece with the neck so it cannot lift. About 32,000
  triangles a horse (the feather, mane and tail locks are most of it): fine at the numbers on
  screen now, but worth a low-detail version if fields fill up.
- [ ] **B2 Wagon: paint and carving.** `home` (`wagon-*`): structure is right; still wanted are
  painted lining and scrollwork in the texture, carved crown boards, a decorated door-less front
  and wear. Two stray dark triangles at the front board corners.
- [x] **B3 Player built in Blender** (people still to do, see B5). `assets/player.py` builds him as
  11 rigid parts (body, head, thigh/shin/upper l+r, fore_l with open hand, fore_r, hand_r fist),
  about 22,700 triangles, one 2048 atlas (`game/assets/player.{hwm,png}`, `T_PLAYER`); `render.rs`
  `player_surf` swaps them in for the code-built parts and the same poses drive them. Head, hands,
  boots are voxel-fused blobs; cloth is lofted; detail is painted with model-space layers
  (`hwm.Kit.mat_paint`, `mat_cloth`). Still wrong, in rough order of how much it shows:
  - (fixed, G11) rigid joints: he is one skinned mesh now, about 24,400 triangles; the very
    bright white shirt is an off-white cotton, and the step under the jaw is gone (the neck is
    part of the head's skin): `player` `head-3q`, `walkcycle` `run-side*`, `aim-*`;
  - no normal map, so cloth weave and folds are only colour and baked occlusion; the game light is
    flat on the face when the sun is behind him (`player` `head-front`);
  - shoulders are a little puffed and square; the neckerchief knot reads as a small tie; the collar
    has a couple of hairline cracks where its turned edge meets the shirt (`player` `torso`);
  - the pistol is still the code-built box and the fist only roughly wraps it (`gun-hand`), see P11;
  - the watch chain and laces alias at distance; texture density on the face is about 2 px/mm.
- [x] **B5 Pedestrians and police in Blender.** Built (`assets/people.py`) and in the game: see C1.
- [x] **B4 Cars built in Blender.** Built (`assets/cars.py`) and in the game: see V2, V3. Props too
  (`assets/props.py`): wheelie bins (tub tinted), pillar boxes, trolleys, cones, benches as
  knock-over props; phone boxes, skips and round bales as fixed scenery (`town.rs` `model0`).
  The code builders for cars, people and props are gone from `models.rs`; the one thing still
  built there besides the weapons is the striped windbreak on the sands, which has no model.
  For the Blender side:
  - the windscreens' painted see-through texture has pale triangular streaks (`vehicles`
    `saloon-cabin` before the glass was made a plain tint on WebGPU; still what WebGL shows);
  - the figures do not fit the cabins: seated at the `driver_seat` hip point a 1.8 m figure's
    head is through the roof of the four small cars, so the game sinks the hips 11 cm, reclines
    24 degrees and draws drivers at 0.9;
  - there is no part for the lamps (only `marks`), so they cannot be lit as lenses; a `lamps`
    part, or lamp faces in their own UV island, would let them glow properly;
  - nothing to mark which triangles are glass or interior: a `glass` part and an `interior` part
    would save the pairing trick and let the far form drop the cabin;
  - a low-detail version of each car (2-3k triangles) would be better than the game's vertex
    clustering; so would one of each person for crowds;
  - no model for a windbreak, a hydrant or a bottle bank; the stall has no awning.

## Horses and traps (user request; next round, after the player-model and gameplay agents finish)

- [x] **H1 Horse-and-trap as a vehicle.** `CarKind::Trap` in `sim.rs`: paces instead of a throttle
  (W trots at 20 km/h, Shift canters at 35 while the horse's wind lasts, Space holds a walk or pulls
  up, S backs), a turning circle about twice a car's, no burning or exploding (knocks cost the trap
  until it sheds a wheel and stops; gunfire and bangs make the horse bolt for a few seconds; the
  horse is never hurt). Drawn by `render.rs` `sync_trap` and `beasts.rs` `animate_horse`: walk, trot
  on diagonal pairs and canter from the real speed and distance, body riding on the hooves that are
  down, head nodding at the walk, tail carried, wheels turning with distance, the horse leading the
  cart into a turn, collar, pad and breeching, a seated driver (a pedestrian for NPCs, the player
  when he drives) with reins through the terrets to the bit. NPC traps are about one vehicle in
  fifteen in town and one in three on the lanes; cars sit behind one at its pace. Hooves (clip-clop
  following the gait) and iron tyres in `main.js` `hooves()`, no engine. Scenarios `trap`
  (`walk-side*`, `trot-side*`, `canter-side*`, `turning-*`), `traffic-traps`. Still wrong:
  - hooves slide a little at the trot and canter (the legs are rigid two-piece and swing less than
    the ground covered needs): `trap` `trot-side*`;
  - there are no traces, the shaft tips stand ahead of the shoulder, and the pad and breeching are
    plain bands that float a little off the barrel: `trap` `standing-side`, `driver-front`;
  - cars never overtake a trap, they follow it; on a long lane that makes a queue (which is true
    to life but nobody has checked how it plays);
  - the NPC driver is a pedestrian sat down: no whip hand, no looking about;
  - the broken trap tilts with a wheel laid beside it (`trap` `shed-a-wheel`), but the driver sits
    level and the horse stands as if nothing had happened.
- [x] **H2 More horses.** `world::HorseSpot` (coat, size, roam) placed in `town.rs`: a neighbour's
  mare on the home green, cobs tethered on about six greens in ten (always the one north of the
  camp) and on one lane verge in six, and two to four turned out loose in four pastures in ten.
  `animals.rs` makes the loose ones wander a few metres at a walk, graze, keep apart, trot away
  from a motor and stay inside their field; the player cannot walk through them. Coats: piebald,
  bay, skewbald and dapple grey, baked on the same unwrap by `assets/horse.py` (`horse_*.png`,
  1024 px). Scenarios `horses`, `home` (`mare`, `green-from-above`). Still wrong: a loose horse
  walks through a parked car or another animal's collider if one is in its field (the fields are
  kept clear, but a car driven in is not avoided once it stops); tethered horses have a peg but
  no rope; the bay and the grey have only been seen from a distance (`horses`
  `pasture-from-the-gate`, `traffic-traps` `lane-front`), nobody has looked at them close up.
- [x] **H3 Getting in and out.** `sim.rs` `Board` / `update_board`: round to the driver's door (the
  right; the other side if the door is against a wall; either step of a trap), a hand to the
  handle, duck and slide across (or a foot on the step, up and round onto the box), and the
  reverse on leaving: about a second, up to two when he has to go round the car. Being hurt or
  knocked down breaks it off, F again backs out, a vanished or burning vehicle ends it, and it is
  forced to finish after 3.2 s whatever happens. Leaving at over 4 m/s is still the old bail-out.
  Poses in `render.rs` `board_pose` (per-leg sit, reach with either hand, duck, rise). The cars are
  one mesh, so nothing swings: `CarGfx::door` is there for a door node and `Sim::door_open(car)`
  gives its angle (0..1). Scenarios `enter-car` (`round-and-in*`, `door-in*`, `door-out*`),
  `mount-trap` (`climb*`, `get-down*`). Still wrong: he passes through the door skin and is
  simply hidden once sat in a car (no interior yet, see V2/B4); pedestrians and police still
  appear beside a car when they bail out; the walk round the car is a fixed 6 m/s jog.
- [x] **H4 Coursing on the fields.** A quarter of pastures (`town::pasture_of`): three men by the
  south hedge, one holding a running dog on a slip. Every 12 to 22 s a hare breaks from a side
  hedge, crosses in front, and is given law; the dog is slipped, runs her up the field at about
  60 km/h in a double-suspension gallop and runs wide at each of her jinks; she goes through the
  far hedge, the dog casts about and trots back. The dog is held off her in the rules (never
  within a metre; `animals.rs` `the_hare_always_gets_away`). Scenario `coursing` (`the-course*`).
  Still wrong: the men are standing figures with no reaction (no shout, no walking up); the dog's
  back cannot flex, so the gallop is all legs and pitch; the hare is small and grey against the
  grass from any distance; the dog and hare pass through sheep-free grass only because coursing
  fields are kept empty.

## Gameplay (jobs and progression; `core/src/jobs.rs`)

What exists. Work is taken at boards: the wagon on the green (gold square on the map) and a
noticeboard on about one block in eight (blue squares); stand at one and press 1-4. A job is a list
of stages, each a set of targets done in any order (on foot, pulled up in a vehicle, driven through,
or "get in this vehicle"), with an optional clock, an optional condition bar (load, patience, stock,
bodywork) that knocks and police wear down, a stake, pay and reputation. Destinations come from the
generated map by rule, so it works anywhere. Eight kinds: chippy run (on foot, any order, paid per
door), scrap round (van, lots off pavements, weigh in), giving a lift (patience), hay for the cob
(farm gate, carry bales, feed the horse), hot load (tarmac against the clock), car boot run (your
own stake, sell elsewhere), over the tops (timed gates on the moor lanes), chore it back (find a
dumped motor in a search area and return it unmarked). Reputation has five tiers that unlock kinds
and raise pay; money buys a van (no hire cut), heavy springs, a 4x4, an engine tune, repairs and
having your motors brought back. Police heat stops hand-overs and hiring, drains a passenger's
patience and shakes scrap off the van; death or arrest loses the job and any stake. Progress is
saved in localStorage; the title screen has a reset.

- [x] **G1 Job framework, eight kinds, boards, progression, save.** Scenarios `job-chippy`,
  `job-scrap`, `job-lift`, `job-hay`, `job-tarmac` (driven by keys), `job-boot`, `job-moor` (driven
  by keys), `job-fetch`, `job-progress` (fail, yard, tiers, reload) all pass; 17 unit tests in `jobs.rs`.
- [x] **G2 Someone's chored the gry.** `JobKind::Gry`, built on Fetch: the cob is gone from its
  tether on the green (`Sim::gry_chored`), he and a trap are somewhere in a search area, and he has
  to be driven home to the kerb by the wagon with his nerves intact (knocks and police fray them).
  Offered at the wagon every third job in place of the moor run; `job start gry`. The trap also
  counts as a vehicle for every job that needs one, and a scrap round can be worked off the back
  of it (not tarmac). Scenario `job-gry` (`empty-tether`, `found-him`, `back-on-his-tether`).
  Still wanted: riding or leading the cob without the trap, the police taking an interest in a
  horse on a main road, returning a "borrowed" cob before the fair, a trap taxi fare, and keeping
  the trap as something you own (it is put away when the job ends).
- [x] **G3 Job things are real** Scrap lots are fridges,
  washers and cookers on the pavement and are roped on the van's roof rack as they are collected
  (or behind the seat of a trap), and the one that falls off in a chase is the last one loaded;
  hay bales lie on the verge, are carried in his arms and stacked on the motor's roof; the
  car-boot pitch is the stall; noticeboards are the board model with a small marker over the
  roof; the lift passenger is one of the townspeople who waits, walks round to the nearside front
  door, opens it, gets in and sits, and is stood on the kerb when the job ends (`jobs.rs`
  `Rider`, `rider_tick`). `job-scrap`, `job-hay`, `job-lift`, `job-boot`. Still wrong: loads go
  on the roof because the vans' rear doors do not open; the passenger walks a straight line to
  the car's corner and through anything in the way, and does not walk away afterwards (they
  appear on the kerb); nothing is shown for the stock of a car-boot run or for tarmac.
  - [x] Lots hung in the air beside a roof (a fridge on its back stuck out over the road from a
    4x4): they were placed by fixed numbers, not the vehicle. `render::sync_load` now packs them
    on each vehicle's own deck (the van's rack, the flat of a car's roof measured from its
    model, the bed behind a trap's seat): side by side, row behind row, then stacked, three
    layers at most; on a roof they lie on their backs, turned about their own middles; behind a
    trap the washers and cookers stand (test `loads_fit_their_vehicle`, scenario `roof-loads`).
  Original note: `job-scrap` (`first-lot`), `job-hay` (`bale`), `job-boot`
  (`at-the-pitch`): scrap is a white news box or a bin, bales are only a floating marker, the market
  pitch is one umbrella, boards are a blue news box with a diamond over it, nobody visibly gets in
  for a lift. Fixed when: fridges, washers, bales, a board/phone box and a stall are their own props,
  a load shows in the van, and the passenger is a person who walks to the car.
- [x] **G4 Destination beacon** Every target has the beacon
  model glowing amber and turning, a broken ring on the ground the size of the place to stop in
  (it follows the slope), a thin bright pole 16 m high and, on WebGPU, a soft additive column of
  light 46 m high (`render.rs` `build_marker`, `Mat::Beam`). `job-boot` (`at-the-pitch`),
  `job-hay` (`at-the-gate`). Still wrong: the WebGL client has no column (its materials do not
  blend), only the pole; the column is the same by day and night; no route on the minimap (G5).
  Original note: Every job shot: the target is a small glowing diamond
  (a reused pickup) plus a HUD marker. Fixed when: a tall soft light column or ground ring marks the
  target and can be seen down a street, and the stop zone is drawn on the road.
- [ ] **G5 Driving to a job is flat.** `job-tarmac` (`on-the-way`): the scripted van that keeps its
  foot down rams traffic, gets heat and is arrested, which is right, but there is no route line on
  the map, traffic does not react to you, and nothing is said on the way. Fixed when: the minimap
  draws a road route to the target and there is light chatter (passenger lines, the load cooling).
- [ ] **G6 Balance by play.** Pay, clocks and prices were set by arithmetic and one driven run each
  (`jobs_overview` prints them). The moor clock (about 50 s for 640 m with three corners) and chippy
  clock on foot have not been played by a person. Fixed when: someone plays each kind twice and the
  numbers are adjusted; add a par/gold time on the moor run and keep the best in the save.
- [ ] **G7 More to spend on and a reason to go home.** Only four purchases. Ideas that fit: paint and
  brass for the wagon, a second cob, a trap, a pitch at the horse fair, feeding the cob as a daily
  need that boosts pay. Fixed when: there is always something to save for past the 4x4.
- [ ] **G8 Givers are names only.** Each board invents a neighbour's name per job. Fixed when: a few
  recurring people stand at their boards, remember jobs done for them and offer follow-ons.
- [ ] **G9 The first minute.** A toast points at the wagon after six seconds; the starter car is a
  block south of the green. Fixed when: a new game starts at the wagon with the list open and the
  first job explained in one line.
- [x] **G10 Board placement is by hash.** In the planned town work is posted at named places:
  the Post Office, the four pubs, the chippy, the market place, the estate shops, Hartwell's
  yard, the bus station, the amusements and the fair field (eleven boards and the wagon;
  `jobs::board_at`, `plan::Kind::has_board`). Jobs name places too: scrap is weighed in at
  Hartwell's Yard, car-boot stock goes to Skelby Market Place or Fair Field, two lifts in three
  go to a landmark, hay comes from a named farm. Outside the plan boards are still hashed.
  Still thin: Langrigg Estate, Howe Bank and the works have one board or none within 300 m.
- [x] **G11 Work that belongs to a place.** Three kinds tied to landmarks (`jobs.rs`; unit test
  `the_jobs_at_places_are_at_their_places`, and all three in `the_other_kinds_play_through`):
  **Market day** (`stall`, first offer at the market's board): a pitch by the market cross to
  get behind, three to five sales against one clock (stand to the stall for three seconds; each
  pays on the spot, more the more clock is left), a box fetched from the van between sales;
  `job-stall`. **Match day** (`match`, first offer at every pub, second at the bus station): the
  Lift job with a kick-off to make at Beck Lane; `job-match`. **To the fair** (`fair`, at the
  Fair Field's board, from tier 1): a cob and trap got up on at Cob Close and driven to the
  Fair Field with his nerves intact, where the dealer takes him; `job-fair`. Still thin: nobody
  walks up to the stall to be served (the browsers of `crowd.rs` are not customers), the match
  fare is one man not a carload, the fair has no haggling, and the moor run (`job-moor`) now
  takes whatever lanes are left on the moor, a gate every second junction, so its gates can be
  round a corner from each other: the clock has not been re-tuned by play (G6).

- [x] **G12 Bare-knuckle boxing** (`core/src/boxing.rs`, `fight.rs`; `docs/STORY.md` 6.7). Fists
  are the default (a gun only once found: an ammo pickup, or `weapon`); left button jab, Shift+left
  hook, right button cross, Shift+right body shot, Space a guard, C a slip (with A/D) or a duck, V
  a shove, Q squares up (the fight camera holds both men; anyone coming for him squares him up by
  himself). Stamina, a guard that wears down and breaks, daze that puts a man down into the
  ragdoll and has him get up (a fair-fight man as often as his style allows, a street brawler
  stays down), hits shown by side and to the body, counters. Styles: brawler, boxer, big lad,
  coward (runs when hit or when a mate goes down); they read a held guard and slips and tire.
  Several take turns and circle; onlookers come; after a while somebody rings the police and the
  lads walk off. Fair fights at the Fair Field and behind every pub (F at the ring): a bill of
  four, referee, count of ten, purse and name. Fists never kill (unit test). Scenarios `boxing`,
  `fair-fight`. Still wanted: a real hit-reaction animation set (today a lean of the chest and
  the head), feet that step with the punches, men in the bill with faces of their own, the purse
  scaled by standing, sound beyond the thud.
- [x] **G13 Mallone's organisation** (`core/src/gang.rs`; 6.6). Turf from the network (Beckfoot
  Works, the Staithe and Fish Quay, Howe Bank Estate, Carr Lane Estate), shown red on the map once
  a lookout has rung ahead; a threat of five of its own (red marks under the heat) that wears off
  quickly off his ground and slowly on it unseen; lads on foot, a lieutenant at level 3 (names are
  placeholders: open question 3), motors that follow on the road graph and box a car in without
  ramming and let the lads out; they back off off his ground and when the police come. His fronts,
  the skip hire and the boxing club, have boards. `gang threat`. Scenario `gang`. Still wanted:
  the lieutenants as people in the story, the boxing club as a venue with its own bill, the
  lookouts' phone as a prop, the threat spilling into what the estate's doors do (S14).
- [x] **G15 The docks, Mallone's warehouse and stealth** (`core/src/docks.rs`, `stealth.rs`,
  `town/docks.rs`, `render/stealthgfx.rs`; `docs/STORY.md` 6.8, beats 9-10). The staithe redrawn
  in `network.txt` (Dock Road moved north, a `Staithe Road` lane down to the quay through the
  dock gate, the basin's edge a straight quay), `place docks "Mallone's Warehouse"` and `place
  "The Staithe"`. The warehouse with a walkable interior: brick-and-sheet shell with roof-lights,
  two bays, side and fire doors, pallet racking with the product, low pallets for cover, a
  block-built store room and office, strip lights (`gfx::LightKind::Strip`), the camera kept
  under the roof (`docks::ceiling`), the sky's fill and the sun taken down indoors on both clients
  (`gfx::Scene::indoor`). Outside: quay coping with bollards and ladders, two cranes,
  containers, drums, the kennel, a watchman's cabin, sodium lamps, chain-link fence and gate.
  Stealth: sight cones by light, crouch and running; a meter per guard (patrol, suspicious,
  investigating, alert, searching); noises with radii, less through walls; C crouches (when his
  hands are down), T throws a bolt; F lets the dogs out, sets the heap alight (lighter from the
  office), pulls a pallet off a rack, puts the lights out at the fuse; caught unarmed it is a
  fight (beaten, he is put back); two on him at once raise the alarm (Mallone's threat to 5,
  his motors once he is off the docks); the captivity start with a pluggable way out
  (`stealth give key|knife|word`), out by the van or by swimming (deep water: `moves.swim`,
  ladders up the quay). HUD marks per guard, a light gauge. Scenarios `docks`, `warehouse`,
  `stealth`, `escape`; unit tests in `docks.rs` and `stealth.rs`.
- [ ] **G16 Stealth, what the first version leaves out** (scenarios `stealth`, `escape`,
  `warehouse`): guards have no animation of their own for looking round, searching or calling
  out (they stand and turn), no barks or radio chatter, and no look of their own (Mallone's lads'
  townspeople models); the dogs are the coursing hound and only chase and bark (no bite, no
  holding him); the thrown bolt is not drawn in the air; the heap burns forever the same and puts
  nothing out; a swimmer is the walk cycle low in the water (no stroke) and only the quay's three
  ladders and the shelving banks let him out; no boat; the van at the bays is the only vehicle
  set up for the way out; the WebGL client lights the inside by its one morning (no strip lights,
  no night); the outside sodium lamps are damped indoors rather than shadowed, so a lamp near a
  wall still glows a little through it on WebGPU (`escape` shot 01); the guards' hearing through
  walls is a single ray at head height. Fixed when each has its own shot in those scenarios.
- [x] **G14 Prejudice, first version** (`core/src/prejudice.rs`; 6.5): a stop and search by the
  next panda in sight of him every few minutes (stand for it: twenty minutes gone, a gun found and
  taken with fifty pounds; walk off: failing to stop); the shopkeepers of the estates' shops and
  the supermarket come to the door and refuse him, watch him to the door, or serve him like
  anybody by his standing (honest work and the estate up, hurting people down); everything he
  does counts half as much again with the police (said on the HUD); the Gazette's billboards
  carry a headline that follows the story and gets it wrong. Unit tests in `prejudice.rs`. Still
  wanted: a scenario of its own (`prej search`, `prej shop`, `prej board`), docked pay and boards
  that will not hire him (S16), being moved on from a verge, the phone-in radio.

## The map (user request)

- [x] **M1 The first view must not change.** See S1: all 81 cells are made before the first
  frame; the distant map (M3) is also built on the first frame.
- [x] **M2 A fixed, authored heartland with procedural edges.** Done: see "What was built" below.
  Original note: Today every block is derived from
  a hash of its coordinates: the same every session, but nobody chose it. The user wants "a map
  that's baked in, and the edges of it procedurally generated as we move towards the furthest
  edges". Make the central region (roughly 3 km square round the start: the home estate, the
  green, a town centre, the works, the seafront, a ring of farms and the nearest moor) a designed
  layout stored as data in the repo (a district-and-landmark plan plus a height map, editable by
  hand), built once into mesh packs that the client streams, with named landmark places (a pub,
  the scrapyard, the market, the horse fair field, a church, a viaduct). Beyond its border keep
  the current procedural generation, blended across a few blocks so the join does not show.
  Fixed when: the plan file exists and changing it changes the map; two sessions show the same
  heartland; jobs can name real places; `terrain`/`districts` scenarios still pass.
- [x] **M3 Distant land matches near land.** `render.rs` `Far` + `town/far.rs`: out to 24 blocks
  (1.9 km) every block is drawn from the same plan and rules as the real cell: its ground in the
  real texture with the carriageways between blocks at their class's width, buildings as boxes
  with roof colours (semis, terraces, towers by their real number of floors, parades, sheds,
  cooling towers, stacks, the gas holder, the church and spire, the viaduct, the mast, the
  engine house, the pier, floodlights), woods as blobs, hedges and walls as strips, the beck
  as a line of water. The boxes are 0.5 m smaller than the real buildings so they are hidden
  inside them once the cell loads; trees and hedges are left out wherever the real cell is
  loaded. Rebuilt every 320 m of travel (about as much work as the old plain mesh). Both
  clients. Scenarios `far`, `map-aerial` (`whole-town-from-very-high` is nearly all stand-ins).

**What was built for M2** (the plan is `core/map/*.txt`, the format `core/MAP.md`):
Skelby, 38 x 38 blocks. The Front with Coronation Amusements and Skelby Pier; Staithe Bank's
terraces climbing 20 m to the town centre (High Street, Skelby Market Place, the Post Office,
St Hilda's, the bus station, The Wagon and Horses, Savemore); Skel Beck running down a valley
across the north of the town with a stone bridge face at every road; Beckfoot Works on the flat
beyond it with Hartwell's Yard, the power station's cooling towers, the gas works and the Beck
Lane football ground; council estates on the edges (Whinney Garth, the home estate, with The
Green and the wagon; Carr Lane; Langrigg with its school; Howe Bank) and The Heights' tower
blocks; allotments, the cemetery, the Fair Field and Cob Close on the southern edge; farms,
woods and lanes all round; Skelby Moor to the north-west with the Raven Howe mast and a trig
point, Blea Rigg to the south-west with the ruined engine house; the brick Skelby Viaduct over
the beck's gill west of town. Three main roads (Langrigg Road, Moor Road - High Street - Staithe
Bank, Coast Road). `M` in the game shows the map. Scenarios `map-aerial`, `landmarks`, `border`,
`far`.

Still wrong, roughly by how much it shows:

- [x] **M4 The grid shows.** Superseded by M14: the town is built on the road network of
  `core/map/network.txt` and the lattice, `roads.txt` and `tools/townplan.py` are gone. What
  follows is the history. What was done on the lattice: `roads.txt` can leave a road out
  (`none`), make it a `track` or a `path`, or `merge` a rectangle of blocks into one holding;
  about 840 stretches are left out, 260 are tracks and 210 paths (`tools/townplan.py` drafts
  them, seeded, checking that everything left can be reached). Traffic keeps to the roads that
  are there and out of dead ends (`world::neighbors`, `through_node`; tests
  `the_roads_that_are_left_still_join_up`, `traffic_keeps_to_the_roads_that_are_there`); fields
  run across missing lanes and are cut by hedges on no grid, woods spill over, the town's
  closed streets are back yards, greens and works yards; the map and the distant stand-ins
  follow. `map-aerial` (`viaduct-low`, `skelby-moor-and-the-mast`, `fair-field-and-the-south-
  edge-of-town` against `harness/out/before-town/`), `t-junction`. Still wrong, and not to be
  fixed on the lattice: no road bends; the terraces and the centre are still islands of 64 m in
  16 m of tarmac (`town-centre-looking-north`); every estate block is the same two rows of
  semis (no closes or crescents); Staithe Steps is a level cobbled path with no steps; the
  viaduct still runs due north; the coast is a ruled line; outside the plan the lattice is whole.
- [ ] **M5 Landmarks are plain.** `landmarks`: the church has no buttresses or tracery and its
  windows are dark panes; the scrapyard's crane is a few yellow boxes and its heaps are brown
  blobs (`scrapyard-inside`); the bus station has no buses; the football stand has no seats or
  crowd; the market stalls have no traders (nobody stands at a landmark: pedestrians only walk
  the pavements); the fair has horses, wagons and traps but no people; the pub's lettering is
  mirrored on its second bay (an old fault of `pub_house`). Partly done: the sign font has lower
  case, digits and the apostrophe ("HARTWELL'S", "St Hilda's Church"), every pub has its own
  name on a fascia, and the places have people (M12). The rest stands.
- [x] **M6 The beck is a ditch.** It winds and widens into pools (`world::beck_course`), runs
  through the block edges where no road crosses, has eight road bridges, six narrow stone
  footbridges on paths, stepping stones here and there, and trees that follow its banks; east
  of Coast Road it runs walled through the Coble Landing (cobles hauled out on a cobbled hard,
  net sheds, the kipper house) and out of an arch in the sea wall across the sands, with the
  working cobles drawn up beside it (`town/water.rs`). `beck`. Still wrong: flat blue water with
  no flow; the bridge arches are still dark rectangles; a footbridge is a causeway with a
  painted arch, not a span; the stepping stones are decoration (he wades); nothing floats; the
  channel is the same V in town as in the fields except at the Landing.
- [ ] **M7 Nothing uses the viaduct or the pier.** The viaduct's deck cannot be reached or
  walked; the pier can be walked (`world::pier_deck`) but his feet are really on the sand
  below, so shots are fired from there and a jump looks odd, and the sands cannot be walked
  under it.
- [ ] **M8 Stand-ins are guesses where the cell is random.** Partly done: park and hedgerow
  trees, the beck's trees and which market stalls are up are now chosen by hash and agree
  (`park_trees`, `hedge_trees`, `beck_trees`, `crowd::market_stall`), and the stand-ins know
  about missing roads, inner hedges, the station and the Landing. The rest stands. Original
  note: Park and hedgerow trees are at
  different places in the stand-in and the cell, a town-centre block's second parade is always
  drawn short, and stacked scrap, market stalls, graves and allotment sheds have no stand-in, so
  those change as a cell loads at 320 m (`far` `town-from-a-kilometre-nearer` against
  `town-on-arriving`). Fixed when: the random choices that show from a distance are made by
  hash, as the towers' and the works' now are (`town::tower_floors`, `works_kind`).
- [ ] **M9 The edge of the plan is all moor.** `border` (`north-edge-*`, `south-edge-*`): the
  procedural rules make high rough ground round most of the plan, held down near it
  (`world::CALM`) but still moor and pines, so the designed farmland ends in a ring of
  heather except to the west. Not a seam, but not chosen either. Fixed when: the procedural
  ruggedness is turned down near the plan as its height is, or the plan grows.
- [x] **M10 No street names or signposts.** Every road in town has a name (the authored ones in
  `network.txt`, the generated ones from `core/map/streets.txt`, a list of about 900, then word
  lists; test `every_street_has_a_name_that_can_be_written`). On the road graph
  (`town/signs.rs`): a name plate at the back of the pavement round each corner of a town
  junction of three or more, facing across the street it names, and where a lane leaves a
  bigger road (`plates_at`); a fingerpost where a main or A-road meets others, roundabouts
  included, with arms at any angle (`fingerpost_at`); "SKELBY welcomes careful drivers" where
  each A-road or main road comes into town (`town_signs`); flags with the route at bus stops.
  `names`, `signs`. Still wrong: plates are on posts, never on a wall; at a junction with a
  very short arm the plate can stand in the corner of the next one; the works gates and farms
  lost their boards with the lattice; signs are not lit at night.
- [ ] **M12 People at places are thin.** `people-places`. `core/src/crowd.rs` puts people where
  they would be by the part of the day: traders and browsers at the market, queues at the bus
  station and the stops, drinkers and smokers at the pubs, a queue and a crowd at Beck Lane of
  an afternoon and a kick-about of an evening, dealers at the fair, allotment holders, anglers
  on the pier, walkers on the front, kids on some estate corners, games on the school field.
  They stand, browse, queue, sit, walk a line or run about; they step out of a vehicle's way,
  run from gunfire and come back (four unit tests). Still wrong: a kick-about has no ball;
  leaning has no pose (they stand by the wall), and sitting is the car-seat fold at bench
  height (`render.rs` `stay_pose`, to be reconciled with the skinned characters); nobody has
  anything in their hands (no rod, pint, lead or dog); queues do not shuffle forward and
  nobody boards the bus; the football crowd stands on the grass in front of the stand, not on
  the terracing; the same people are there all day until the part of the day changes; nobody
  speaks. Fixed when: props in hands, a ball, a leaning pose, a queue that moves when the bus
  comes, and barks in the town's voice (`docs/STORY.md`).
- [ ] **M13 The bus is a green van.** `bus`. The 12 Circular (`core/src/bus.rs`) is the panel van
  in a green livery, sent round a loop of junctions made from a named sequence of roads (High
  Street, Staithe Bank, Coast Road, Beckfoot Road, Beck Lane), pulling up beside the shelter of
  each of its seven stops (a shelter, a cage on the road, a flag with the route and a queue,
  placed on the route by name) and standing seven seconds. `spawn bus`, `watch bus` and the
  snapshot's `bus_stop` follow it. Fixed when: it is a bus (a model with a destination blind),
  people get on and off, and the player can ride it (the story's first scene is a bus ride in).
- [x] **M14 The town on a road graph is the town.** Done (this pass): jobs and their boards are
  placed from named places, plots and points beside the roads (`roads/spots.rs`,
  `jobs::boards`, `build_job`); the bus runs a route of graph edges and stops at shelters it
  puts up; name plates, fingerposts and town signs stand at the graph's junctions; every tile
  has its queue at the bus stop, kids on the estates and walkers on the greens; traffic,
  pedestrians, the police and the respawn come from the graph; the bypass goes over Langrigg
  Road and the railway on bridges with embankments, abutments and a level for vehicles
  (`bypass-bridge`); council estates have rows of four, garage courts and back gardens cut to
  fit; landmark sites face their roads at any angle (the works have far stand-ins; the low landmarks pop in at 320 m among the houses' stand-ins); the lattice,
  `roads.txt`, the street numbering, `townplan.py` and `?roads=` are gone; every scenario was
  moved to places, streets and lanes. Still wrong, roughly by how much it shows:
  - [x] **Ground textures change on the 4 m lattice.** Done: a 4 m square whose corners lie on
    different ground is cut along the true line between them (`graph::mixed_ground`).
  - [x] **Junction corners are chamfered.** Done: kerbs curve round each corner with a radius by
    class (`Class::kerb_radius`, the edges cut back by it; `Edge::ma/mb` is the mouth where the
    give-way line goes); roundabouts have a line round the island, broken lines across the
    mouths and a chevron board facing each road in (`new-streets` `staithe-roundabout`). Still:
    AI traffic keeps one speed per class and does not signal or queue well.
  - [x] **The outskirts are finite.** Lanes are now generated to about 6 km out (`layout::lanes`),
    beyond which (and beyond the A-roads' ends at 4 km) there are still no roads: the network is
    built once at start-up, so truly endless lanes would want it streamed.
  - [x] **The estates are thinner than the real thing.** Done: 25 to 27 houses to the hectare on
    every council estate (19 to 22 before; test `estate_density` fails under 24): pairs across
    junction corners, loops 60 m apart, rows of four and six, plots laid short first and gardens
    let out after, tight loop bends eased locally. The closes (Garth Park, Ings Park, Nab Rise)
    are still 7 to 9 to the hectare, which is what most of `estate` `estate-from-the-air` shows.
  - [ ] **The pier** is still placed by `landmarks.txt` cells; it happens to stand off the
    Front (z = -520) as the network has it, but moving it in `network.txt` does not move it. The
    viaduct is done: Skelby Viaduct is a `viaduct` line in `network.txt` carrying Viaduct Road
    on arches over Skel Beck (the line north of the station is closed; scenario `viaduct`).
  - [x] **Paving in shade reads blue.** Done on WebGPU (`sky.rs`): the day's white balance is
    warmed along the daylight line (`wb`, `wb_g`), the darker parts keep less colour by day
    (`shade_sat`) and the flat fill is grey by day (`fill_grey`); sunlit colour is unchanged.
  - [x] **The bridge's embankments** take grass, not the crop of the field they rise from
    (`graph::ground_cover`). Still: a vehicle that leaves a deck sideways drops to the ground.
  - [x] **The distant town is black at night; low landmarks pop in at 320 m.** Done: lit
    windows, street lamps with their pools, the Front's illuminations and the power station's
    warning lights as specks on the far map after dark; boxes for the low landmarks where their
    tile is not loaded; stars and a moon (WebGPU, `stars.rs`). Still: no glow in the sky over
    the works (only their lamps), the specks are the same every night.
  - [x] **Town centre and terraces.** Shops in the centre have two or three floors of flats over
    them and walled yards behind (the bare paving inside the blocks is mostly yards now); one
    terraced street end in three is a corner shop; the market place is closed in by shops down
    one side as well as the back (the other side is where the traders' vans stand, which the
    `stall` job uses).
  - Superseded notes from before the switch: `new-aerial`, `new-streets`,
  `new-drive` (they run with `?roads=new`), `harness/out/roads/town.png`. Done: the graph, the
  authored network and the district generators with their tests and map picture; tiles built
  on it (graded ground, road surfaces and junctions, houses at any angle with oriented
  colliders, landmark sites, fields and hedges on no grid, far stand-ins, the page's map);
  traffic following lanes and turn paths and giving way, people on pavements. To do before it
  can be the default, roughly in order:
  - **Jobs and boards** (`jobs.rs`) still find their places and targets by block: boards stand
    at the lattice's coordinates and targets land in gardens. They need `Layout::places` and
    points on edges (`Net::lane`, `Net::route` for distances).
  - **The bypass bridge.** The graph has the grade separation at Langrigg Road (`bridge` in
    `network.txt`, four slip roads, two roundabouts) but `ground_y` has one height per point,
    so the two roads cross on the level without meeting. Needs a deck that vehicles on the
    bypass are held to (a level flag on `Car`, set on the approaches).
  - **Bus, signs, fingerposts, people of ordinary blocks** (`bus::route`, `signs::cell_signs`,
    `signs::street`, `fingerpost_arms`, `town_sign_at`, `crowd::spots` for non-landmark blocks)
    are off on the graph; `world::street_at` and the landmark crowds are on it.
  - **Landmark sites are square to the map**, not to their street, and the landmark builders'
    odd small parts (signs, some props) assume one of four rotations; sites pop in at 320 m
    (no far stand-in). The viaduct stands where the lattice had it and the line is draped on
    the ground either side; railway crossings are on the level.
  - **Ground textures change on the 4 m lattice**, so district and field edges are stepped
    from the air (`new-aerial` `terraces-from-straight-above`).
  - **Junction corners are chamfered**, not radiused; no markings on roundabouts beyond the
    give-way lines; AI traffic keeps one speed per class and does not signal or queue well.
  - **The outskirts are finite**: lanes are generated to about 1.5 km beyond the plan
    (`layout::lanes`) and the A-roads stop there. Beyond is open country with no roads.
  - The lattice-only scenarios (`landmarks`, `job-*`, `bus`, `people-places` ...) need their
    coordinates moved once the above is done, then `roads::on` can default to true and the
    lattice code (`world::road_ns/ew`, `town::frame_town`, `markings`, `sim` spawn code,
    `roads.txt`, `streets.txt` numbering) can go.
- [ ] **M11 The map files are edited as text.** A painter for `network.txt` (roads, districts,
  places over the heights) would make design faster than editing points and redrawing the
  picture.

## Story (`docs/STORY.md`, built with the story pipeline: `docs/STORY_PIPELINE.md`)

Each beat is a scene file in `story/scenes/` and is played by the scenario the pipeline makes from
it (`harness/scenarios/story-<scene>.hw`); `node harness/story.mjs <scene>` checks, builds, voices
and plays it, and `harness/out/story/status.md` is the state of all of them. A scene is done when
its scenario passes on WebGPU, its contact sheet has been looked at and reads as scenes, and the
author has signed off its lines (no `draft`) and recorded them.

Done:

- [x] **S1 The pipeline.** Story files (`story/`), checker with file:line errors, compiled in,
  voice scripts with stable take ids, a scenario per scene, the run, the status table; the
  director in the core (stages on the jobs machinery, people on marks, cut scenes, dialogue and
  choices, narration, takes and music, words on the HUD and in the wordbook, saves).
- [x] **S2 The vertical slice, beats 1 to 4**: `01-out` (release cut scene with the narrator's
  opening, the bus, a stop-and-search with a choice), `02-the-green` (the varder, Maureen, the
  hearth and the mare, the cob found through the game's `gry` job), `03-graft` (a day's work, pay
  docked, the offer cut scene, a choice), `04-the-old-man` (the first lesson cut scene, words over
  things, water for the kettle). Twelve words learned. All lines are drafts.

To do, in the order of `docs/STORY.md` section 10:

- [ ] **S3 The author's pass on the slice.** Revise every `draft` line in `story/scenes/01-04`,
  record `voice/scripts/01-out.txt` .. `04-the-old-man.txt` (as `voice/takes/<take>.opus`: the
  pipeline takes `.wav .ogg .opus .mp3 .m4a .flac`). Decided 2026-11-23: the narrator is Abraham,
  old, years on (01 opens with him); the lieutenant is Garbo, Steve Garbit (`garbo`); music for
  01, 08, 10, 12 (`story/music.txt`). Fixed when: no scene of the slice says `draft` and
  status.md shows every take recorded.
- [ ] **S4 The Lav wordbook in `story/words.txt`.** Only the words `docs/STORY.md` names are
  there (source `docs`). Fixed when: every word is checked against the wordbook (`source lav`),
  with its variants, and the rest of the 279 are in.
- [ ] **S5 Places the story stands in for.** The prison gate (`HMP North Sands`, only on the road
  network; the lattice uses Skelby Power Station) and later the docks warehouse and the hidden
  camp (also only on the network). Beats 8-12 add three on a `fallback`: the phone box
  (`Telephone Box, Post Office Corner`, standing in front of Skelby Post Office; `08-the-ordeal`),
  Maureen's house on the Garth, the first of the safe houses (`Maureen's House, Whinney Garth`, in
  front of The Green; `11-the-road-back`), and the end of the moor lane down to Raven Gill (`Raven
  Gill Lane End`, at Raven Howe Mast, 700 m short of the camp; `12-home`). Fixed when: `needed
  places` in status.md is empty for the town that is the default; then re-check `story-01-out`
  shots 01-04 and the shots of those three scenes at those places.
- [ ] **S6 Props for scenes.** A kettle and brazier at Abraham's plot, a Gazette front page
  blowing over The Green (beat 2), a carrier bag for the release. Today the words float over
  empty marks (`story-04-the-old-man`). Fixed when: `prop` takes these kinds and the lesson's
  shots show them.
- [x] **S7 Performance.** Face rig (eyes, lids, brows, jaw, mouth corners) and finger bones in
  every skinned file; heads and eyes turn to the speaker, blinks, breath and weight shift,
  expressions (`face <e>`), speech from a take's loudness or the line's syllables, gestures and
  hand poses for everyone including Ladjo, seats on a step, a bale, a bench; the named cast on
  their own models (`core/src/face.rs`, `core/src/gesture.rs`, scenario `faces`). Still open:
  S7b-S7e.
- [ ] **S7b Lean.** `pose lean` still stands upright (no wall or gate to lean on); `gesture gate`
  leans on nothing. Fixed when: a lean shot reads against a wall in `faces`.
- [ ] **S7c Props in hands.** The mug, the cigarette (`gesture tab`), the reins in a scene are hand
  shapes round nothing. Fixed when: `faces` shots `gesture-tab`, `hand-mug` hold the thing.
- [ ] **S7d Faces close up** (`faces` shots 01-112; before and after sheets, not
  committed, in `harness/out/before-faces/` and `harness/out/after-faces/`: `neutrals.png` in
  each, `after-faces/before_after_neutrals.png` side by side). Done: one
  head sculpt for everyone, Ladjo included (`person_kit.head_mass` / `head_detail` / `head_post`,
  `HEADS`; `assets/PEOPLE.md`): the big forms are now a smooth union of ellipsoids (`Implicit`)
  instead of a Laplace-smoothed voxel blob, which had worn every jaw, chin and cheek away and left
  all faces long, narrow, hollow-cheeked and alike. Faces are now a believable width at the
  cheekbones, cheeks and jaw angles, with a floor under the jaw, shallower sockets, a shorter-
  projecting nose (tip lift, bridge, hump per face), lips with volume, slightly wider-opening lids;
  every character has their own proportions (Abraham long-faced and weathered with loose jowls,
  Sophi young with her father's cheekbones, Maureen round and soft, the lieutenant square with a
  broken nose, Mallone the only gaunt face, the constable round and ruddy, Ladjo lean, strong-jawed,
  a knock in the nose). Skin tones spread from fair-pink to sallow, ruddy, weathered, olive, brown
  and dark, all darker than the one pink that burnt out white in the sun, with blotchy colour and
  `weather=` on the outdoor faces. Abraham's chin no longer tears on a wide mouth. Still wrong:
  the WebGPU sun still lifts the fair faces very light in full sun and in the story's backlit close-ups
  (`story-04-the-old-man` 07): an exposure / skin shading question for the client, as skin has no
  subsurface; the change in shape is smaller in game than in the Blender previews, and the faces
  still read a little long at the camera's 0.6 m `close` distance; hair is still painted or a cap-like shell (Mallone's and the
  lieutenant's hair, Sophi's helmet of hair, Abraham's white brows as flat paint); necks are still
  longish below the jaw on the slimmer people; ears are plain shapes; the mouth is a slit with a
  dark cavity (S7e). Mallone was kept gaunt for "Skin and Bone"; the author has since made him heavy-set (S18). Fixed
  when: each reads as the person `docs/STORY.md` describes at `close` framing.
- [ ] **S7e Lip shapes.** The mouth follows a take's loudness only, not its sounds (no visemes).
- [x] **S8 Beat 5 "Crossing over"** (`story/scenes/05-crossing-over.txt`, scenario
  `story-05-crossing-over`): the trap set alight on The Green (`burn`), the cut scene by it, a
  real street fight with two of Mallone's lads (`fight lad-one:brawler lad-two:coward`), Maureen,
  the first chase by his motors (`chase 2 safe`) up to Pigeon Bank. Words koramengro, pogger,
  trash. Draft lines. Still wanted: a burnt trap that looks burnt (today it sheds a wheel under the
  flames), the cob on the main road as the other way it can go.
- [ ] **S9 Beat 6 "Tests, allies, enemies"**: two of five done, draft lines: `06-market-day`
  (Sophi drives him in her van, `passenger`, lines over the ride; the `stall` job; words bickin,
  kin, dadus) and `06-the-horse-fair` (his mare in a dealer's shafts, a fair fight for her,
  `bout dealer big ring`, driven home; word grasni). Still to write: the coursing meet, the wagon
  past the police line, the Gazette reporter. (`06-*.txt`, one file per mission: the market with
  Sophi, the horse fair, the coursing meet, the wagon past the police line, the Gazette
  reporter; scenarios `story-06-*`). Needs: Sophi driving (an NPC driver for the player's
  vehicle), standing that changes what the estate does, the Puro's second story (section 9: the
  author and Romani reviewers on the words). Uses the `stall`, `fair`, coursing and `lift` jobs.
- [ ] **S10 Beat 7 "The approach"** (`07-the-approach.txt`, `story-07-the-approach`): written,
  draft lines. Abraham at the wagon step, the trap over the moor to Raven Howe, two patrin read
  (labels over marks), the trap down into Raven Gill, Abraham already at the fire, why the place
  is kept quiet (the stopping places, 1994). Words grigatem, patrin, tem, atch (chikni heard).
  Still needs: patrin props and their reading (S6), a road tune for the drive (the author's), the
  scene moved onto the built places `The Moor Lane` and `The Camp, Raven Gill` (scenario `moor-camp`).
- [ ] **S11 Beat 8 "The ordeal"** (`08-the-ordeal.txt`, `story-08-the-ordeal`): written, draft
  lines. Brenda at Sophi's pitch, the search (bus station, the Ship Launch), the phone box at
  night, the call as one shot through the glass (`Gigatronic Message`), Abraham with nothing to
  say, old Abraham's narration over it. Word rarti. Still needs: the scene moved onto the built `The Phone Box, Kiln Garth` (scenario `phone-box`;
  its glass is painted, so a real through-the-glass shot needs `assets/props.py`), Mallone heard
  and not seen (S25).
- [ ] **S12 Beat 9 "The exchange"** (`09-the-exchange.txt`, `story-09-the-exchange`): written,
  draft lines: the walk down to the staithe and in at bay B, Garbo, Mallone in person, "kek", Sophi
  let go, the lads grab him and one drops the store room's key, Sophi gets it into his coat
  (decided: a key), the door. Word kek. Still needs: Mallone's model heavy-set (S18), a walk that
  fails only on turning back (S19), the key as `stealth give key` (S20).
- [ ] **S13 Beat 10 "The warehouse"** (`10-the-warehouse.txt`, `story-10-the-warehouse`): written,
  draft lines: the store room in the dark, the key, across the floor in `go` stages, a fight with
  the lad at the bay, Mallone's van out over Beckfoot Bridge (`Darkest Night`). Words wooder,
  praster. Still needs: the real stealth set piece in a scene (S20).
- [ ] **S14 Beat 11 "The road back"** (`11-the-road-back.txt`, `11-the-viaduct.txt`; scenarios
  `story-11-*`): written, draft lines: Mallone's tip-off, his motors to the Garth, Maureen's door
  (Sophi has the horses), past the police on Garth Road through the ginnels, a car to the viaduct;
  Garbo walks off, the fight with Mallone (`fight mallone:big`), "kek", he walks away. Word jal
  avree. Still needs: police and gang after him together (S21), doors by standing (S22), the
  viaduct set piece (S23); the scenes moved onto the built `Skelby Viaduct` (a road deck, scenario
  `viaduct`; the draft stages the fight under the arches because it predates the deck) and
  `Maureen's door`, `Number 14 Garth Road`, `Number 31 Garth Road` (scenario `safe-houses`). Mallone's epilogue went to `12-the-papers` (after the credits begin).
- [ ] **S15 Beat 12 "Home"** (`12-home.txt`, `12-the-papers.txt`; scenarios `story-12-*`):
  written, draft lines: Sophi waiting at the lane end with the trap, the drive in past the patrin
  on the gatepost (`Only Your Self To Blame`), Abraham's greeting in Romanes and Ladjo's answer,
  old Abraham's close; then the epilogue over the Gazette's front pages (S24). Words stiggerus,
  chavo, divvus, av-akai, misto, atchava, rashai, luller. Still needs: every HUD word with a
  Romanes entry and a switch that puts the whole HUD in Romanes for the last drive (today only the
  stage's own objective is written in known words), free roam from the camp after the end.
- [ ] **S16 Prejudice as mechanics** (`docs/STORY.md` 6.5): a shop that will not serve him, the
  guard who follows him, boards that will not hire him. The slice has the docked pay (narrated,
  `03-graft`) and the stop-and-search (`01-out`) as scripted moments only.
- [ ] **S17 Staging notes from the slice's contact sheets** (`harness/out/story/*.png`). The
  offer's two-shot (`story-03-graft` shot 08) looks past the van's roof at a small man; the
  burning trap of `story-05-crossing-over` (04-05) has boxy orange flames and keeps its paint, and
  its chase shot (15) shows no motor (they set off 45 m or more away); in
  `story-06-the-horse-fair` the after cut's dealer shots (15, 16) have an onlooker's back in
  front of them and the drive home (20) is shot over the stall tent's roof; the
  release's first shot (`story-01-out` shot 01) has a fence, not a prison wall, because the
  lattice town has no gate (S5); the lesson's wide (`story-04-the-old-man` shot 04) has a pale
  shed filling its right edge; shots never cut while a line plays, so a long line holds one
  framing. Fixed when: each reads as a scene on its own sheet.

Beats 7-12 are staged with what the story system has today; what they need from it (each scene
file says which of these it stands in for):

- [ ] **S18 Mallone heavy-set** (decided 2026-11-23; `docs/STORY.md` section 3, `story/cast.txt`).
  The `mallone` model is the gaunt one (S7d); "Skin and Bone" is now ironic. For the character
  models' rework, not the story. Fixed when: `faces` and the `story-09-the-exchange` shots on
  Mallone show a big, heavy, soft-handed man, and `story-11-the-viaduct` his fight.
- [ ] **S19 A walk with no fail state but turning back** (beat 9). Today two `go` stages; nothing
  happens if he turns round, and he can walk in armed. Fixed when: a stage (say `walk <mark>
  unarmed`) holds his hands empty (no gun drawn, no weapon in hand), and walking more than ~40 m
  back the way he came ends the scene and restarts it at its first stage;
  `story-09-the-exchange` passes with a step that turns back and checks the restart.
- [ ] **S20 Captivity, the key and getting out as story stages** (beats 9-10). Today `09` ends with
  `item key 1` and `10` teleports him into an unlocked store room with the lads stood as actors.
  Wanted: a scene `start` that is `stealth captive` (door locked, the guards walking `ROUNDS` from
  the scene's cast or the gang's own lads); the `item <name> +1` effect calling `stealth give
  <name>` when the name is one of `stealth::ITEMS`; a verb `getout [vehicle|water]` done when
  `stealth.escape` is set (and back to the store room when caught and beaten). Fixed when:
  `story-10-the-warehouse` plays with guards on their rounds and its `getout` stage is done only
  by the van or the water, and the `escape` scenario still passes.
- [ ] **S21 The police and the gang after him together** (beat 11). `chase` brings Mallone's
  motors only; there is no effect that gives him heat, so `escape` means nothing in a scene that
  starts at none, and the police in `11-the-road-back` are a parked car and a constable. Fixed
  when: an effect `heat <n>` (the tip-off) and a `chase <cars> <mark> police` that keeps both
  after him (the gang cars backing off when the police are close, as `gang.rs` already does)
  make the chase shot of `story-11-the-road-back` show a panda and a gang motor.
- [ ] **S22 Neighbours' doors by standing** (beat 11, `docs/STORY.md` 4 and 6.5). Maureen opens
  whatever he did in act two. Fixed when: a stage can be passed over or changed by standing
  (`if standing estate >= <n>`, as `if <flag>` is now), there are two or three doors on the
  estates that open or stay shut by it, and a scenario plays both ways.
- [ ] **S23 The viaduct as a set piece** (`11-the-viaduct`). Today `fight mallone:big`, the
  street fight: anywhere on the road, Mallone taken out of the scene's hands when it starts (the
  `after` cut cannot put him back on a mark or frame him; it frames Ladjo stood over him), and
  over when he stays down. Wanted: a one-on-one on the viaduct's deck with the town below and the
  moor behind (the staging note in `docs/STORY.md` 8), Mallone's own way of fighting (heavy,
  slow, dangerous up close), no onlookers, a `fight` that hands its men back to the scene when it
  is done, and an ending where he is down and Ladjo chooses to walk (no knock-out count). Fixed
  when: the fight shots of `story-11-the-viaduct` show it on the deck and the `after` cut frames
  Mallone sat on the road on his own.
- [ ] **S24 Gazette front pages in cut scenes** (`12-the-papers`, and beat 2's page on the wind).
  Today the headlines are `title` cards over the camp. Fixed when: a timeline event (say `paper
  "<headline>" "<standfirst>" <secs>`) shows a Gazette front page in the paper's own masthead and
  type, full frame or turning in, and each of the four headline shots of `story-12-the-papers`
  shows one.
- [ ] **S25 Heard and not seen** (`08-the-ordeal`). Mallone is only a voice on the phone, but a
  cast member has to stand somewhere, so he is put in his own office at the warehouse. Fixed
  when: `cast <id> voice` (in the scene, no model, no mark) is allowed and `08-the-ordeal` uses
  it; the take still plays (phone-filtered would be better still).
