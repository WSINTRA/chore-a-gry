# Horses, sheep, stray dogs, traps, coursing and the bus

`core/src/animals.rs`, `core/src/strays.rs`, `core/src/sim/bus.rs`; `Animals::snapshot` in `core/src/animals.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `spawn bus` | put the bus on its route a leg or so short of the stop nearest the player (any other bus goes) |
| `spawn trap [coat]` | a horse and trap 5 m in front of the player, standing square across him, heading to his left. Coat (`map/src/coats.rs`): 0 piebald, 1 bay, 2 skewbald, 3 grey, 4 chestnut, 5 chestnut with a flaxen mane, 6 black, 7 blue roan, 8 dun, 9 palomino, 10 dapple grey, 11 spotted, 12 tri-coloured, with the markings the coat has always had. Stand within 4.4 m of its middle for F to work (`tp` closer after spawning) |
| `traffic trap [n]` | put `n` NPC horse-and-traps on lanes near the player |
| `deserted [off]` | nobody else on the roads near him: the traffic and the people walking within 400 m taken away, and none come until `deserted off` (for a scenario that drives blind down a street) |
| `cobs [marks [coat]]` | stand cobs in a row 6 m to the player's right, along his heading, 3.2 m apart and side on: `cobs` one of every coat (`map/src/coats.rs`, in its order: piebald, bay, skewbald, grey, chestnut, chestnut with a flaxen mane, black, blue roan, dun, palomino, dapple grey, spotted, tri-coloured) with the markings each has always had; `cobs marks [coat]` eight of one coat (bay unless given) in eight markings: none; star and four coronets; stripe and white hind pasterns; blaze and four socks; bald face and four stockings; star and one stocking; blaze, an off-fore pastern and hind half stockings; bald face and four legs all different. Scenario `cobs` |
| `watch trap [deg dist height]` | camera circles the nearest NPC trap: 0 = ahead of it, 90 = its left side, 180 = behind. `watch off` to stop |
| `watch bus [deg dist height]` | the same round the bus |
| `ride meet` | stand by the nearside step of the nearest trap that somebody is driving, a little ahead of it, facing it, so that `tap f` asks to get up beside them (`core/src/ride.rs`; scenario `ride-along`) |
| `bolt [s]` | frighten the horse of the trap the player is driving for `s` seconds |
| `goto loose\|green\|verge\|course\|trap` | stand at the nearest pasture with loose horses, green with a tethered cob, lane verge with one, coursing field (a few steps from the men, facing them), or NPC trap. Searches the whole map, so the place need not be loaded yet |
| `goto sheep` | stand sixteen metres off the nearest flock of sheep, on grass, facing it. Searches the map round the player, so the field need not be loaded yet |
| `goto hedge\|hedgecorner\|fieldgate` | stand seven metres off the nearest field hedge, twelve metres into a field from the nearest corner where two hedges meet, or nine metres off the nearest field gate, facing it, on grass, within 900 m (`town::hedge_view`; scenario `hedges`) |
| `watch sheep [deg dist height k]` | camera circles the `k`th nearest sheep to the player (0, the nearest) and follows her: 0 = ahead of her, 90 = her left side, 180 = behind (defaults 60, 3.5, 1.2). `watch off` to stop |
| `sheep walk` | the sheep being watched (else the nearest) walks off a few metres on to fresh grass now |
| `goto strays` | stand on the street of the nearest stray dogs' haunt, eighteen metres along from its middle, looking along it (the pack comes on at once: a jump is a new picture) |
| `watch stray [deg dist height k]` | camera circles the `k`th nearest stray dog to the player (0, the nearest) and follows it: 0 = ahead of it, 90 = its left side, 180 = behind (defaults 60, 3, 1). `watch off` to stop |
| `strays meet [dist]` | him stood on the nearest pack's pavement `dist` m (9) along from its leader, facing it (W walks him up to them) |
| `strays cross` | the nearest pack's leader goes over to the other side of its street (when the road is clear; the others follow) |
| `strays sit\|lie\|sniff\|scratch\|trot` | the nearest pack sits, lies out, sniffs, scratches where it is (12 s), or trots on |
| `strays car [dist]` / `strays trap [dist]` | a hatchback, or a horse and trap, driven along the nearest pack's street towards them from `dist` m (40) off, in the lane on their side |
| `course` | start a course now at the nearest coursing field (a hare breaks, the dog is slipped) |
| `course cam [side height]` | tracking camera beside the dog, looking at dog and hare. `photo off` to stop |

## Snapshot fields

The bus (`core/src/sim/bus.rs`): `bus_dist` (metres to the 12 Circular, -1 when it is not about),
`bus_wait` (seconds it has stood at the stop it is at, 0 when moving) and `bus_stop` (the name of
the stop it is standing at, `""` when it is not).

Horses, traps and coursing (`Animals::snapshot`, `core/src/animals.rs`): `on_trap` (on a horse
and trap: driving it, or `riding` beside its driver), `gait` (0 standing, 1 walk, 2 trot, 3 canter; -1 when not on a trap), `wind` (0..1, what the
horse has left for cantering), `bolting`, `car_broken` (the trap has shed a wheel), `boarding`
(`approach reach in out clear`, empty when not getting in or out; test it with `~`, an empty string
cannot be written in a step), `traps` and `trap_dist` (NPC traps about and metres to the nearest, -1
= none), `trap_pops` (how many NPC traps have come or gone where the camera could see them:
traffic comes on and is cleared away out of sight, so it stays 0), `horses` (every horse in the loaded tiles, out to 400 m and more: it changes when a far tile with a field of horses is made or dropped), `horses_loose`,
`horse_dist`, `horses_near` (those within 100 m of him and not away: the ones he could be looking at; scenario `green-horses`), and for the nearest coursing field `course`
(`wait law run check back`), `course_runs`, `course_gap` (closest the dog got to the hare in the
last course, metres), `hare_out`, `dog_kmh`.

Riding along (`core/src/ride.rs`, `Sim::ride_snapshot`). F at a trap that somebody else is driving
does not take it: the driver pulls up and shifts along the seat, he climbs up at the nearside step
and sits beside them (the prompt "Get up beside him", or "her"), and the trap goes on along its
own lanes and turnings (the traffic's AI). His keys do nothing to it; the camera is his. F again:
at a walk he hops down there and then, faster the driver pulls up first ("Get down"). No heat, no
crime, nobody thrown off. Only his own trap or an empty one is his to drive. The driver greets him
with a line in passing (`story/scenes/ride-along.txt`). A wheel shed in a crash or the driver
getting down puts him off (thrown at a trot or more); a bolting horse he holds on to, and F then
jumps him off; with the police after him nobody stops, and a driver he is beside pulls up and
puts him down; anything else that takes him out of the seat leaves the driver driving on. Fields:
`riding` (sat beside a driver), `ride_ai` (the trap he is on is still driven by its own driver,
along its own way), `ride_m` (metres it has gone with him on it), `ride_hold` (a driver is pulled
up, or pulling up, for him to climb up or down), `ride_last` (how the last ride ended: `down`
the driver pulled up, `hop` at a walk, `jump` off at speed, `thrown` the trap crashed or its
driver left it, `police`, `out` something else took him out of the seat; `""` before any),
`ride_bark` (the key of the last greeting asked for) and `rides` (rides taken).

Sheep (`Animals::snapshot`): `sheep` (sheep loaded), `sheep_dist` (metres to the nearest, -1 =
none), `sheep_walking` (walking or trotting now), `sheep_alert` (heads up watching somebody), and
`sheep_off`: sheep within 150 m of the player standing on hard ground (a road, pavement or verge,
paving laid over the land, anything but grass, pasture or moor: `town::hard_ground`). It should
always be 0.

Sheep graze in little flocks (two to five ewes and, in the lowland fields, a lamb or two; Mules,
the odd muddy one, Swaledales with horns on the moor and in one flock in four) put down by
`town/graph.rs` (`flock`, `graze_ok`). Each keeps to her own field, three metres inside its hedge
or wall, off the roads and any paving; on the moor to the moor. She grazes, looks up at anybody
within 10 m on foot (18 m in a motor), walks a few steps on now and then, and trots off from anybody on foot within 5 m or
any motor within 10 m, never off her grass. Within 55 m of the camera she is posed part by part
(`beasts::animate_sheep`), out to 220 m drawn as one mesh standing or grazing. Scenario `sheep`. `horses` counts the cob even while he is away from
his tether; `horse_dist` does not.

Stray dogs (`core/src/strays.rs`, the `strays` feature): `strays` (dogs about), `stray_dist`
(metres to the nearest, -1 = none), `stray_act` (what the nearest is at: `trot sniff scratch sit
lie wait bark scatter hide chase back`), `strays_moving`, `strays_barking`, `strays_chasing`,
`stray_barks` (barks heard since the start), `stray_scatters` and `stray_chases` (times a pack
has scattered from him, and run after a trap), and three that stay 0: `strays_off` (dogs that
have been on a carriageway, or inside a building, for more than two seconds), `strays_hit` (times
a vehicle's outline was over a dog) and `stray_pops` (dogs that came or went where the camera
could see them).

Little packs of one to three dogs (a brindle lurcher-ish mongrel, a black-and-tan terrier cross
drawn short and stocky, a scruffy grey: `assets/hound.py`'s coats `hound_brindle.png`,
`hound_blacktan.png`, `hound_grey.png` on the running dog's mesh) live on 23 haunts, a terraced
street, an estate road or a back alley each, in Staithe Bank, Kiln Garth, Langrigg Rows and the
estates (`strays::haunts`: never the town centre, the front, the docks or the fields). A pack
comes on within 200 m of him and is let go beyond 250 m, only out of sight (or at once on a jump);
their own ids (`strays::ID_BASE` up) and dice, so the traffic and the people are the same. The
leader trots the back half of the pavement or the middle of an alley, the others after it along
its trail; it stops to sniff at a bin or a lamp post, to scratch, to sit, or lies out flat in a
sunny spot (the sun up and no building between). They cross a road only when nothing is coming
(sat at the kerb till it is), straight over at a brisk trot, never back and forth, never where a
parked car is in the way. Within 7 m of him on foot they bark (`Fx::SoundAt`: a bark, a terrier's
yap, louder near and panned to its side of the camera) and keep 4.6 m off; running at them
scatters them along the street, and they come back after a while. A horse and trap going by on
their street is run after on the pavement, barked at, and given up after a few seconds; nothing is
done to the horse. Traffic brakes for a dog ahead of it (`car_ai`), and a dog hops out of the way
of anything coming at it. A story scene's cut set and the road it keeps clear lose their strays
(`TownCue::Strays`), and they keep out of its people's and camera's ground. Within 55 m of the
camera a dog is posed part by part (`beasts::animate_stray`), out to 170 m drawn as one mesh
standing, mid-stride or lying (`beasts::dog_whole`). Scenario `strays`.

"Ride on" (`core/src/ride_on.rs`; scenario `ride-on`, `harness/tasks/moor-ride.md`): a journey
with the trap made before is not driven again. Between The Green and the camp at Raven Gill
(the shortest way by road to the gate below the mast, then Raven Gill Lane), on a trap he is
driving himself, once the story has had him at the camp (its flag `approach.camp`, set by scene
07's last line and saved with the story: `story flag approach.camp` sets it in a scenario), the
page says PULL UP AND HOLD SPACE TO RIDE ON TO THE CAMP (or THE GREEN: the end the trap faces
along the way). Stood still with Space held and no W for 1.5 s, the picture dips to black (the
story's dip), the clock moves on by what the rest of the way takes at a trot (unless a scene
holds the hour), and it comes back with the trap stood at the camp's edge or by the step on The
Green, him on it. Not offered with the police or Mallone's lot after him, in a fight, a job, a
cut scene or a conversation, with the trap broken or the horse bolting, up beside somebody
else's driver, off the way (12 m), or within 150 m of the end. Fields: `ride_on` (the end
offered: `camp`, `green`, empty when not offered: test it with `~`), `ride_on_left` (metres of
the way left to that end, 0 when not offered), `ride_on_hold` (how far the hold has got, 0 to
1), `ride_ons` (times it has taken him). The page's panel is `rideon` (`say`, `hold`).

The cattle grid (`core/src/cattle_grid.rs`; scenario `cattle-grid`, Howe Bank Grid on Raven
Howe Road): every pair of wheels that comes onto its bars is heard (`grid<n>`, n the wheels'
speed in m/s: a rattle of fourteen knocks, quicker and harder the faster), from where it is, up
to 70 m from the camera. His own trap's cob will not cross it (the rule `grid`): driven at it,
from as far out as it needs to pull up, forward is taken out of the keys and the reins held in,
and at its line (its nose 0.6 m short of the kerb) it stands; backing off and steering are his.
Pulled up there the page says HE WON'T CROSS THE GRID: PULL UP AND HOLD SPACE TO WALK HIM
THROUGH THE GATE; Space held 1.5 s with no W dips the picture (two minutes on the clock) and
the trap comes back stood 3.5 m beyond the far kerb, as far across the lane, facing on, him on
it. The traffic's traps go over. Fields: `grid_dist` (metres to the nearest grid's middle, -1
none), `grid_refused` (his cob is refusing one now), `grid_left` (then, metres from its nose to
its line; under 0 past it), `grid_rattles`, `grid_refusals`, `grid_leads` (since the start). The
page's panel is `grid` (`say`, `hold`).

The cob goes off his tether (the gry job, the story's `cob.gone`) and comes back to it only while
the tether is out of sight (`Sim::in_sight`, `core/src/animals.rs`), or at once on a cut or a jump
to a scene: a shot of the empty tether looks away first (`job-gry`). Scenario `green-horse`:
scene 01 played into 02 on The Green, shots from the wagon and the tether before and after each
marker, nothing popping in or out.
