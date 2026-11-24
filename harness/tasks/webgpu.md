# WebGPU (the Bevy client, `webgpu/`; run everything here with `--client webgpu`)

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
   - [x] Cars at the harbour's edge (author's screenshot: a hatch hung at 45 degrees on the
     coping at the Coble Landing, half over the water): the walls had no collider, so a car drove
     over the edge onto the basin's floor under the water, and on the edge itself the body took
     its tilt from ground sampled 1.5 m either side, one of them 2.4 m down the step. Now the
     coping (`graph::quay_walls`, 0.2 m proud) is solid to wheels on every walled stretch, the
     docks' yard's unwalled slant (120,-962 to 150,-977) has its wall, coping and bollards, and a
     vehicle's normal treats a step as a step (`world::normal_of`). Off the end of the Fish Quay
     at the mouth a car still runs down the beach into the sea, as anywhere on the coast. Snapshot
     `car_y car_tilt car_wet`; scenario `quay-edge`. Not done: a car that goes into the water
     (falling, sinking, bailing out): it needs a height of its own on `sim::Car`.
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
