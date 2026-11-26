# Visual, sweep 1: Vehicles and HUD

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

- [x] **V41 Wrecks are featureless black silhouettes.** A wrecked kerb car is solid black: no
  panels, glass holes, rust or burnt paint, so it reads as a missing material (Milbank Street,
  Staithe Bank). Repro: scenario `parked` `12-wreck-close`. Likely `core/src/render.rs` (the
  wreck's tint) and `webgpu/src/mats.rs` (a burnt finish: rust, grey primer, scorched edges, high
  roughness). Fixed when: the wreck shows its body lines and a burnt finish in that shot. Size S.
  Priority Med. Done: a generated burnt finish at the end of the slots, `T_BURNT`
  (`core/src/tex/decals.rs` `burnt_tile`: soot near black, rust from dark brown to orange in
  patches and runs, the paint burnt back to grey primer and zinc in places with scorched brown
  round it, a roughness of its own per texel). The client's `Mat::Burnt` (`webgpu/src/mats.rs`)
  was the car's atlas times near black; it is now that finish on the model's own unwrap, over the
  model's own normal map and occlusion, so the panels, arches, lamp holes and door shuts read
  (no glass, no lamps, on its rims as before). And one kerb wreck in three, picked by where it
  stands (`parking::KerbSpot::bricks`, `Car::bricks`), has had its wheels taken too: it stands
  at its height on stacks of house bricks laid crosswise under each hub (`render/cars.rs`
  `brick_stacks`); shoved off them it is down on its sills. `kerb_wheels_stand_on_what_is_under_them`
  lets a car on bricks stand at its own height.
- [x] **V48 The speedometer reads km/h.** Done: the HUD's speedo shows mph (`hud_json` `mph`,
  `app::MPH`; `index.html` `#spd`), the page gives job and marker distances in yards and miles
  (`fmtDist`), and the snapshot keeps `car_kmh` for the scenarios with a new `car_mph` beside it.
  The fingerposts were already in miles and the limit roundels read 30 (mph); there is no
  speeding or speed-camera logic. The sim stays in metres and m/s. A 1998 British car's speedo is in mph. Repro: scenario
  `driving` `01-chase-cam` ("158 km/h"). `executor-wasm/main.js` (`h.kmh`), `index.html` `#spd`;
  the snapshot can keep `car_kmh`. Fixed when: the HUD shows mph. Size S. Priority Med.
