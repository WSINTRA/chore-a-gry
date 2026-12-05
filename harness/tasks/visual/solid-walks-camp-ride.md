# Plan: staged walks into walls (A), walk-through camp props (B), the long ride to the camp (C)

Nothing was built, run or changed. Everything below comes from reading code, scene files, the backlog and the existing playthrough logs in `/Users/Apple/Development/3d_game/heatwave/harness/out/playthrough/gpu-1/` (batch of 2026-11-24, so an older map and build). All paths are under `/Users/Apple/Development/3d_game/heatwave/`.

## 1. Diagnosis

### A. Sophi and the column (scene 09, cut `exchange`)

**The scene.** The screenshot is `story/scenes/09-the-exchange.txt`, cut `exchange`, the shot at line 132 (`66 shot 6 wide on sophi from camlow`). The same camera is in `harness/out/playthrough/gpu-1/09-the-exchange/frames/t00521.jpg`. Sophi has two cues: line 121 `47.5 move sophi to pass walk` and line 133 `66.1 move sophi to out walk`.

**How staged people move.** `core/src/story/director/cut.rs:529-610` (`move_actors`):
- A `move` cue only sets a target and a speed (`cut.rs:121-131`). There is no route: each frame the actor steps straight at the mark.
- For non-player actors more than 2 m from the mark, the step is pushed out of solids with `World::collide_circle` (radius 0.3). Only if still inside a solid do they stay put (`cut.rs:570-572`).
- The speed handed to the animation is always the asked speed (`cut.rs:573`, `600-603`), so the legs walk at full rate whatever progress is made.
- There is no stall check, no timeout and no teleport. A skipped cut fast-forwards 30 s through the same code (`cut.rs:316-324`, `523`), so a blocked actor stays blocked.
- Ladjo has no collision at all in his own cut moves (`!player` at `cut.rs:570`): he walks through anything.

**Why she ends at the column** (geometry from `map/src/docks.rs` and `map/src/town/docks.rs`, warehouse frame):
1. First move: mark `sophi` (7.0, 9.6) to `pass` (-2.6, 9.5), due west. The pallet `PALLETS[3]` at (2.0, 9.6), half 0.6 by 0.5, has a collider (`town/docks.rs:390-393`) square on that line. She meets its east face at about x = 2.9 and is pushed straight back each frame. She treads on the spot from about 51 s to 66 s and never reaches `pass`.
2. Second move, to `out` (-3.5, 22), south-south-west. She slides off the pallet, meets the south wall's collider near x = 1.7, and creeps west along it at a third to a half of walking speed, facing into the wall with her legs at full walk.
3. The blue stanchion at x = 0 (`town/docks.rs:308-315`) is drawn with `cbox`, which draws only (`map/src/town.rs:616-624`); it has no collider. She passes through it. The screenshot catches her at that point.

**This also explains an open finding.** P65's worst item (`harness/tasks/playthrough/staging.md:167`: both of Sophi's lines "over an empty wall, only a sliver of a shoulder") is step 1: she is not at `pass` for the hug. P66's "the lad stands inside Ladjo" in the same cut is separate (no person-to-person spacing) and is not in this plan.

**Confidence.** High on the mechanism (code). Fairly high on the exact route (worked by hand from the numbers, not run). Not determined without a run: her exact position per second, and whether she clears the bay before the cut ends.

**How wide.**
- 19 `move` cues in 9 scenes (01, 03, 04, 06-the-horse-fair, 09-the-exchange, 09-the-horsebox, 11-the-viaduct, 12-home).
- The same straight-line walker also serves `put` when in view (`director.rs:743-750`), `follow` stages (`stage.rs:530-538`), the walk-off after a fight (`director.rs:966-980`), and Abraham leaving for the camp (P58).
- Existing tests cover only standing inside a wall: `no_scene_starts_its_people_in_a_wall` and `nobody_stands_in_a_wall_on_the_market_or_the_green` (`core/src/story/director/tests.rs:1661-1711`). Nothing checks a walk's route or progress.
- `core/src/story/check.rs:440` checks only that marks exist.

