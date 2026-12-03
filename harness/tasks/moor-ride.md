# The ride to the camp

The author, after playing scene 07: "For the long drive the biggest challenge was the horse
being slow and some bugs in the moor road. Make it faster, include the skip button if already
completed, add some more scenery." And: speed bumps on some streets, as the council estates had
them in the nineties. Scenarios `moor-ride`, `ride-on`, `humps`; the steered ride is
`core/src/ride_on/moor_ride_tests.rs` (`RIDE_TRACE=1` prints it every 50 m). The author judges the
feel in the game.

The way: The Green, by the shortest roads to Viaduct Road, up Raven Howe Road to the gate below
the mast (2584 m), then Raven Gill Lane down to the camp (750 m).

- [x] MR1 Viaduct Road at Hagg Beck: the hill stood over the north pavement and half the
  eastbound lane at the small bridge, and the trap popped 8 to 11 cm going home (M19's "ground
  over carriageway"). A span's road now cuts the land over it (`map/src/roads/ground.rs`,
  `graded_as`). Shots `moor-look/01..04` before, `moor-look2/04-bridge-after` after;
  `wheels_stand_on_the_roads_as_they_are_drawn` lists no such place now.
- [x] MR2 Sheets of beck water stood in the air down the bank beside Raven Howe Road (P73): the
  beck's level reached twice its bank's width (`beck_at`, `water_level`). Shots
  `moor-look2/01-beck-hill-a` before, `moor-look5/01-beck-hill-a`, `02-beck-junction` after.
- [x] MR3 Bands of lawn in stripes with the heather beside the moor roads where they stand over
  the land (`map/src/town/graph/terrain.rs`): the heather comes up to the verge.
- [x] MR4 The cob's canter (`core/src/sim/cars.rs`, `WIND`; rule `wind`, `?wind=0`,
  `harness/docs/blend.md`): 11.2 m/s for 20 s and 10 s to get his wind back (was 9.7 m/s for 9 s
  and 16 s), the player's own trap only; walk and trot as they were; the HUD's breath bar is the
  cob's wind. The whole ride with Shift held: 364 s (was 470 s; at a trot 595 s); the lane 80 s.
- [x] MR5 "Ride on" (`core/src/ride_on.rs`, `harness/docs/animals.md`): a journey made before
  is not driven again. Pulled up on the way with Space held 1.5 s: a dip to black, the clock
  moved on, the trap at the other end. Offered once the story has had him at the camp, never
  with trouble after him. Scenario `ride-on`.
- [x] MR6 Things by the wayside, a new kind of place (`map/src/town/places/wayside.rs`; twelve
  `place wayside` lines in `network.txt`): seat, milestone, bield, trough, snow poles, standing
  stone, peat stacks, cairn, butts, fold, barn. Shots `moor-ride/*`, `wayside/*`.
- [x] MR7 Speed humps (`map/src/roads/humps.rs`, drawn by `map/src/town/graph/humps.rs`; a
  `humps "<street>" [cushions]` line a street): round-top, 3.7 m long and 9 cm high, on Beck
  Drive, Forge Road and Gorse Avenue; pairs of cushions on Crag Road and Bilsdale Way; white
  triangles on each ramp and a warning triangle where the street is come into. Feet and tyres
  stand on them as drawn; the traffic takes them at 15 mph (`humps::SPEED`). Scenario `humps`.

Open, for the author or a later pass:

- [ ] MR8 Raven Howe Road climbs 60 m in 230 m (about 1 in 4): the trap goes up it, but it is
  steeper than a road would be, and traffic behind nudges the trap on it. Easing it means
  re-drawing the road in `network.txt` (a longer line across the bank).
- [ ] MR9 The telephone poles on Raven Howe Road stand 1.2 m off a narrow carriageway: nothing
  knocked in the steered ride, but a wide swing could find one.
- [ ] MR10 Scene 12 ("Home") offers "ride on" for its 05:00 drive down the lane: he has made the
  journey by then. If the author would rather that drive were always made, add the scene's
  flag to what `RideOn` refuses (`ride_on.rs`, `at_peace`).
- [ ] MR11 "Ride on" knows one journey (The Green and the camp). Another is another `Way` in
  `ride_on.rs`.
- [ ] MR12 A hump lifts and tips a vehicle through the kerbs' lift (`sim::parking::kerb_lift`):
  it rides up and over, with no thump in the springs or sound. A jolt and a clunk at speed
  would be the next step, for the author to say.
- [ ] MR13 `animq --batch vehicles`: `ride-along` scores 80 with the humps in the data and 91
  with the five `humps` lines taken out (the same code; car 85 and trap 88 either way; main
  alone 91). The run is a different ride (521 frames against 469: `traffic trap 2` near The
  Green meets a different trap once Beck Drive's traffic slows and its parked cars move); the
  checks that fell are his pose and turn getting up and down (`intersect_max_cm` 0 to 4.5,
  `root_turn_peak_dps` 773 to 1124). Not looked into further: whether the trap met stands on
  or by a hump when he gets up, or it is only a harder place to board. Run it with
  `--frames` and look at where the trap is.
