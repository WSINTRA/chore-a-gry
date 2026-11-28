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
  Rough edges put right (2026-11-28):
  - [x] the police after him across a rec were not slowed by the grass: they now bog down in it
    exactly as the same car does with him in it (`sim/cars.rs`, `Car::soft`). A panda flat out on
    grass 41.2 m/s before, 22.4 now (its road pace 41.2 either way); a carrier 34.9, now 19.2. The
    traffic and the police not after him are not asked what they are on, as before. `dev
    copgrass 0` is the old way, to compare in play. Tests
    `the_police_after_him_bog_down_in_the_grass_as_he_does`, and
    `what_he_drives_is_as_fast_as_it_was_on_the_road_and_on_grass` pins what he drives himself
    (every kind, road and grass: the same to the centimetre a second before and after; the
    bike's `handling_numbers` likewise).
  - [x] a bike that burns out blew up as a car does: its small tank goes up instead
    (`moto::BLAST`: 3.5 m and 45 at its middle against a car's 9 m and 140; on it when it goes he
    is hurt 60 and put off it, where a car's kills). Test `a_bike_burning_out_is_a_small_blast`.
  - [x] a rider stopped kept both feet on the pegs: he puts his left foot down stopped and the
    inside one turning tight at walking pace (`render/motos.rs`, `dab`): it was so already, the
    note was stale.
  - [x] its pegs and bars in the ground when it lies down: measured from the model, the lift it
    had (0.26 m) left 2 mm of it under flat ground on either side; the lift is now worked out
    from the model for each side (`render/motos.rs` `down_lift`: 0.262 m) and the test
    `a_bike_down_on_its_side_rests_on_the_ground` holds its lowest point on the ground. If it
    still looks sunk in play it is on a slope or broken ground (the bike lies on the plane under
    its middle), not looked into.
  Still wrong: no open-face helmets (left off on purpose: lads on a rec in the late nineties
  mostly rode without; the caps stay on); the bike has no suspension travel when ridden (only as
  he lands on it getting on): a change to how riding looks, left for a pass the author can
  judge in play; a 4x4 on grass keeps 53% of its road pace (17.4 of 32.9 m/s), not the 85% that
  `moto::soft_car` and `harness/docs/moto.md` say: the drag in the grass (`SOFT_DRAG`) holds it
  under its ceiling, as it does every car (measured by `soft_ground_numbers`; left as it is,
  cars slowing on grass being the author's to keep).
- [x] **FV1 The farms' vehicles are vehicles.** The tractor, trailer, quad and pickup drawn in
  every farmyard as scenery (boxes with colliders, `town/farm.rs`) are real vehicles with models
  of their own (`car_tractor`, `car_quad`, `car_pickup`, `car_trailer`; `CarKind::Tractor`,
  `Quad`, `Pickup`, `Trailer`), put in each yard where the farm's plan had them drawn
  (`farmyard.rs`), the same each visit and gone once taken; F gets him up on the tractor and
  astride the quad; the tractor tows the trailer. `harness/docs/farm.md`, scenario
  `farm-vehicles`.
  Rough edges put right (2026-11-28):
  - [x] a towed trailer was not stopped by a wall: when its bed would go into something solid
    (and was clear of it) it stops where it was and the tractor with it, put back where the last
    step left it, with a knock; backed off or driven away it is free again, and the handbrake
    still drops it (`farmyard.rs` `towing`, `trailer::fouls`). Test
    `a_wall_stops_a_towed_trailer_and_the_tractor_with_it`.
  - [x] the tractor did not feel the trailer's weight: what it gains or loses of its speed in a
    step is shared with the trailer (`trailer::WEIGHT`: 0.35 of the tractor's own empty, 0.8
    with its bales on). 0 to 9 m/s in 2.03 s alone, 2.75 s with an empty trailer, 3.67 s with a
    loaded one (2.03 s all three before); stopping off the throttle 6.2, 8.4 and 11.1 m (6.2
    before), on the brake 5.5, 7.4 and 9.9 m (5.5 before); flat out 10.48 m/s whatever it tows,
    as before. `farm weight 0` is the old way (weightless, through walls), to compare in play.
    Tests `a_tractor_feels_the_weight_of_its_trailer`; `towing_numbers` prints them.
  Still wrong: nobody is at the farm (the farmer who "sees" a theft by day is not there to be
  seen, and the collie is still a drawn dog): new people, for the author to cast; he climbs onto
  the tractor and the quad with the trap's climb (no leg swung over the quad's seat): an
  animation of its own, to be judged in play; the quad does not tip (on purpose, `sim/quad.rs`:
  a ragdoll for a turn of the bars on the machine meant for crossing fields) and neither it nor
  the pickup tows (neither model has a hitch); a trailer stopped by a wall stops the tractor
  dead rather than jack-knifing or shoving it, and other vehicles and people still do not stop
  it; the trailer's bales cannot be taken off; the police and the traffic never drive any of the
  four.
