# The mobility scooters

`core/src/sim/scooter.rs` (how one goes, who rides one along the pavement, a rider tipped off),
`core/src/scooters.rs` (the harness's commands and fields, the count of riders come off theirs),
`core/src/render/scooters.rs` (a rider sat on his, the scooter under him), `assets/scooter.py`
(the model, `assets/CARS.md`). Part of the harness's reference: `harness/README.md`. Scenario
`scooter`.

## Commands

| Command | Meaning |
| --- | --- |
| `scooter ride` | a scooter under him, facing his way, and him on it at once |
| `scooter park [ahead] [right] [turn]` | one stood parked, nobody on it, `ahead` m in front of him (3) and `right` m to his right (0), turned `turn` degrees from his heading (90) |
| `scooter rider [ahead] [right] [turn]` | an old lad on his scooter put down `ahead` m in front of him (6) and `right` m to his right (0), heading `turn` degrees from his own heading (0; 180 comes at him), and then on his own way along the pavement |

`spawn scooter [colour 0-5]` (`game.md`) puts one 5 m in front of him, as any vehicle. The rule
`scooters` (`rule scooters 0`, `?scooters=0`) turns the riders off: no passer-by new to the
street rides one.

## Snapshot fields

`scoot_on` (whether he is on one), `scoot_mph` (its speed), `scoot_riders` (old lads riding one
within 120 m), `scoot_rider_d` (how far the nearest of them is, -1 if none), `scoot_rider_mph`
(his speed), `scoot_parked` (scooters with nobody on them within 120 m), `scoot_off` (riders come
off theirs since the start, by anything), `scoot_taken` (of those, the ones he tipped off).

## The riders

Now and then a passer-by is an old lad on his scooter (`Look::Folk(FolkId::Scooter, ..)`, the
old lad's model): out of 256 passers-by about 14 in the centre and on the Front, 10 on the
terraces, in the closes and the villages, 6 on the estates, none by the docks or the works
(`scooter::RIDERS`; decided by the look and where they set off, no draw from the game's random
numbers). A rider is somebody on foot as a mum with a pram is: the pavement's way, giving way,
his scooter's room on the ground (`carry::SCOOTER`, 1.54 by 0.6 m), at about 4 mph
(`look::SCOOTER_PACE`); frightened, he gets away no faster than 5 mph (`scooter::FLEE`).

Knocked down by anything, he comes off it and it is left where he was, a vehicle with nobody on
it. Beside a rider (2.6 m, nearer than any vehicle) the prompt is "Tip him off his scooter": F
pushes him off it (off the side away from Ladjo, or the other side if a wall or a shop front is there) and takes it, as a car is taken from its driver: the
same heat as a civilian's car (10, wanted level 1). The old lad gets up and goes on foot.

## The scooter

`CarKind::Scooter`, the last kind (nothing renumbers): a Class 3 pavement scooter with its
governor off. Never in the traffic and never parked at a kerb; the only ones are the riders' (and
those they leave) and the harness's. He gets on from either side as onto the quad (F; "Get on
the scooter").

| | scooter | (dumper) | (hatchback) |
| --- | --- | --- | --- |
| flat out | 8 mph (3.6 m/s) | 15 mph | 67 mph |
| of that on grass, a field | 60% | 100% | 55% |
| pull off the line | 1.6 m/s^2, held to its top speed | 3.6 | 14.5 |
| backwards | 1.2 m/s | 3 | |
| tightest circle | 1.5 m radius at any speed | 4.2 | about 3 |
| the tiller follows the keys at | 3.5 of full lock a second | 3 | 5 |
| weight (a saloon 1) | 0.12 | 2.4 | 0.8 |
| health | 40 | 240 | 85 |

Off the throttle its electric brake stops it at once (from flat out in under a second); it does
not slide. Its motor is a thin electric whine (`hw.farmEngine` 3), and it has no radio.
