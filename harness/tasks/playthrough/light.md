# Playthrough: Light, materials and the WebGL client

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P33 WebGL: white octahedra float over the Savemore car park and the High Street; cars
  unpainted.** `gl-1/08-the-ordeal` 2:02-4:44 (`frames/t00282.jpg`, `t00122.jpg`); a pale one also on
  WebGPU by the market (`gpu-1/08-the-ordeal/ev/e000007.jpg`). Looks like a fallback mesh where a
  model failed. Likely `game/src/backend.rs`, `map/src/meshgen.rs` (a newly shipped model).
  Fixed when: none in `gl-1` 08.
  (Done. Not a model: the WebGL client draws no sprites, and `fx.rs` stood a plain diamond in for
  each one; a damaged engine's steam (white) and smoke (black) puffs were octahedra metres across
  over every car the traffic and the driver had knocked about. Smoke has no stand-in now (flames,
  embers, debris and drops keep theirs). Snapshot field `fx_stand_ins` counts the stand-ins
  showing; it stayed 0 through `fix-gl/08-the-ordeal`, with no octahedra in its frames; scenario
  `small-faults`. A test checks every texture and model the core draws has a source on WebGL
  (shipped PNG in `game/assets/` or a generator of its own, not the sky fallback). The pale one
  on WebGPU by the market is a job marker, as meant. No unpainted cars were found in either run.)
- [x] **P34 WebGL: far tower blocks are see-through streaked ghosts over the sky.**
  `gl-1/02-the-green` 0:22 (`ev/e000228.jpg`), also 01 and 08. Likely `game/src/backend.rs` far
  stand-in material. Fixed when: the towers are solid on WebGL.
  **Moot.** The WebGL client was retired on 2026-11-25; WebGPU is the only client (closed in
  batch `gpu-2026-11-27`).
- [x] **P35 The prison gate is a flat black slab** (both clients). `gpu-1/01-out` 0:19
  (`ev/e000190.jpg`), `gl-1/01-out` (`ev/e000187.jpg`). Fixed when: the gate has a material.
  Done: HMP North Sands' gatehouse (`town/gatehouse.rs`, `prop_prisongate`): stone arch, dark green studded gates with a wicket, lit at night; `prison-gate` scenario.
