# The scramblers: motocross bikes and the lads on the recs

`core/src/sim/moto.rs` (how a bike goes), `core/src/scramblers.rs` (the bikes left about, the lads
on the recs, being thrown off), `core/src/render/motos.rs` (the bike and its rider drawn),
`assets/moto.py` (the model, `car_moto`), `core/src/sim/moto/mount.rs` (getting on and off).
Part of the harness's reference: `harness/README.md`. Scenarios `scramblers` (the lads),
`moto-ride` (riding one) and `moto-mount` (getting on and off).

## Commands

| Command | Meaning |
| --- | --- |
| `moto rec <k> [dist]` | stand `dist` m (45) south of rec `k`'s middle, facing it: 0 Carr Lane Rec (Carr Lane Estate, three lads), 1 Langrigg Rec (Langrigg Estate, two), 2 Howe Bank Rec (Howe Bank Estate, four) (`scramblers::RECS`), 3 the building site's stripped ground on Whinney Ings (two; a loop beside the end of Meadow Way that goes over the topsoil heaps: `town::site_spots::rec`). The lads are out from 9:00 to 21:30, on the building site only once its works have shut at 17:00 (`site.md`), and come on within 210 m of a rec, out of sight or well off |
| `moto dump <k> [dist]` | stand `dist` m (5) west of the bike left at spot `k` (`scramblers::DUMPS`: 0 behind the lock-ups off Beck Drive, Whinney Garth; 1 beside the lock-ups on Larch Walk, Langrigg Estate; 2 waste ground by Hartwell's Yard; 3 a back lane on Staithe Bank; 4 the grass behind Howe Bank Parade), facing it; it is put there at once if it is not there yet (unless it has been ridden off: then it is gone for good) |
| `moto here [colour]` | a bike 3 m in front of him, side on. Colours (`scramblers::MOTO_COLORS`): 0 yellow, 1 red, 2 blue, 3 green, 4 orange, 5 white |
| `moto ride [colour]` | a bike under him, facing his way, and him on it at once |
| `moto put <x> <z> <heading> [colour]` | a bike stood at a point (on its side stand) |
| `moto at <right> <ahead>` | him stood that far from the nearest bike nobody is on (metres to its right and ahead of its middle), facing it |
| `moto aim` | him and the camera turned to the nearest lad on a bike (then `click` shoots at him) |
| `watch moto [deg dist height k]` | a camera round the `k`th nearest bike with a lad on it (0, the nearest), following it: 0 = ahead of it, 90 = its left side, 180 = behind (defaults 60, 4, 1.4). `watch off` to stop |
| `moto off` | the nearest lad on a bike is knocked off it, as if Ladjo had shot him |
| `moto throw [knock]` | him thrown off the bike he is on, as by a knock of `knock` m/s (9) |

## Snapshot fields

The bike he is on: `moto_on` (he is on one), `moto_kmh`, `moto_lean` (degrees leaned over, positive
to its left: a left turn; at most 53 for his bike, 49 for the lads' or with the rule `motosteer` off), `moto_wheelie` (degrees its front is up), `moto_soft` (on
grass, a field or the moor: `sim::moto::soft_ground`, `town::hard_ground`), `moto_thrown` (times he
has been thrown off one), `moto_lock` (degrees the bars are turned, positive to its left: up to
33 stood or at walking pace, a few at speed).

Getting on and off: `moto_mount` (how he last got on or off one: `front`, `left`, `right`,
`off-left`, `off-right`, `hop-left`, `hop-right`; `""` not yet), `moto_shift` (metres that bike
has moved since he began, -1 none), `moto_mount_lean` (its lean, degrees: about 11.5 on its
stand, 0 upright). `boarding` (`animals.md`) is the stage.

Bikes about: `motos` (bikes within 250 m), `moto_parked` (of those, stood upright with nobody on),
`moto_down` (down on their side), `moto_near` (metres to the nearest he is not on, -1 = none),
`dumps_gone` (bikes left about that have been ridden off: gone for good).

`car_soft`: the vehicle he is driving, any kind, is on soft ground (a car keeps 55% of its top
speed there, a 4x4 85%, a bike 92%). The police after him are slowed by it exactly as he would
be in the same car (a panda 22.4 m/s on grass, 41.2 on the road; `dev copgrass 0` is how it was
before: not slowed); the traffic, which keeps to the road, is not asked. Measured, every kind he
drives on the road and on grass: `cargo test -p chore_core --release soft_ground_numbers --
--ignored --nocapture` (a 4x4 comes out at 53%, not 85%: `harness/tasks/vehicles.md`).

A bike that burns out does not blow up as a car does: its small tank goes up (`moto::BLAST`: a
blast of 3.5 m, a car's is 9), and whoever is on it is hurt and put off it, not killed.

The lads: `scram_rec` (the rec within 250 m, `""` none), `scram_rec_dist` (metres to the nearest
rec's middle), `scram_riders` (lads on their bikes), `scram_moving` (of those, going faster than 2
m/s), `scram_mode` (what the nearest is at: `lap wheelie skid idle buzz`), `scram_off` (lads
knocked off their bikes since the start), `scram_angry` (of those, up and coming for him),
`scram_bark` (the key of the last line a lad shouted, in the `barks` scene
`story/scenes/scramblers.txt`), `scram_barks` (lines shouted since the start; `story_bark` is the
line being said), and `scram_pops` (lads taken away within 80 m where the camera could see: stays 0).

## Handling

How the player's bike answers the bars is `sim/moto.rs` (`STEER_RATE`, `LEAN_MAX`, `GRIP_SLOW`,
`GRIP_V0`, `GRIP_V1`, `LEAN_W`, `ROLL_RATE`). The rule `motosteer` (`rule motosteer 0`, the
page's `?motosteer=0`, the dev menu's switch) puts it back as it was: off, at 30 mph full over it
turns 0.78 rad/s (a 17 m radius) and reaches 63% of that in 0.20 s; on, 0.96 rad/s (14 m) in
0.17 s; at 50 mph the same turn either way, reached sooner. The lads' bikes are always as before.
Measured against a hatchback: `cargo test -p chore_core --release steer_numbers -- --ignored
--nocapture`.

## Getting on and off

F (the pad's X) by a bike: the way on is chosen by where he stands to it (`moto::mount`). In front
of it (more than 0.2 m past the front wheel and within about 37 degrees of its line) he runs up
to it and vaults the bars: a last step, both hands on the number board, a hop with his knees
tucked over the board and the bars, a half turn in the air (the way he was off its line) and
down astride the seat, his feet to the pegs (0.2 s + 0.75 s). Anywhere else he goes to the side
he is on (from behind, the nearer; the other if a wall is in the way): a hand on the near grip,
the near foot up onto its peg, up on it, the far leg swung back over the seat, down into the seat
(0.18 s + 0.62 s); the two sides are mirrored. The bike comes off its side stand (the stand flicks
up) as he takes hold of it (over the bars, as he lands), the suspension gives as he lands, and it
does not move. Off: stood or at a crawl, a leg back over the seat onto its left (the right if a
wall is there), the stand kicked down first (0.7 s); rolling at 1.2 to 4 m/s a quicker hop off
(0.48 s) carrying on a step; faster, he throws himself off as from any vehicle. The controls are
locked until he is sat; F again calls it off only before he leaves the ground; a hurt, the police
or a story cut ends it where it is (he is put clear of the bike, which goes back on its stand).
The lads have no way back onto a bike once knocked off (they come for him on foot).

## How it handles

The stick (or A and D) turns the bars at 9 of full lock a second (a car's wheel: 5); the pad's
stick is proportional, with its own dead zone and curve (`executor-wasm/gamepad.js`). The turn
asked for is the bars' at walking pace (1.8 m radius at most) and the tyres' at speed (10.5 m/s^2
across on tarmac, 0.8 of it on grass); the lean goes to what that turn needs at the speed
(a second-order follow, 16 rad/s, damping 0.72, at most 6 rad/s: quick with a little give), and
at speed the turn is the lean's (g tan lean / v). Rear brake (Space) round a turn, or his throttle
open on grass, steps the back out. The lads ride the same bike; their turn follows a little softer
(their steering is all or nothing), and they feel ahead along the curve they are on as well as
straight ahead, turning away the side the obstacle's edge faces. Stood or at walking pace with the bars well over, a foot goes
down. Measured (`cargo test -p chore_core --release handling_numbers -- --ignored --nocapture`):

| | before | now |
| --- | --- | --- |
| 45 degrees of heading at 20 km/h | 0.73 s | 0.52 s |
| 45 degrees of heading at 60 km/h | 1.75 s | 1.42 s |
| tightest circle at 5 km/h | 3.6 m | 3.6 m |
| tightest circle at 30 km/h | 16.1 m | 13.2 m |
| lean to 90% at 60 km/h (from the key) | 0.63 s | 0.22 s |

## The rider's body

Whoever rides one, the player and the lads, sits to what it does (`core/src/render/motolife.rs`,
on the scooter rider's `Life`, `render/scooters.rs`, with the bike's numbers): into a turn a touch
further in than the bike leans (its speed times its turn, about 6 degrees at its hardest) and
tucked in over the tank, his head into the turn and kept nearer level than the bike; braced back
pulling hard away and thrown forward by the brake; jogged a few millimetres by the road (by the
ground covered: no draw from the game's random numbers); cruising straight, a look about now and
then; his shoulders and head going a little with the bars. A lad has all of it at 0.6. Stood still
nothing of it moves him. The constants at the top of `motolife.rs` (`RIDE`, `TUCK`, `HEAD_LEVEL`,
`WEAVE`, `LAD`) tune it; the rule `motolife` (`rule motolife 0`, the page's `?motolife=0`, the dev
menu's switch) turns it all off, sat still on it as before.

The bike as drawn eases what the simulation starts and stops in a frame (the rule `motohead`,
`core/src/render/motos.rs` `Drawn`): its lean (a spring whose roll is cut off at the most it rolls),
its front going up and coming down (at a set rate), a foot put down and his hips slid over to it,
and the lie of the ground under it each follow on a critically damped spring, the lean about a
tenth of a second behind; up on its back wheel it is pitched by the slope under that tyre, not
by what is under the front one in the air; and where the ground creases its body gives a few
centimetres on its springs and comes back, its tyres staying on the ground. His head, a metre and
more over the tyres, was kicked by each of those corners (the audit's head `jerk_peak` up to
32,000 m/s^3); now it is carried. The handling is the simulation's as ever. `?motohead=0` (or `rule motohead 0`)
draws it exactly as the simulation has it, as before.

## How they behave

Bikes are never in the traffic. Five are left about the town (`DUMPS`), each put on the nearest
open, level ground to its spot when he comes within 160 m (out of sight), and gone for good once
ridden off or wrecked. The lads ride round a loop a little inside their rec, all one way, each on
his own line and at his own pace, now and then a wheelie down a straight, a slide on the back
brake or a stop; they feel ahead for posts and goals and keep off each other and off people. One
within 18 m shouts at him (on foot: a heckle; on a bike: asking for a go). Shot, or rammed by
him, a lad comes off (a crime), gets up and comes for him with his fists (`fight.rs`, a brawler),
and his mates ride at him shouting; F pulls a lad off his bike as a car's driver is pulled out
(the heat as for a carjacking). Any knock harder than 7 m/s (`moto::THROW`) throws whoever is on
a bike off it: the player into a ragdoll, hurt, and the bike down on its side, sliding to a stop
(got on again, it is picked up).
