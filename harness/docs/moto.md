# The scramblers: motocross bikes and the lads on the recs

`core/src/sim/moto.rs` (how a bike goes), `core/src/scramblers.rs` (the bikes left about, the lads
on the recs, being thrown off), `core/src/render/motos.rs` (the bike and its rider drawn),
`assets/moto.py` (the model, `car_moto`). Part of the harness's reference: `harness/README.md`.
Scenarios `scramblers` (the lads) and `moto-ride` (riding one).

## Commands

| Command | Meaning |
| --- | --- |
| `moto rec <k> [dist]` | stand `dist` m (45) south of rec `k`'s middle, facing it: 0 Carr Lane Rec (Carr Lane Estate, three lads), 1 Langrigg Rec (Langrigg Estate, two), 2 Howe Bank Rec (Howe Bank Estate, four) (`scramblers::RECS`). The lads are out from 9:00 to 21:30 and come on within 210 m of a rec, out of sight or well off |
| `moto dump <k> [dist]` | stand `dist` m (5) west of the bike left at spot `k` (`scramblers::DUMPS`: 0 behind the lock-ups off Beck Drive, Whinney Garth; 1 beside the lock-ups on Larch Walk, Langrigg Estate; 2 waste ground by Hartwell's Yard; 3 a back lane on Staithe Bank; 4 the grass behind Howe Bank Parade), facing it; it is put there at once if it is not there yet (unless it has been ridden off: then it is gone for good) |
| `moto here [colour]` | a bike 3 m in front of him, side on. Colours (`scramblers::MOTO_COLORS`): 0 yellow, 1 red, 2 blue, 3 green, 4 orange, 5 white |
| `moto ride [colour]` | a bike under him, facing his way, and him on it at once |
| `moto aim` | him and the camera turned to the nearest lad on a bike (then `click` shoots at him) |
| `watch moto [deg dist height k]` | a camera round the `k`th nearest bike with a lad on it (0, the nearest), following it: 0 = ahead of it, 90 = its left side, 180 = behind (defaults 60, 4, 1.4). `watch off` to stop |
| `moto off` | the nearest lad on a bike is knocked off it, as if Ladjo had shot him |
| `moto throw [knock]` | him thrown off the bike he is on, as by a knock of `knock` m/s (9) |

## Snapshot fields

The bike he is on: `moto_on` (he is on one), `moto_kmh`, `moto_lean` (degrees leaned over, positive
to its left: a left turn; at most 49), `moto_wheelie` (degrees its front is up), `moto_soft` (on
grass, a field or the moor: `sim::moto::soft_ground`, `town::hard_ground`), `moto_thrown` (times he
has been thrown off one).

Bikes about: `motos` (bikes within 250 m), `moto_parked` (of those, stood upright with nobody on),
`moto_down` (down on their side), `moto_near` (metres to the nearest he is not on, -1 = none),
`dumps_gone` (bikes left about that have been ridden off: gone for good).

`car_soft`: the vehicle he is driving, any kind, is on soft ground (a car keeps 55% of its top
speed there, a 4x4 85%, a bike 92%).

The lads: `scram_rec` (the rec within 250 m, `""` none), `scram_rec_dist` (metres to the nearest
rec's middle), `scram_riders` (lads on their bikes), `scram_moving` (of those, going faster than 2
m/s), `scram_mode` (what the nearest is at: `lap wheelie skid idle buzz`), `scram_off` (lads
knocked off their bikes since the start), `scram_angry` (of those, up and coming for him),
`scram_bark` (the key of the last line a lad shouted, in the `barks` scene
`story/scenes/scramblers.txt`), `scram_barks` (lines shouted since the start; `story_bark` is the
line being said), and `scram_pops` (lads taken away within 80 m where the camera could see: stays 0).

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