**Reusable path-finding exists.** `Sim::clear_way` (`core/src/sim/way.rs:20`) is an A* over a 0.5 m grid of `World::blocked`. It finds doorways and gates, is tested on this very warehouse (`out_of_the_store_room_by_its_door`), and so far is used only by the harness driver (`sim/moves.rs:1180`). It reads only `self.world`. Townsfolk use a short feeler, `Sim::steer_clear` (`sim/people.rs:974`), which is not a route.

### B. The camp on the moor

**Main cause: a tile edge, not missing footprints.**
- The camp is the place kind `hide` (`map/src/town/places/hide.rs`), built by `map/src/town/camp.rs`. Its point in `map/data/network.txt:281` is (-2556, -1566).
- Tiles are 80 m (`map/src/grid.rs:5`). The point is 4 m inside the west edge (x = -2560) of tile (-29, -17).
- A collider belongs to the tile its middle is in. `keep_own` (`map/src/town/graph.rs:73-81`, called at 158) drops the rest, expecting the neighbour to rebuild the place and keep its share.
- The neighbour only rebuilds a place with a site (`half > 0`) or a kind with `reach > 0` (`graph.rs:173-180`). `hide` has `half: 0` (`map/src/roads/sites.rs:99`) and `reach: 0.0` (`PlaceKind::PLAIN`). Only `farm` (60) and `spire` (10) declare a reach.
- So everything the camp builds west of x = -2560 is drawn but has no collider. The fire is at about (-2564, -1570) (mark `fire`, and the `photo` lines in `harness/scenarios/ending-camp.hw`), so that is nearly all of it.

**Every prop at the camp** (`map/src/town/camp.rs`):

| Prop | Collider in code | In play |
| --- | --- | --- |
| Two bow-top wagons (`wagon`, 151-159) | yes | dropped at the tile edge |
| Three log seats (`hearth`, 140-146) | yes | dropped |
| Harness rail (239-268) | yes | dropped |
| Wood pile and block (271-296) | yes | dropped |
| Milk crates (299-306) | yes (bottom crate) | dropped |
| Caravan drawbar (235) | yes | dropped |
| Tethered cob at local (-21, 15.5) | yes (`town.rs:1604`) | dropped, unless `animals.rs:764` `tether_boxes` re-adds it at run time (not determined) |
| Caravan body (234) | yes | borderline: its middle is within about a metre of the edge |
| Tethered cob at local (2, -16) | yes | kept |
| Hearth: stone ring, fire, kettle iron and kettle (107-138) | none | walk-through |
| White plastic chair (309-325) | none | walk-through |
| Water carrier (328-333) | none | walk-through |
| Gas bottle (336-341) | none | walk-through |
| Washing line and its two poles (`town.rs:933`) | none | walk-through |

The other camp, on The Green (`places/camp.rs`, `town.rs:1563-1579`), is well inside its tile and its wagon and hearth are solid.

**Confidence.** High on the mechanism. This kind of bug has happened before: the comment at `graph.rs:181-183` describes a bridge parapet that "was nobody's". One `tp` and a walk in the game would confirm it.

**How solids are declared.** There is no footprint field. Each builder calls `g.coll` or `g.gcoll` (`map/src/town.rs:611-634`: an axis box, or an angled box for a free frame) or pushes a `Collider` by hand, next to its drawing calls. `g.cbox` draws only. Loose props (`PropKind`, `map/src/world.rs:252-316`) carry a radius and are handled by the simulation.

**Width of the gap elsewhere.** Not countable by reading; the tests in the tasks will list it. Known already:
- Warehouse: stanchions, bay and door jambs, and the pallet truck (`town/docks.rs:252-263`, `308-315`, `395-396`) are draw-only.
- Any of the roughly 40 spot-built places near a tile edge could have the camp's fault.
- The building site, docks yard, farms, market and the greens could not be judged without the audit.

### C. The ride to the camp

**Where it occurs** (measured from `harness/out/playthrough/gpu-1/07-the-approach/log.jsonl` and `12-home/log.jsonl`; the harness driver trots throughout and never canters):

| Occurrence | Stage | Distance | Time |
| --- | --- | --- | --- |
| 07-the-approach, The Green to the gate below the mast | `moor` (`07-the-approach.txt:79`) | 2,744 m | 500 s |
| 07, the lane down to the camp | `camp` (line 94) | 751 m | 140 s |
| 12-home, the lane again | `drive` (`12-home.txt:59`) | 758 m | 138 s |

