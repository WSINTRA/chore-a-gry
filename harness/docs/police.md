# The police's arms and the stinger

How the police are armed by the heat, and the stinger thrown across the road in a chase
(`core/src/truncheons.rs`, `core/src/sim/police.rs`, `core/src/stinger.rs`,
`core/src/sim/tyres.rs`; what it is based on: `docs/research/uk-police-arms.md`). Scenario
`police-arms`.

All of it is the rule `arms` (`rule arms 0|1`, the page's `?arms=0`, the dev menu's switch
"Police: truncheons to four stars, guns at five, stingers"). Off, the police are as they were:
every officer's pistol out from two stars, shots from the cars from three and from the chopper,
no truncheon fights and no stingers.

How the truncheon is held is the rule `truncheon` (`?truncheon=0`, the dev menu's "Police: the
truncheon held clear of the head"; `core/src/truncheons.rs` `guard`, `stick`, `carried`, and
`render/people.rs` `hold_truncheon`). It lies across the fist out of the thumb side, not along
the forearm as a gun's barrel: carried, down, forward and out from his leg; squared up, his
right fist by his shoulder, out and a little ahead of it, with the stick up and back over it
clear of his head and helmet, his left hand an open guard in front; a blow swings it from there
round and down at him; a block or a push holds it across both hands; knocked down, he goes down
from that stance (`truncheons::floored_from`), not the boxer's guard. Off, it is along the
forearm in the boxer's guard, up through his face. The animation audit's `police.truncheon.*` checks measure its room from his head,
trunk, legs and other arm (`stick_*`, harness/docs/anim.md).

## The heat, as it plays

