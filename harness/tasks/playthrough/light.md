# Playthrough: Light, materials and the WebGL client

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P33 WebGL: white octahedra float over the Savemore car park and the High Street; cars
  unpainted.** `gl-1/08-the-ordeal` 2:02-4:44 (`frames/t00282.jpg`, `t00122.jpg`); a pale one also on
  WebGPU by the market (`gpu-1/08-the-ordeal/ev/e000007.jpg`). Looks like a fallback mesh where a
  model failed. Likely `game/src/backend.rs`, `core/src/meshgen.rs` (a newly shipped model).
  Fixed when: none in `gl-1` 08.
  (Done. Not a model: the WebGL client draws no sprites, and `fx.rs` stood a plain diamond in for
  each one; a damaged engine's steam (white) and smoke (black) puffs were octahedra metres across
  over every car the traffic and the driver had knocked about. Smoke has no stand-in now (flames,
  embers, debris and drops keep theirs). Snapshot field `fx_stand_ins` counts the stand-ins
  showing; it stayed 0 through `fix-gl/08-the-ordeal`, with no octahedra in its frames; scenario
  `small-faults`. A test checks every texture and model the core draws has a source on WebGL
  (shipped PNG in `game/assets/` or a generator of its own, not the sky fallback). The pale one
  on WebGPU by the market is a job marker, as meant. No unpainted cars were found in either run.)
- [ ] **P34 WebGL: far tower blocks are see-through streaked ghosts over the sky.**
  `gl-1/02-the-green` 0:22 (`ev/e000228.jpg`), also 01 and 08. Likely `game/src/backend.rs` far
  stand-in material. Fixed when: the towers are solid on WebGL.
- [x] **P35 The prison gate is a flat black slab** (both clients). `gpu-1/01-out` 0:19
  (`ev/e000190.jpg`), `gl-1/01-out` (`ev/e000187.jpg`). Fixed when: the gate has a material.
  Done: HMP North Sands' gatehouse (`town/gatehouse.rs`, `prop_prisongate`): stone arch, dark green studded gates with a wicket, lit at night; `prison-gate` scenario.
- [x] **P36 Night: too dark to see him, windows blown white, faces blown out.** `08-the-ordeal`
  3:27-3:44 black but one lamp (`ev/e002073.jpg`); `09-the-exchange` first minute (`frames/t00004.jpg`);
  shop windows flat white at night (`08` 4:16); his face white then black under a passing light at
  the warehouse (`09` 8:02, `frames/t00482.jpg`). The warehouse floor at 1:30 am lit evenly like
  day, nowhere to keep out of the light (`10` 0:44, `frames/t00050.jpg`). Likely
  `webgpu/src/sky.rs`, `lights.rs`, `mats.rs`, `core/src/docks.rs` lights. Fixed when: he can be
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
