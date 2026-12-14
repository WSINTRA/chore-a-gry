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
| `scooter rider [ahead] [right] [turn] [mph]` | an old lad on his scooter put down `ahead` m in front of him (6) and `right` m to his right (0), heading `turn` degrees from his own heading (0; 180 comes at him), and then on his own way along the pavement at `mph` (4 to 8; left out, a pace of his own from who he is, as a town rider's) |

`spawn scooter [colour 0-5]` (`game.md`) puts one 5 m in front of him, as any vehicle. The rule
`scooters` (`rule scooters 0`, `?scooters=0`) turns the riders off: no passer-by new to the
street rides one.

## Snapshot fields

`scoot_on` (whether he is on one), `scoot_mph` (its speed), `scoot_turn_r` (the circle it is
turning, metres of radius; 0 going straight), `scoot_riders` (old lads riding one
within 120 m), `scoot_rider_d` (how far the nearest of them is, -1 if none), `scoot_rider_mph`
(his speed), `scoot_rider_pace` (his own pace, mph: what he goes at with nobody in his way; 0 if
none), `scoot_parked` (scooters with nobody on them within 120 m), `scoot_off` (riders come
off theirs since the start, by anything), `scoot_taken` (of those, the ones he tipped off).

## The riders

Now and then a passer-by is an old lad on his scooter (`Look::Folk(FolkId::Scooter, ..)`, the
old lad's model): out of 256 passers-by about 20 (8%) in the centre and on the Front, 15 (6%) on
the terraces, in the closes and the villages, 13 (5%) on the estates, none by the docks or the
works (`scooter::RIDERS`; decided by the look and where they set off, no draw from the game's
random numbers). A rider is somebody on foot as a mum with a pram is: the pavement's way, giving
way, his scooter's room on the ground (`carry::SCOOTER`, 1.54 by 0.6 m), keeping 0.3 m more of
room from whoever he gives way to, Ladjo on foot among them, stopping short of them and going
round them (`carry::SCOOTER_CLEAR`: the pram's way, with no room kept, had his scooter by Ladjo
with 2 cm between them, his tiller and knees through him), each at his own pace,
one of 32 steps from 4 to 8 mph (`look::scooter_mph`, kept in his look above his height and
chosen from it as the choice to ride is: the same rider always goes at the same pace);
frightened, he gets away a little faster, never past 8 mph (`scooter::flee`).

Knocked down by anything, he comes off it and it is left where he was, a vehicle with nobody on
it. Beside a rider (2.6 m, nearer than any vehicle) the prompt is "Tip him off his scooter": F
pushes him off it (off the side away from Ladjo, or the other side if a wall or a shop front is there) and takes it, as a car is taken from its driver,
but with three stars: the points of a civilian's car (10) and wanted level 3 at the least
(`scooter::HEAT`; level 3 is 110 points, `Sim::crime`). Other carjacks are as they were. The old
lad gets up and goes on foot.

## The rider's body

Whoever rides one, the old lads and Ladjo, sits to what it does (`render/scooters.rs`, `Life`):
leans into a turn (the chest to the inside, as much as the turn puts across it: its speed times
its turn, at most 0.14 rad), the head into the turn, braced back a little pulling away and thrown
forward by the brake (from flat out about 0.15 rad, then upright again once it stands), jogged a
centimetre by the flags (by the ground covered: no draw from the game's random numbers), and,
cruising straight, a look about now and then; the hands go round with the tiller as far as it
turns (an old lad's tiller as far over as his turn takes). Stood still nothing of it moves him.
The constants at the top of `render/scooters.rs` (`LEAN`, `BRACE`, `PITCH`, `HEAD_INTO`,
`GLANCE`, `BUMP` and their limits) tune it; the rule `scootlife` (`rule scootlife 0`, the page's
`?scootlife=0`, the dev menu's switch) turns it all off, sat still on it as before.

In a turn the scooter itself rolls a little out of it on its springs (about 3 degrees a g, 2 at
most), and the player on his leans in harder than an old lad does against that (`LEAN_IN`, at
most 0.17 rad): the rule `turnroll` (`core/src/render/turnroll.rs`, with the tractor and the
quad; `rule turnroll 0`, `?turnroll=0`) turns both off, upright on its wheels and leaned in by
`LEAN` as before.

## The scooter

`CarKind::Scooter`, the last kind (nothing renumbers): a Class 3 pavement scooter with its
governor off. Never in the traffic and never parked at a kerb; the only ones are the riders' (and
those they leave) and the harness's. He gets on from either side as onto the quad (F; "Get on
the scooter").

| | scooter | (dumper) | (hatchback) |
| --- | --- | --- | --- |
| flat out | 20 mph (8.94 m/s) | 15 mph | 67 mph |
| of that on grass, a field | 60% | 100% | 55% |
| pull off the line | 3.0 m/s^2, falling to 40% of that at the top (0 to 10 mph in 1.7 s, to 18 in 4, to 20 in 5) | 3.6 | 14.5 |
| backwards | 1.2 m/s | 3 | |
| tightest circle | 1.5 m radius up to about 6 mph, then as wide as keeps 5 m/s^2 across it (`scooter::turn_r`: 2.6 m at 8 mph, 5.7 at 12, 16 flat out) | 4.2 | about 3 |
| the tiller follows the keys at | 3.5 of full lock a second | 3 | 5 |
| weight (a saloon 1) | 0.12 | 2.4 | 0.8 |
| health | 40 | 240 | 85 |

Off the throttle its electric brake stops it at once (from flat out in about a second); it does
not slide. Its motor is a thin electric whine (`hw.farmEngine` 3), and it has no radio.