- In 07 that is 640 s (10 min 40 s) of holding forward, with two short on-foot patrin stages (13 s and 31 s) and 18 s of narration between the two legs.
- The `moor` leg is about 1.6 km through town in 290 s (busy: over 100 cars and about 40 people in the counts) and about 1.15 km of country in 210 s, of which Viaduct Road alone is 836 m in 149 s (about 20 cars, a handful of people).
- The story makes the player ride to the camp twice (07 in full, 12 the lane only). The return after 07 is not played (08 starts by teleport).
- 09-the-horsebox sends Sophi to the camp in a van (`ride box campedge`); there is no local run of it, so it is not measured.
- `docs/STORY.md:233` promises "free roam from the camp" after the ending; every trip to town and back is then about 3.5 km each way.

**Speeds** (`core/src/sim/cars.rs:57-62`, `1046-1076`):
- Walk 1.8 m/s; trot 5.6 m/s, sustained; canter 9.7 m/s while "wind" lasts.
- Wind lasts 9 s (13 s with the feed kit) and refills in 16 s (10 s with the harness kit).
- Best sustained average with perfect wind management is about 7.1 m/s (7.9 with both kits). A skilled player could do 07 in roughly 8.3 minutes; one who just holds forward takes the measured 10.7. A human's time was not measured.
- There is no gallop.

