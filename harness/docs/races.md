# The scooter race routes

`map/src/courses.rs` (the routes: where they go, laid out on the road graph, their checkpoints;
its tests, `courses/tests.rs`, check every route can be ridden), `core/src/races.rs` (who may
ride them, the route shown and its cone gates, the harness's bot). Part of the harness's
reference: `harness/README.md`. Scenarios `race-routes` and `race-routes-all` (a long run: every
route ridden end to end). The race itself (rivals, a start, prizes) is not built yet.

## Who may ride them

The routes are open once he has passed the Pavement Proficiency, at any grade
(`races::passed_proficiency`, one line: `crate::proficiency::passed(sim)`, kept over a save as
`pp=1`), or once the harness has opened them. The harness's `races unlock` and `races lock` are
an override for testing: either holds, passed or not, until the other is given.
Shut, nothing of them is in the town and a route asked for is refused (a toast, `race_refused`).
Open, nothing appears until a route is shown, and then only that route's gates.

## Commands

| Command | Meaning |
| --- | --- |
| `races unlock` | opens the routes, as passing the Proficiency does (passed or not) |
| `races lock` | shuts them, passed or not (an override for testing: the pass itself is kept), and takes down any route shown |
| `race route list` | a toast of every route: its name, key, length, expected time at the scooter's top speed, difficulty (`race_list` has the keys) |
| `race route show <key>` | that route shown: a pair of cones across the pavement at each checkpoint, a double gate at the start and at a sprint's finish; any other route's taken up |
| `race route drive <key>` | shown, and him on a scooter at its start facing along it, and the bot riding it: along the line, waiting for anybody just ahead of him and for a vehicle on the move at a crossing, backing off when stood still against something, every checkpoint in order, every lap, to the finish |
| `race route look <n>` | the harness's camera behind checkpoint `n` of the route shown and above it, looking at its gate, him stood on foot a way behind the camera so the town is made there (`photo off` to stop) |
| `race route stop` | the bot stops (the route stays shown) |
| `race route hide` | the route shown taken down, its cones gone |

The keys: `highstreet`, `prom`, `estate`, `green`, `church`, `grandtour`.

## Snapshot fields

`race_unlocked` (the routes are open to him), `race_list` (every route's key, by commas),
`race_route` (the one shown, `none` if none), `race_cp` (checkpoints passed, in order, of
`race_cps`: every lap's laid end to end, the start the first and the finish the last),
`race_lap` and `race_laps`, `race_bot` (`off`, `riding`, `waiting` for somebody in his way,
`done`, `stuck`: stood still 25 s), `race_t` (seconds since the bot set off), `race_dev` (the
farthest the bot has been off the line, metres), `race_wait` (seconds it has waited for people
and traffic: a busy route shows here), `race_markers` (its cones still standing where they were
put), `race_len` (the length ridden, every lap), `race_expect` (the expected time, seconds, at
`sim::scooter::MAX`), `race_refused` (routes asked for while they were shut).

## The routes

Written in the town's terms in `courses::COURSES`: along a named road's pavement on one side
between two points (`Way::Pave`), or straight through points over open ground and the
promenade (`Way::Open`). Each run is the road's centre line set off to its pavement (the middle;
a main road's a little nearer the kerb, an estate's nearer the back), and meets the next where
their lines cross: a corner turned on the pavement, or straight over a side road's mouth at a
junction, the only places a route crosses a carriageway. Checkpoints (4 m radius) stand at the
start, at every corner and every 180 m or less along a straight, never in the road.

`cargo test -p chore_map --release courses` checks every route half a metre at a time over what
the map lays (`footing::at`) with the tiles along it built: no carriageway but at a junction
(not a roundabout's or a dual carriageway's), no sands, water, private plot, gated site
(scrapyard, works, docks, farm, school, cemetery ...) or closed area (allotments, car parks,
pasture), nothing solid within 0.35 m, no step over 0.2 m in half a metre, nothing steeper than
1 in 6; the checkpoints in order on the line. `the_checks_find_what_cannot_be_ridden` shows the
checks bite. `chore_core`'s `every_route_takes_as_long_as_its_kind_should` checks each route's
expected time against its kind's band at the tuned scooter's top speed (a sprint 45 to 90 s, a
run one to four minutes, the tour three to five).

`cargo test -p chore_map --release race_pictures -- --ignored --nocapture` prints the routes and
draws them over the town, `harness/out/roads/races.png`, and each closer with its numbered
gates, `races-<key>.png`.