| Stars | On foot | Cars | Chopper | Stinger |
|---|---|---|---|---|
| 1 | bobbies with truncheons; one up to him on foot squares up and swings it (a fighter of the fight's, style `constable`); nicked when slow by one, or down | 2 chase, block and ram | no | no |
| 2 | the same | 3 | no | no |
| 3 | the same | 4 | no | from here, in a car chase |
| 4 | the same | 5 | up: watches, never shoots | yes |
| 5 | the bobbies' truncheons, and armed response in its own kit (ballistic helmet, body armour, dark overalls) with carbines (one in three a pistol): only they fire | 6; the first sent is armed response's, then nearly half | watches | yes |

A truncheon blow that puts him on the floor nicks him (`Sim::floored_by_the_police`, from the
fight's `player_down`): the end of the run. A fall of any other kind with the police about (a
crash, off a bike, pulled from a car) is as it was.

Taking a police car (or armed response's) is two stars, whether its officers are in it (they
are pulled out) or not (out on foot, or parked up): it is called in, so the police know where he
is for 30 s (`REPORTED_CAR`). The cars the heat sends come on at a junction 90 to 210 m off, out
of the camera's view, and behind something from him if one such is found; on the open road or
the moor, where none is, from out of the camera's view all the same. Scenario
`police-car-taken`.

## The stinger

Laid at three stars and up while he drives anything with tyres but a mobility scooter (a
motorbike too; a horse and trap is not hurt by it), faster than 10 m/s, at 95 to 125 m ahead (within the 130 m an officer on foot is kept about him) on
a straight bit of road his way, in his sight: an officer stood on the nearside verge with it
folded at his feet. His panda is parked on the verge (or the pavement) 6 to 19 m short of it,
every corner off the carriageway, its blue lights going (`Car::blues`): what is seen of it from
100 m off. It goes when the stinger is taken up. Thrown when he is 3 s off (30 to 90 m), in 0.6 s, from the kerb across all
but 2.4 m of the carriageway (7.2 m at most); pulled back in 0.7 s once he is over it or gone
by, after 12 s with him nowhere near, and at once for anybody else coming (the traffic, his own
side's cars): nobody else goes over it. A
tyre that goes over it is holed and goes down over 9 s to 0.9 (`sim/tyres.rs`): with all four
down the top speed and the pull are cut by 55 %, the grip by 60 %, and it pulls to the side that
is lower; it is drawn sat down on its rims. 25 s after one is taken up another may be laid.

## The answer to a fight on foot (the rule `cordon`)

`core/src/sim/response.rs`; scenario `cop-swarm` (and `cop-swarm-off`, the same with the rule
off). Stood fighting on foot at four or five stars the cars used to keep coming (an emptied car
was no longer counted, so another was sent in its place), drive at him until they met the pile,
let their officers out into the next car's doors, and leave twenty or thirty of them in a crowd
round him. With `cordon` on (`rule cordon 0|1`, the page's `?cordon=0`, the dev menu's switch
"Police: a few cars and officers, taking turns"):

- A police car stood within 120 m of him counts against the heat's number of cars (the table
  above) as one chasing him does; no car is sent once the heat's officers are out on foot near
  him (2, 4, 5, 6, 6 by stars; armed response's four on top at five), and a car stood by him keeps
  its officers in while that many are. Past those numbers, an emptied car more than 40 m off and
  an officer more than 30 m off, out of the camera's sight, are taken away.
- A car coming up to him on foot slows as it nears him and stops 12 m off (armed response 20 m),
  or sooner where a vehicle or somebody is in its way; within 60 m of him a car never drives into
  what is in its way (it brakes; within 55 m of him it stands there and lets its officers out,
  further it edges round). Police cars stood near him are moved apart if a knock left them in
  each other. Officers get out where they always did, 1.9 m out from a door, if that is clear,
  else further back, behind or in front, and an officer is never left inside a standing
  vehicle's body.
- Four officers at the most square up to him (the fight has two at a time at him, the others
  waiting their turn beside him); the rest keep a ring 6 to 8.5 m off, each at his own radius,
  walking round him (each his own way, for a while) and keeping apart, facing him, until one of
  the four is down.
- The use key's prompt for a vehicle is not up while he is squared up to a man or, with any
  heat, an officer is within 5 m of him (F still gets him into the nearest vehicle, as before).
  Out of a fight with the police it is as before the rule: up for the vehicle F would take.

`swarm_report` (`cargo test -p chore_core --release swarm_report -- --ignored --nocapture`)
prints the counts below a second at a time for 90 s, at four and five stars, with the rule off
and on.

## Commands

| Command | What it does |
|---|---|
| `stinger lay [m]` | an officer and a stinger on the road `m` m (120) ahead of him the way he faces, thrown at once and kept down for him or not (still pulled in for the traffic, and thrown again) |
| `stinger chase` | one laid now as a chase would lay it (he must be driving fast, the road in sight) |
| `stinger throw`, `stinger pull` | throw it, or pull it in |
| `stinger clear` | the officer and his stinger taken away |
| `stinger hole` | his vehicle's four tyres holed |

## Snapshot fields

`arms`: `cops_truncheon` (officers on foot with a truncheon out), `cops_squared` (of those,
squared up to him), `cops_aiming` (officers on foot aiming a gun), `armed_officers` (armed
response on foot).

`cordon` (`core/src/truncheons.rs`, `Swarm`): `cop_cars_near` (police vehicles within 40 m of
him), `cop_cars_overlap` (pairs of vehicles within 40 m, one of them the police's, whose bodies
are in each other), `cops_near` (officers on foot within 30 m), `cops_in_cars` (officers whose body
is inside a standing vehicle's), `cops_idle` (of those within 20 m, stood still, not at him and not aiming),
`cops_striking` (officers having their turn at him).

`stinger`: `stinger` (`none`, `up`, `throwing`, `down`, `pulling`), `stinger_dist` (him to its
near end, m; -1 none), `stinger_out` (how much of it is across, 0..1), `stinger_lays`,
`stinger_throws`, `stinger_pulls`, `stinger_pulls_for` (pulled in for somebody else),
`stinger_hits`, `stinger_hits_other` (tyres holed, anybody's but his), `tyres_flat` (how far
down his vehicle's tyres are, 0..0.9), `tyres_holed`.