**What exists already.**
- Space skips cuts and actions (`stage.rs:772`, `docs/story/actions.md`).
- The dip to black with a clock move (`core/src/story/director/dip.rs`).
- The `passenger` verb, where someone else drives (`core/src/driven.rs`, used in 06 with Sophi's van).
- The traffic ride-along (`core/src/ride.rs`: he sits beside an AI driver going its own way; greetings only).
- Sleep at the varder (`bed.rs`).
- There is no fast travel and no skip for a ride.

**Intent.** `docs/STORY.md:185` gives beat 7's play as "a long drive with the trap over Skelby Moor; reading patrin to find the hidden lane", and line 233 gives beat 12 as "the last drive, unhurried". Shortening either is a story choice.

**Related open finding.** P75 (`harness/tasks/playthrough/light.md:100`): "the drive home at 05:00 is black". Part of the tedium of 12's drive may be that there is nothing to see.

## 2. Options and recommendations

### A

1. **Route the walk (recommended).** One walker used by every staged walk: plan with `clear_way` when the target is set, follow the waypoints, walk the last 2 m straight as now (marks in doorways).
   - When the way is a straight line the positions must be identical to today, so every other cut is unchanged.
   - Elsewhere it changes Abraham's walk-off, `put` walks in view, the fight walk-off, and Ladjo's own cut walks (which gain collision for the first time).
2. **Stop, do not tread (recommended with 1).** If an actor makes less than 0.3 m of progress in 1 s, re-plan once; if still blocked, set speed to 0, face the target, and push one line to the director's `errors`. Every generated `story-*.hw` already expects `story_errors == 0`, so every scenario becomes a detector.
3. **Validate at build time (recommended, lands first).** For every `move`, `put` and `follow`: the target mark is not inside a solid, a clear way exists from where that cast was last placed, and the way's length at the cue's speed fits before the cast's next cue. Failures name the scene file and line.
4. **Per-scene patch only** (move the pallet or the `pass` mark): fixes 09 and nothing else; the warehouse dressing would break it again. Not recommended alone.

**What runs with no game.** Options 2 and 3 are core tests. Option 3 can also be called from the `story_pipeline` test that `harness/remote.sh story` runs (`remote.sh:125`), so `node harness/story.mjs --no-build --no-run` prints it. The text checker `check.rs` cannot do it by itself: it has no map.

### B

1. **Tile-edge rule and test (recommended first).** No solid thing a builder emits may be dropped by every tile. A map test using the existing recording `layers::raw` (`map/src/town/layers.rs:69`) lists each dropped collider by place kind and distance. The fix for each offender is a `reach` on its kind (`hide`: 40), as `farm` does.
   - Alternative single rule: every spot place is rebuilt by tiles within a default reach (say 48 m), with the test asserting no builder exceeds it. No per-kind line, but more tile-build work near heavy spots (pier, spire); measure on the Studio before choosing.
2. **Footprint rule and audit test (recommended).** Anything drawn standing on the ground, taller than 0.45 m and at least 0.25 m across, must block a walker at its middle, unless drawn inside an explicit walk-through scope (washing, bunting, grass, litter, poles thinner than 0.1 m).
   - The test clusters each tile's drawn geometry per layer and asks `World::blocked`.
   - It lands with a line-per-offender list (the same shape as the `.told` goldens, so branches merge) that may only shrink, and is burned down place by place.
3. **Per-prop colliders at the camp only:** needed anyway for the hearth, chair, water carrier and gas bottle, but it would not have caught the tile edge.

**What solid props change elsewhere.**
- The trap and cars collide with the same boxes. The lane's end and mark `campedge` are about 25 m east of the fire, inside the tile whose solids already work, so the way in is unaffected (check with `moor-camp`).
- Loose horses avoid `blocked` targets (`animals.rs:540`); the cobs on the ridge are 60 m away.
- Staged walks at the camp (07, 09-the-horsebox, 12) will meet wagons and logs that are not solid today. So A's validation must be in place before B's fix lands.
- By hand, marks `stand`, `sophicamp` and `abseat` clear the log seats by about 0.8 m.

**Design against the refactor.** All of B is in `chore_map`; nothing is added to `Sim`. The walker in A is director state (a struct on the actor, in a file of its own). It needs only `&World`, so `clear_way` should become a function of the world with `Sim::clear_way` a thin wrapper: one entry point, with the route, re-plan and stop rule hidden behind it.

### C (choices for the author; none is decided)

| Option | What it does | Effect on time | Cost and risk |
| --- | --- | --- | --- |
| C1 "Ride on" for a journey already made | Hold a key when mounted with a known destination; dip to black, clock moves on by the trot time, arrive mounted | Town to camp 640 s to under 10 s in free roam; 12's lane 138 s to under 10 s if allowed there | Reuses the dip and clock; no story content. In 12 it would cut "the last drive, unhurried" |
| C2 Hold-to-skip on the first journey too | Same machinery, no "made before" condition | 07: 640 s to under 10 s | Skips the beat STORY.md calls the play of beat 7 |
| C3 Wind lasts on the open moor road | Outside town on lanes and tracks, wind drains slowly or not at all | Viaduct Road, Raven Howe Road and the lane (about 1,840 m): 328 s at trot to about 190 s at canter; 07 total 640 s to about 500 s | A feel change: needs a toggle and a baseline; in-town paces must be identical |
| C4 Things to see and hear | Only what exists: sheep, hares, loose cobs, weather, the mast, the day clock; fix P75's black 05:00 | None | Placement only; no new story |
| C5 Shorter leg by staging | End `moor` at the town's edge and dip to the moor top | Up to about 290 s off 07 | Changes the scene's staging |
| C6 Someone else drives, with talk | The `passenger` verb on the trap | The idle time becomes dialogue | Needs new lines; 07 says Abraham "got a lift" and is already at the fire; in 12 Sophi says "I'll walk" |

**Recommendation.** C1 for free roam after the ending, plus C4 (starting with P75). These change neither story nor feel. C3 is offered as a toggled experiment. C2, C5, C6 and using C1 inside 12 are author questions (section 5).

## 3. Tasks, in order

Each is one commit. Heavy work goes through `harness/remote.sh` on the Studio. Start after the `Sim` refactor and `Player::mount()` land.

**T1. Tile-edge test (test only).**
- Files: `map/src/town/graph/tests.rs`.
- Shows it: the test's own list; scenario `moor-camp`.
- Fixed when: the test exists and its failure lists the `hide` colliders (wagons, logs, rail, wood pile, crates, drawbar) and any other kinds. Land it with the list recorded as known.
- Goldens: none. Must not change: any tile.
- [x] Done: `map/src/town/solid_tests.rs`, `no_solid_thing_is_dropped_at_a_tiles_edge` (a file of
  its own beside the tile goldens' helpers rather than `graph/tests.rs`), over `town_tiles()`;
  the list `map/src/town/solid_edge.txt`, 711 lines when it landed: 359 `furniture` (the
  Front's: tiles 5,*), 251 `country`, 42 `front`, 34 `areas`, 12 `site docks`, 11 `site hide`
  (the camp: both wagons, the three log seats, a crate, the rail, the wood pile, the caravan's
  body and drawbar, the cob at local (-21, 15.5)), 1 `site chippy`, 1 `site postoffice`.

**T2. Staged-walk validation (test only).**
- Files: `core/src/story/director/tests.rs` (new test `every_staged_walk_has_a_clear_way`), a small helper the `story_pipeline` test also calls, `docs/STORY_PIPELINE.md`.
- Shows it: `story-09-the-exchange`.
- Fixed when: it reports `09-the-exchange.txt:121` (sophi to pass, pallet in the way) and whatever else it finds, each with file and line. The count is the baseline.
- Goldens: none.
- [x] Done: `core/src/story/director/walks.rs` (`staged_walks`, which the story pipeline prints
  as warnings) and the test, held to `core/src/story/director/walks.txt`. Baseline 4: `01-out:171`
  ladjo to busdoor unroutable; `09-the-exchange:121` sophi to pass blocked (the pallet);
  `09-the-horsebox:192` sophi to boxeast blocked (the home cob's tether box on The Green);
  `11-the-viaduct:154` ladjo to walkaway blocked (a parapet). Cuts' `move`s only (not `put` or
  `follow`).

**T3. The walker.**
- Files: new `core/src/story/director/walk.rs`; `cut.rs` (`move_actors` calls it); `core/src/sim/way.rs` (`clear_way` takes `&World`); `docs/story/cuts.md`.
- Shows it: `story-09-the-exchange` (shots 11 to 13), `story-07-the-approach`, `story-12-home`; `node playthrough.mjs --scene 09-the-exchange`.
- Fixed when:
  - a new headless test, run over every scene's cuts, finds no actor with a live walk cue moving less than 0.3 m in any 1 s;
  - Sophi is within 0.5 m of `pass` at cut time 57 and south of the bay line by 72;
  - T2 reports zero unroutable walks.
- Goldens: none expected (no snapshot field added). Contact sheets of 09 change; re-record `story/looked.txt` for 09.
- Must not change: any cut whose walks are unobstructed (assert identical positions when the way has two points); the player's movement in play.

**T4. Stop and face when blocked.**
- Files: `walk.rs`, `cut.rs`.
- Shows it: a test that puts a wall across a walk.
- Fixed when: a blocked actor has speed 0 within 2 s, faces the target, and `story_errors` is 1 in that test and 0 in every `story-*.hw`.
- Must not change: P58's test.

**T5. Camp tile edge.**
- Files: `map/src/town/places/hide.rs` (`reach`), and any other kind T1 listed.
- Shows it: `moor-camp`, `ending-camp`, new `camp-solid.hw` (see T6).
- Fixed when: T1 lists zero; T2 still passes for 07, 09-the-horsebox, 12-home and 12-the-papers.
- Goldens: the tile goldens for the camp's west neighbour, if it is a golden tile (`map/src/town/places/tests.rs`): its reach now holds colliders. Say so in the commit.
- Must not change: what is drawn; the trap's way in to `campedge`.
- [x] Done: `hide` has `reach: 40.0` (the camp reaches 27 m from its point), so tiles
  (-30,-17), (-29,-18) and (-30,-18) build it too and keep their share; T1 lists no `site hide`
  line (700 left). The cob on a tether west of the edge: its box is now the west tile's, and
  `Sim::tether_box` (`core/src/sim/verbs.rs`) looks for it in the tile its middle is in, not
  the tile that built the horse (it was put back there each frame, where nothing asks). Not a
  golden tile either side: no golden moved. No `graph.rs` change.

**T6. Camp props that never had a footprint, and the scenario.**
- Files: `map/src/town/camp.rs` (hearth as a low box of about 0.7 m, chair, water carrier, gas bottle; washing marked walk-through); new `harness/scenarios/camp-solid.hw`; a core test that walks Ladjo at every camp collider from four sides.
- Fixed when: in `camp-solid` and the test he is never inside any camp prop's footprint (`humans_in_walls == 0`, position checks); the `kindle` action at the fire still plays in `story-07`.
- Goldens: the camp tile's `site hide` line.
- Note: P69 (placeholder chair and crates, open) will replace some of these; whoever does P69 keeps the footprints.
- [x] Done: the hearth a low wall round its ring of stones, four boxes 0.5 m high on a square
  2.36 m across, hollow (a 0.7 m box over the fire hid it, and Abraham behind it, from 07's
  `firecam` shot: `the_story_cameras_have_their_peoples_heads_in_the_picture`; the kettle
  iron's upright, a rod, is not solid), the chair, the water carrier and the gas bottle boxes of their own, the
  stacked milk crates' box as high as the two; the washing and its poles walked through. Tests
  `sim::camp_tests::everything_at_the_camp_is_solid` (each named thing and both tethered cobs,
  with the animals about) and `he_walks_at_everything_at_the_camp_from_four_sides_and_never_into_it`
  (every solid thing within 30 m, four sides, two seconds each); scenario `camp-solid` (each
  thing from two clear sides, straight at the middle of a side of its box so that he does not
  slide off round it, its steps made by the ignored test `camp_solid_steps`). Story-07 has
  no `kindle` (its fire is the prop `campfire`; `act kindle` is 02's, at The Green's camp, which
  is untouched).

**T7. Footprint audit test with its list.**
- Files: `map/src/town/graph/tests.rs` or a new `map/src/town/solid_tests.rs`; a walk-through scope in `map/src/town.rs` (recorded in tests only, like `layers::mark`); the list file beside the tile goldens.
- Fixed when: the test passes against the recorded list, and the camp has zero entries.
- Goldens: none.
- [x] Done: `map/src/town/solid_tests.rs`, `whatever_stands_drawn_is_solid`, over
  `town_tiles()`: each tile's drawn points (solid, gloss, near and textured geometry, not the
  ground's or the roads' layers) on a 0.25 m grid, a square standing where something drawn rises
  from within 0.3 m of the ground to over 0.45 m; joined squares 0.25 m and more across both
  ways must have a box in them or within 0.2 m (a door on a wall passes). The walk-through scope
  is `layers::through` (washing on its line and its poles, `Gen::washing`). The list
  `map/src/town/solid_drawn.txt`, 4524 lines when it landed: 4029 `plots` (most 1.9 m high:
  the council semis' back-garden fences, built `solid: false`, and their garden sheds, which
  have no box), 127 `country`, 75 `structures`, 68 `front`, 56 `site power`, 48 `site farm`,
  22 `site enginehouse`, 15 `site busstation`, 12 `site market`, 11 `site pub`, 11 `areas`,
  8 `furniture` and a few each of the other sites; none at the camp (`site hide`: asserted).

**T8. Burn the list down, one place per commit.**
- Order: warehouse structure (stanchions, jambs, pallet truck: after the warehouse dressing plan, see section 4), then building site, docks yard, farms, market, the greens.
- Shows it: `warehouse`, `newbuild`, `docks`, `farms`, `people-places`, `green-horses`.
- Fixed when: that place's lines are gone; `the_guards_paths_keep_clear_of_the_racking_and_the_pallets`, `traffic-traps`, `townsfolk` and T2 still pass.
- Goldens: that place's site line.
- Must not change: guards' rounds, parking, traffic.

**T9. C4, things on the road; P75 first.** Scope is set by the author's answer. Shows it: `moor-camp`, `story-12-home`. No mechanics.

**T10. C1 "Ride on" (if chosen).**
- Files: a new feature file of its own (state in its own struct, one line in `feature.rs`), using `dip.rs`, the clock and `Player::mount()`; `harness/docs/`; a new `harness/scenarios/ride-on.hw`.
- Fixed when: from The Green with the camp known, hold-to-arrive takes under 10 s and he is on the trap at `campedge` facing in; not offered before `approach.camp` is set; not offered with heat or in a chase.
- Goldens: one new line in the HUD or page `.told` for the prompt (name its channel in the same commit).
- Must not change: any story scene's stages unless the author says so.

**T11. C3 moor wind (if chosen).**
- Files: `core/src/sim/cars.rs`; `core/src/compare.rs` (a new `Rule`, with `?name=0` in `executor-wasm/main.js` and `dev.js`); new `harness/scenarios/moor-ride.hw` timing gate to camp.
- Baseline first: record trap speed traces in town (`trap`, `mount-trap`, `feel`), which must be identical before and after; `a_horse_has_paces_not_a_throttle` unchanged.
- Fixed when: with the rule on, the gate-to-camp lane takes at most 85 s holding sprint (140 s now at trot); with it off, the time is as now.
- Goldens: none in town.

### D. Through the car to its door (reported by the author, 2026-12-03)

Playing the live build the author saw glitches getting in and out of vehicles: "sometimes Ladjo
would ghost through a car to get to the other side before entering". Not yet reproduced or
measured. Guess, to be confirmed: the walk to the door goes straight to the door's place and the
car's own body is not an obstacle to it.

- [x] **T-D1 See it.** A scenario that stands him at eight points round a parked car (and a van,
  the trap, a bike) and asks to get in from each; a measure of how far his body is inside the
  car's footprint on the way to the door and on the way out. Nothing changes in play. Done when
  the fault shows as a number, by vehicle and side.
  Done: `harness/scenarios/doors.hw` (`goto round <k>`; snapshot `board_in`, `board_out`,
  `board_by`) and the test `sim::doors::tests::he_walks_round_a_vehicle_to_its_door_not_through_it`
  (every kind, eight points, printed with the rule off and on). Without the rule: on open ground
  the cars were already walked round (0); the bus 1.44 m through itself (its one door is on its
  near side whichever side he came from), a sedan with a van at its door 0.32 m into the van, a
  sedan that pulled up as he walked 0.27 m into it, a tractor's trailer 0.06 m.
- [ ] **T-D2 He walks round.** The walk to a door goes round the car's footprint (the walker of
  task A, `Sim::clear_way`, if it serves; otherwise by the nearer end of the car), and where he
  is put getting out is clear of the car and of what stands beside it. Behind a `compare.rs`
  rule; the mount animations' animq numbers no worse. Done when T-D1's measure is zero and the
  author has played it.
  Built, to be played: the rule `doors` (`core/src/sim/doors.rs`): the nearer door by the walk
  round (the driver's unless the passenger's is 1.5 m shorter: he slides across), the path round
  the footprint's corners the shorter way, a door blocked by a wall or another vehicle not
  chosen, the way made again if the car moves, and getting out on the side that is clear. All
  three measures 0 with it.


## 4. Overlap with the two other plans

**Warehouse dressing and lighting.** This plan needs from it:
- Every new prop comes with a footprint, or is drawn inside the walk-through scope.
- No prop on the lines sophi to pass to out, lad1 to grab1, lad2 to grab2, or inbay to stop in 09.
- No prop on 10's marks, or on the guards' paths in `docks.rs` `NODES`.
- After dressing, T2 and the guards' path test are re-run.
- If it moves `PALLETS[3]` (2.0, 9.6), that also clears Sophi's line, but T3 is still wanted.

**Phone box close-up (scene 08).** Lighting only, in `webgpu/`. No overlap, unless it moves 08's marks, which T2 would then check.

**Order.**
1. T1 and T2 (tests only; safe at any time).
2. T3 and T4.
3. T5 and T6.
4. T7.
5. The warehouse dressing plan (its props checked by T7 and T2 as it lands).
6. T8, warehouse first.
7. The phone-box plan, at any point.
8. C tasks last, after the author's answers.

## 5. Open questions for the author

1. **Which ride enhancements do you want?** "Ride on" after the first time (C1); a skip on the first ride too (C2); a canter that lasts on the moor road (C3); more to see and hear, including fixing the black 05:00 drive (C4); a shorter first leg (C5); someone driving with talk (C6).
2. Is the long drive in 07 itself the beat (STORY.md: "a long drive with the trap over Skelby Moor"), or may it be cut down or skipped on a first play?
3. In 12, is "the last drive, unhurried" to stay unskippable, or may "ride on" be offered there?
4. C6 needs new lines and changes who is on the trap (07 has Abraham already at the fire; in 12 Sophi walks). Do you want to write that?
5. Should the camp fire be solid (he walks round it), or stay walk-through with only the stones and kettle iron solid?
6. When a staged character cannot reach a mark in play, should they stop and face it (proposed), or be put there once off camera?
7. After the ending, should free roam start with "ride on" already available both ways between the camp and The Green?

### Critical Files for Implementation
- /Users/Apple/Development/3d_game/heatwave/core/src/story/director/cut.rs
- /Users/Apple/Development/3d_game/heatwave/core/src/sim/way.rs
- /Users/Apple/Development/3d_game/heatwave/map/src/town/graph.rs
- /Users/Apple/Development/3d_game/heatwave/map/src/town/camp.rs
- /Users/Apple/Development/3d_game/heatwave/core/src/sim/cars.rs
