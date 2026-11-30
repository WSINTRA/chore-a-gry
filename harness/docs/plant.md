# The building site's plant: the dumper

`core/src/plant.rs` (the site's dumpers stood where the map keeps them, the tip key),
`core/src/sim/dumper.rs` (how it goes, its skip), `core/src/render/farmgfx.rs` (its steering
wheel, its skip, its back wheels steering, whoever is on it), `map/src/town/plant.rs`
(`dumper_spots`: where the site keeps them; and the excavator, which is scenery),
`assets/plant.py` (the models, `assets/CARS.md`). Part of the harness's reference:
`harness/README.md`. Scenario `newbuild-dumper`.

## Commands

| Command | Meaning |
| --- | --- |
| `plant ride` | a dumper under him, facing his way, and him on it at once |
| `plant park <x> <z> [heading]` | a dumper stood parked at a point of the map (the ground there must be made: stand him near first), its heading in degrees (0 looks along +z, 90 along +x) |
| `plant tip` | the tip lever of the dumper he is on worked, as the T key does: the skip goes over, or comes back |

`spawn dumper` (`game.md`) puts one 5 m in front of him, as any vehicle; `tap f` gets him up on
it and `tap t` works the lever.

## Snapshot fields

`plant_on` (`dumper` while he is on one, else `""`), `plant_mph` (its speed), `plant_tip` (how far
over its skip is: 0 down to 1 right over), `plant_dumpers` (dumpers within 250 m, whoever's),
`plant_stood` (the site's own dumpers standing on their spots now), `plant_taken` (those he has
taken off their spots since the start: gone for good).

## The dumper

`CarKind::Dumper`, the last kind (nothing renumbers): a forward-tip site dumper. It is never in
the traffic and never parked at a kerb; the only ones are those the site keeps
(`town::dumper_spots`, stood by `plant.rs` when the ground there is made, let go with it, and not
there again once he has taken or wrecked one) and the harness's. He climbs up onto it from either
side as onto the tractor (F; the prompt says "Get up on the dumper") and sits in the open at the
wheel. Taking a parked one is taking a parked vehicle: nothing sees it by itself.

| | dumper | (tractor) | (hatchback) |
| --- | --- | --- | --- |
| flat out | 15 mph (6.8 m/s) | 23.5 mph | 67 mph |
| of that on grass, a field, the site's mud | 100% | 100% | 55% |
| pull off the line | 3.6 m/s^2, held to its top speed | 5 | 14.5 |
| backwards | 3 m/s | 3.5 | |
| tightest circle | 4.2 m radius at any speed, on its back wheels | 6.5 | about 3 |
| the wheel follows the keys at | 3 of full lock a second | 2.6 | 5 |
| weight (a saloon 1) | 2.4 | 2.6 | 0.8 |
| health | 240 | 260 | 85 |

Off the throttle its engine holds it back (stopped from flat out in about two seconds); it does
not slide. Its engine is the tractor's diesel voice (`hw.farmEngine`), and it has no radio.

**The skip.** T (the throw key, which does nothing in a vehicle; on a pad, D-pad right) works the
tip lever: the skip goes right over (62 degrees) in 1.6 s and stays there; T again brings it down
in 1.2 s. It can be driven tipped. The first time he is up on one a toast names the key.