- [x] **P36 Night: too dark to see him, windows blown white, faces blown out.** `08-the-ordeal`
  3:27-3:44 black but one lamp (`ev/e002073.jpg`); `09-the-exchange` first minute (`frames/t00004.jpg`);
  shop windows flat white at night (`08` 4:16); his face white then black under a passing light at
  the warehouse (`09` 8:02, `frames/t00482.jpg`). The warehouse floor at 1:30 am lit evenly like
  day, nowhere to keep out of the light (`10` 0:44, `frames/t00050.jpg`). Likely
  `webgpu/src/sky.rs`, `lights.rs`, `mats.rs`, `map/src/docks.rs` lights. Fixed when: he can be
  seen at night and the warehouse has dark lanes.
  **Done (the street at night; the warehouse's lanes are left to the stealth work).** Causes on
  WebGPU: emission ignores the exposure, so lit windows at 6x white and lamp-lit far windows at 20x
  were clipped white whatever the night; away from the lamps the only light was a 6 lux moon and a
  4.5% fill, black at the night exposure; a 6M lm headlamp and 1.4M lm lamp blew out anyone within
  a few metres; and the deep dusk (sun 6-12 degrees down) was exposed a stop darker than the night.
  Fix (`webgpu/src/sky.rs`, tuning only): `window_night` 6 -> 2.2, `lamp_night` 20 -> 10, `moon`
  6 -> 40 lux (and up until sunrise, filling the dawn), `ambient_night` 0.045 -> 0.15, `lamp_lm`
  1.4M -> 0.9M, `spill_lm` 220k -> 110k, `head_lm` 6M -> 2M, the eye fully open once the sun is 10
  degrees down. AgX was tried (`gfx agx 1`): it holds faces under lamps better but greys and
  flattens the whole day, so ACES stays the default. On WebGL (which had no night at all: one
  fixed morning) the hour now drives its one light (sun, then a cool moon), the fill, the painted
  dome's tint and the lit windows, and the core's lamps come on after dark (`game/src/lib.rs`
  `Lighting`). Proof: `out/sheets/tod-webgpu.jpg`, `tod-webgl.jpg` (before over after, hourly
  00-07 and 18-23 at the Green, High Street, the estate and the viaduct), `out/webgpu/night`,
  `headlamps`, `story-08-the-ordeal` (the phone box and Abraham's face, warm windows),
  `story-11-the-viaduct`; the cuts re-rendered with `cutscenes.mjs`: `08-the-ordeal.mp4`,
  `11-the-viaduct.mp4`, `11-the-road-back.mp4` (on the build machine, slot `fxlight`,
  `harness/out/cutscenes/`; a frame every 6 s in `out/sheets/cut-*.jpg`). Left: a lamp-material
  stand-in façade beside the High Street (`tod-sweep` highst, right edge) still glows pastel-white
  at night; the warehouse floor's even lighting is unchanged.
- [ ] **P37 Small model and texture faults.** Abraham's bowler floats over his head (`04` 0:47,
  `ev/e000473.jpg`); a dealer knocked down floats a metre above the grass (`06-the-horse-fair` 0:44,
  `frames/t00044.jpg`); speaking mouths gape in a wide O (Ladjo, the constable, Maureen, Garbo:
  `01-out/ev/e000313.jpg`); a red cube and blue slabs on High Street walls (`01` 2:08); the bus
  station parade repeats KEBAB KING and one graffiti (`01` 0:49); puddles with white rims (`06` 2:44);
  Raven Gill Lane a glowing lime ribbon (`07` 10:30). Fixed when: each is gone from its frame.
  (Done but the mouths, which go with the face work. The hat sits 1.5 cm lower (`person_kit.trilby`,
  re-baked; checked again 2026-11-25 after the 65-bone mouth rebake: `faces` 01-abraham-neutral and
  02-abraham-3q have it down on his head, the brim a finger over the brows); the ragdoll no longer starts with its feet in the ground, which flung a man knocked
  down into the air; the red cube and blue slabs were a parade's bins and yard doors built at its
  front floor and hung on the lower back wall, now on the ground (`Gen::parade_backs`); shop
  plots take the parade's fronts in order along their row (`row_shop`); WebGPU puddles have no
  roughness band at the shore (`ground.wesl`); tracks are mud and shingle (`T_BANK`). Scenario
  `small-faults`, before and after on both clients.)
  The mouths seen again in batch `gpu-2026-11-27`: `01-out` 0:30 (Ladjo), `02-the-green` 2:13
  (Maureen), `04-the-old-man` 0:37 and 2:16, `07-the-approach` 15:18 (Abraham), `09-the-horsebox`
  8:00 (the constable), `days-thu` 0:09 and 0:25.
- [x] **P74 Dusk is darker than the night: 20:30 is day, 21:00 to 21:45 near black.** Scenario
  `dusk-check` (inline, 2026-11-27 on main `0cf9068`: `tp -115 340; photo -115 1.7 340 -60 3 260;
  time 20.5 ... 23`, `out/webgpu/dusk-check`) and `newbuild` shot 11 (`newbuild-dusk`, 21:18, all
  but black): at 20:30 a pale full daylight, at 21:00 the stars out and the ground near black, at
  21:18 darker still (sky and ground) than at 22:00 and 23:00, which have a blue sky and lit
  ground. With the clock now running (2 real minutes a game hour) the player watches it go from
  day to black in a minute and then lighten again. On the Green at 21:18 and 21:36 the same.
  Likely `webgpu/src/sky.rs` (the sun's and the night's light and the exposure crossing over at
  dusk; the summer dusk in the North East should be long, light until after 22:00). Fixed when:
  shots every quarter hour from 20:00 to 23:00 get darker monotonically and 21:00 still has
  dusk light.
  (Done 2026-11-28, `webgpu/src/sky.rs`. Measured with the new `harness/gpu/daylight.mjs` (the
  mean brightness of a shot every quarter hour, 0 to 255, three fixed views): at this task's
  camera 20:30 130, 20:45 92, 21:00 27, 21:15 12, 21:30 15, then 20.5 all night; the same dip at
  dawn (04:45 12 against 20.6 at 04:00). Three causes: the sun's light, which also lights the
  sky, was cut to nothing between the horizon and 7 degrees down, so the twilight left the sky
  in half an hour; the moon was a fixed 40 lux while the exposure was still one to two stops
  short of open, so at dusk it gave a third of the light it gives at night; and through sunset
  the exposure opened faster than the light fell (20:00 122, 20:30 130). Now the sun lights the
  air until it is 6 degrees down and fades out by 14 (the atmosphere makes the twilight), the
  moon is given as it looks after exposure and is full by 6 degrees down, the exposure
  (`sky::exposure`) opens a little later through sunset and is fully open by 7.5 degrees down,
  and the stars come out as the twilight goes (4 to 9 degrees down), not at sunset. After, the
  same camera: 20:30 123, 20:45 96, 21:00 68, 21:15 28, 21:30 25, 21:45 21, then 20.5; dawn
  04:15 22, 04:30 29, 04:45 52, 05:00 98, 05:15 117. 19:00 to 19:45 and 22:00 to 04:00 are as
  they were to within 0.3. `node gpu/daylight.mjs --check` passes on all three views (it fails
  on a dip and rise in either direction and when 21:00 is no lighter than the night). Left: the
  twilight is the atmosphere's own, so most of it is gone by 21:30; a dusk that is light until
  after 22:00 would need the sun held up under the horizon, which was not asked for here.)
- [ ] **P75 Faces unreadable in the night talks; the drive home at 05:00 is black.** Batch
  `gpu-2026-11-27`: `09-the-horsebox` 5:52-6:15, 6:45 and 7:52 (`ev/e003528.jpg`,
  `frames/t00472.jpg`) Sophi's close-ups are near black while the van behind her is lit;
  `11-the-viaduct` 0:32-0:36, 0:54, 1:28-1:32 (`ev/e000885.jpg`) Ladjo's face black, his ear and
  the parapet orange; `11-the-road-back` 3:50-4:36 Maureen's shots dark blue night, her face near
  black (`ev/e002492.jpg`) while Ladjo's reverse has a warm key light and a golden green behind
  him (`ev/e002469.jpg`) at 02:00; `08-the-ordeal` 3:24-3:40 (`frames/t00214.jpg`) a black
  silhouette on an unlit pavement through the "dark" narration; `12-home` 0:40-2:54
  (`frames/t00080.jpg`, `t00150.jpg`) the trap drive over the moor at 05:00 with a pink dawn sky
  is near black for two minutes, only the marker to see, and 0:11-0:34 (`ev/e000117.jpg`) Sophi
  and Ladjo are silhouettes against the dawn. Likely the cut's fill light on faces at night
  (`webgpu/src/sky.rs`, the talk light) and the dawn's ground light. Fixed when: every speaker's
  face reads in these frames, both sides of a talk are lit alike, and the 05:00 drive shows the
  lane and the trap.
- [ ] **P76 One street lamp blows a roundabout island to daylight yellow.** Batch
  `gpu-2026-11-27`: `09-the-horsebox` 2:18-2:20 (`frames/t00140.jpg`, 23:30), `10-the-warehouse`
  1:26-1:30, `09-the-exchange` 6:08-6:12 and 6:40-6:48 (`frames/t00400.jpg`, 23:00): the island's
  grass and the floodlit staithe pavement glow like day under a starry sky. Likely the lamps'
  light range or the grass's response to a point light (`webgpu/src/mats.rs`, `sky.rs`). Fixed
  when: the island is lit like the roads round it. Also low: `12-the-papers` 0:42-0:56,
  1:50-2:04 (`ev/e000476.jpg`, `ev/e001190.jpg`) washed out near white behind Abraham, the
  subtitle hard to read.
