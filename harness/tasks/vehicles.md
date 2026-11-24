# Vehicles

- [x] **V1 Starter car is boxed in.** (kerb ahead of the spawn kept clear; `smoke` passes. The world still holds ~260 cars.)
  Original note: `smoke` fails `expect car_kmh > 15`: driving straight from the
  spawn hits a parked van after about 27 m. Also the world holds about 260 cars at start, which is
  far more than is ever visible. Fixed when: `smoke` passes and the car count is sane (under ~120)
  without streets looking empty.
- [x] **V0 Terraced streets lined with parked cars.** (`core/src/sim/parking.rs`: kerb spots
  worked out from the road graph by cell, made real cars within 150 m of the player and taken
  away past 185 m, asleep until touched: no AI, no physics, no pairs in `collide_cars`, posed once;
  enterable and stealable; a cold burnt-out wreck on about one terraced street in four. Terraces
  nose to tail both sides, two wheels up on the flags; estates few; the centre some; main roads
  fewer. Traffic steers off them. The tiles no longer carry kerb cars.) Scenario `parked`.
  Still to do: people on a terrace's pavement squeeze past the cars (they are pushed round them,
  `humans_vs_cars`, not routed); a car pulled off the kerb leaves its place empty until the cell is
  loaded again; cars pop in at 150 m (no fade); wrecks are ordinary kinds burnt (no stripped
  wheels on bricks); parked cars never have a driver come back for them.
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
