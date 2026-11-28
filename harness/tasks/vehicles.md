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

## Scramblers (`core/src/scramblers.rs`, `sim/moto.rs`, `render/motos.rs`, `assets/moto.py`)

- [x] **MX2 The lads in their own clothes, gold and all.** Dazza, Little Kev and Shaun have models
  of their own (`person_dazza`, `person_kev`, `person_shaun`, `look::CastId`): a curb chain over
  an open tracksuit top, sovereigns, an ID bracelet and a sleeper; a shell suit too big with a
  thin chain; a belcher chain over a white T-shirt and a big watch (assets/PEOPLE.md "Gold").
  Scenario `scramblers`.
- [x] **MX1 A motocross bike, rare to find, and the lads on the recs.** A two-stroke scrambler
  (`car_moto`, `CarKind::Moto`) left at five spots, ridden fast and light, barely slowed by grass
  (cars now bog down off the road), leaning into turns, wheelies (Shift), thrown off by a hard
  knock; lads doing laps on Carr Lane, Langrigg and Howe Bank Recs by day, heckling, coming for
  him when knocked off. Scenarios `scramblers`, `moto-ride`.
  Still wrong: no open-face helmets (left off: lads on a rec in the late nineties mostly rode
  without; the caps stay on); a rider stopped keeps both feet on the pegs (no foot down); the bike has no suspension travel
  and its pegs and bars sink a little into the ground when it lies down; a car on soft ground is
  slowed by `moto::soft_car` only when the player drives it (the police in a chase across a rec
  are not); a rider's bike that burns blows up as a car does.
- [x] **FV1 The farms' vehicles are vehicles.** The tractor, trailer, quad and pickup drawn in
  every farmyard as scenery (boxes with colliders, `town/farm.rs`) are real vehicles with models
  of their own (`car_tractor`, `car_quad`, `car_pickup`, `car_trailer`; `CarKind::Tractor`,
  `Quad`, `Pickup`, `Trailer`), put in each yard where the farm's plan had them drawn
  (`farmyard.rs`), the same each visit and gone once taken; F gets him up on the tractor and
  astride the quad; the tractor tows the trailer. `harness/docs/farm.md`, scenario
  `farm-vehicles`.
  Still wrong: nobody is at the farm (the farmer who "sees" a theft by day is not there to be
  seen, and the collie is still a drawn dog); he climbs onto the tractor and the quad with the
  trap's climb (no leg swung over the quad's seat); the quad does not tip and neither it nor the
  pickup tows; a towed trailer is not stopped by a wall (it slides round it) and the tractor does
  not feel its weight; the trailer's bales cannot be taken off; the police and the traffic never
  drive any of the four.
