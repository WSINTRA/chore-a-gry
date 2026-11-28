# The farms' vehicles: tractor, quad, pickup, trailer

`core/src/farmyard.rs` (the vehicles in the yards, taking them, towing), `core/src/sim/tractor.rs`,
`sim/quad.rs`, `sim/pickup.rs`, `sim/trailer.rs` (how each goes), `core/src/render/farmgfx.rs`
(their own parts, and whoever is on the tractor or the quad), `map/src/town/farm.rs` `kit` (where
each stands in a farm's yard), `assets/tractor.py`, `assets/quad.py`, `assets/trailer.py` and
`assets/cars.py kind=pickup` (the models, `assets/CARS.md`). Part of the harness's reference:
`harness/README.md`. Scenario `farm-vehicles`.

## Commands

| Command | Meaning |
| --- | --- |
| `farm by <tractor\|trailer\|quad\|pickup> [k]` | him stood where he gets on or into the `k`th nearest (0) farm vehicle of that kind with nobody on it, facing it (a trailer: beside its drawbar). Stand him at a farm first (`place farm "High Rigg Farm"`) |
| `farm here <kind>` | one 5 m in front of him, side on |
| `farm ride <tractor\|quad\|pickup>` | one under him, facing his way, and him on or in it at once |
| `farm hitch` | the nearest trailer put on the tractor he is on at once, in line behind it |
| `farm drop` | the trailer dropped where it is |

`spawn tractor|quad|pickup` (`game.md`) also puts one in front of him.

## Snapshot fields

`farm` (the farm within 300 m, `""` none), `farm_dist` (metres to the nearest farm's middle),
`farm_kit` (that farm's vehicles stood in its yard, not yet taken: four, or five at a sheep farm
with its stock trailer), `farm_tractors`, `farm_quads`, `farm_pickups`, `farm_trailers` (vehicles
of each kind within 250 m, whoever's), `farm_taken` (farm vehicles he has taken since the start:
gone for good), `farm_thefts` (of those, the ones the farmer saw go: by day), `farm_on` (the farm
vehicle he is on or in: `tractor`, `quad`, `pickup`, `""`), `farm_mph` (its speed), `tow` (a
trailer is on the tractor), `tow_bend` (degrees the trailer is turned from the tractor's line),
`tow_gap` (metres from the pin of the tractor he is on to the nearest trailer's ring: 0 hitched,
-1 not on a tractor or no trailer about). `car_soft` (`moto.md`) says whether he is off the road.

## The vehicles in the yards

Every farm's yard has an old tractor, a tipping trailer, a quad and a pickup, where the farm's own
plan has them (`town::farm_kit`, from its name: the same places, paint and fittings each visit:
one tractor in three has a safety cab and the rest a roll bar; the trailer carries two round
bales but on the sheep farms, which have a second trailer with a slatted stock box by their
pens). They are vehicles: put down when the yard's ground is made (240 m and more away), let go
with it, and one he has taken (got on, driven, towed off) or wrecked is not there again. Nothing
that looks like a vehicle is drawn in a farm's tile any more.

Taking one is taking a parked car, except that from 06:00 to 22:00 the farmer sees him go: a
crime as pulling a driver out of a car is (`farm_thefts`, a toast). In the small hours nobody is up.

## How they go

| | tractor | quad | pickup | (hatchback) |
| --- | --- | --- | --- | --- |
| flat out | 23.5 mph (10.5 m/s) | 48 mph (21.5 m/s) | 65 mph (29 m/s) | 67 mph |
| of that on grass, a field, the moor | 100% | 95% | 80% | 55% |
| pull off the line | 5 m/s^2, held to its top speed | 11 m/s^2, falling off | 12.5 m/s^2 | 14.5 |
| backwards | 3.5 m/s | 4 m/s | as a car | |
| tightest circle | 6.5 m radius at any speed | 2.4 m, then what the tyres hold (8.5 m/s^2; 85% of it on grass) | as a car (about 3 m) | about 3 m |
| the wheel or bars follow the keys at | 2.6 of full lock a second | 7 | 5 | 5 |
| weight (a saloon 1) | 2.6 | 0.3 | 1.3 | 0.8 |
| health | 260 | 70 | 150 | 85 |

The tractor's engine holds it back hard off the throttle (stopped from flat out in about two
seconds without a brake) and it does not slide. The quad's back steps out on the handbrake
(Space); it does not tip (`sim/quad.rs` says why). The pickup is a car with doors, a cab, a
radio and an ordinary engine note. The tractor chugs (a slow three-cylinder diesel, loping, with
its injectors' rattle) and the quad thumps (a four-stroke single on a belt drive), both made in
the page (`executor-wasm/main.js` `farmEngine`), neither with a radio.

F by the tractor or the quad: he goes to the side he is on (the other if a wall is in the way),
a hand up, a foot on the footplate or the foot rest, up and across onto the seat, as he climbs
onto the trap; F again and down the same way (at speed he throws himself off as from any
vehicle). On the tractor he sits upright with a hand each side of the big wheel, which goes round
six times as far as the front wheels turn; on the quad he sits astride, forward over the bars,
as on the scrambler (`motos::rider_gait`).

## Towing

A trailer is not got onto (F passes it by) and has no engine: stood, it is shoved about by what
runs into it and never burns. Back a tractor up to its drawbar (at any pace it backs at): when
the tractor's pin is within 0.75 m of the drawbar's ring the trailer is on (a latch, a toast, its
leg goes up). It then follows the pin on its own axle (`trailer::follow`), bending at the pin up
to 77 degrees either way; backing it is as awkward as backing a trailer is. Stopped, the handbrake
(Space) held for a second drops it where it is (its leg goes down); it is not picked up again
until the tractor has pulled 1.5 m clear. Only the tractor tows.

The tractor feels the trailer: what it gains or loses of its speed in a step is shared with the
trailer's weight (`trailer::WEIGHT`: 0.35 of the tractor's own empty, 0.8 with its bales on), so
it is slower to its pace and longer stopping, and flat out it goes as it does alone. A wall
stops the trailer (`trailer::fouls`: its bed against anything solid standing over 0.3 m), and the
tractor with it; back off or steer away, or drop it. `farm weight 0` makes it weightless and
stopped by nothing, as it was before (`farm weight 1` back), to compare the two in play.
Measured (`cargo test -p chore_core --release towing_numbers -- --ignored --nocapture`):

| | alone | empty trailer | loaded trailer |
| --- | --- | --- | --- |
| 0 to 9 m/s | 2.03 s | 2.75 s | 3.67 s |
| flat out | 10.48 m/s | 10.48 m/s | 10.48 m/s |
| to a stop off the throttle | 6.2 m | 8.4 m | 11.1 m |
| to a stop on the brake | 5.5 m | 7.4 m | 9.9 m |

(Before the weight was felt all three columns were the first.)
