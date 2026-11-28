# Playthrough: Things vanishing, popping and jumping in view

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P5 The cob and trap vanish in view when the cob job ends (02).** `gpu-1/02-the-green` 4:07
  (`frames/t00246.jpg`, `t00247.jpg`) and `gl-1/02-the-green` 4:07: the drop-off ring is on Garth
  Road short of The Green; a second after "Get down" cob and trap are gone in front of him, he is
  55 m from Maureen, and "You found him, then" is said with no cob there (`gl-1/02-the-green/ev/e002822.jpg`).
  In `continuous-try1` 11:03 the same with him still on the trap (`frames/t00663.jpg`). The class
  of the old vanishing horse. Likely `core/src/jobs.rs` (gry job end), `core/src/animals.rs`,
  `core/src/story/director/sight.rs`. Fixed when: the cob and trap stay until out of sight and the
  cob is at The Green for the talk.
  Done: `job_paid` no longer removes the gry (and fair) job's trap: he gets down, it stands where
  he pulled up and goes once out of sight (`Jobs::left`, `Sim::job_leave`); the cob is back on
  his tether only after that. `fix-handover-3/02-the-green` 4:09 (`frames/t00249.jpg`): Garth
  Road, "Tell Maureen 60 m", down beside the cob and trap, which stay; also
  `fix-handover/02-the-green` 4:06-4:08 (`t00247.jpg`, `t00248.jpg`), 4:40-4:56 the talk.
- [x] **P6 Traffic drives into the standing cob and trap and into him; the job horse is lost.**
  `gpu-1/02-the-green-try1` 4:44-5:02: a car hits him (hp 100 to 93), a saloon drives into the
  standing cob and trap (shafts through its bonnet) and knocks him down, and cob and trap disappear
  (`frames/t00284.jpg`, `t00299.jpg`, `t00302.jpg`); a passing horse and trap drives through him at
  6:38 (`t00398.jpg`). Likely `core/src/sim/cars.rs` (avoid traps and people in the road),
  `core/src/animals.rs`. Fixed when: traffic stops for a standing trap and a man beside it.
  Done: drivers look for a vehicle ahead along its length (a trap's horse is its nose), and the
  6 s give-up at a jam never takes them into somebody in the road or a vehicle stood still with
  nobody driving it (`car_ai`; test `traps_join_the_traffic_and_cars_sit_behind_them`). No
  `joblost` in `fix-handover/02-the-green` or in 02 of `fix-handover/continuous`.
- [x] **P7 The hour jumps in view when one scene follows another.** `continuous-try1` 6:34 (01 to
  02, 8.5 to 9.5: his shadow swings between frames, `frames/t00394.jpg`), 11:55 (9.5 to 13), 18:37
  (13 to 17.5); worst at 26:27-26:28 in `continuous`, 05 to 06: evening sun to flat morning in the
  same shot, one second apart (19.5 to 8.0, `frames/t01587.jpg`, `t01588.jpg`), and at plain cuts
  04 to 05, market day to the fair (8 to 15) and the fair to 07 (15 to 7.5). Likely `core/src/story/director.rs` (a follow-on scene's `time`). Fixed when: the
  hour changes behind a fade, a cut or out of sight, or eases.
  Done: a scene that follows on at another hour, or with `start <mark> teleport`, begins under a
  dip to black (`story/director/dip.rs`): the hour is set at black; a stage's `clock` waits for
  the next cut or dip (an hour or more has its own). `fix-handover/continuous`: all 15 hour
  changes from 01 to 12-the-papers fall inside a fade (e.g. 27:00 05 into 06,
  `frames/t01619.jpg` evening, `t01621.jpg` black, `t01623.jpg` morning).
- [x] **P8 03's ride stage teleports him 190 m onto the trap.** `continuous-try1` 16:58: after the
  work he is on Gorse Avenue; when `shops` starts he is sat on the trap at The Green in one frame
  (`frames/t01018.jpg`) (the scenario's `story mount cart`; a player would have no way there but
  the walk, and nothing says so). The trap is drawn by another horse while the recovered cob
  grazes beside it (`t01022.jpg`). Likely `story/scenes/03-graft.txt` (where `shops` starts),
  `core/src/story/director.rs`. Fixed when: the stage asks him to go to the trap, or begins where it is.
  Done: a ride stage with him off its vehicle first asks him to get up on it (a `Mode::Enter`
  stage, the marker on the trap); the playthrough walks to it and presses F instead of `story
  mount`. `fix-handover/03-graft` 4:29-5:28 (walked 287 m to the cart, got up, rode on: no jump).
- [x] **P9 Cast left on a vehicle across a hand-over pops off it.** `continuous-try1` 18:49: Garbo
  stays seated beside Ladjo on the trap through 04's opening narration, then appears standing on
  the pavement in view (`frames/t01129.jpg`). In the scene itself Garbo stands inside the trap's
  body (`gpu-1/03-graft/ev/e003535.jpg`, P15). Likely `core/src/story/director.rs` (cast at scene
  end), `director/sight.rs`. Fixed when: 03's cast leaves out of sight.
  Done: under the hand-over's dip everything the last scene left goes at black (`clear_left`).
  `fix-handover/continuous` 19:07 Garbo with him at the trap (`frames/t01147.jpg`), 19:12 04
  under way, Garbo gone, Ladjo still on the trap (`t01152.jpg`); test
  `the_last_scenes_people_go_under_the_dip`.
- [x] **P10 Traps pop in and out near him.** The log's horse and trap counts change at once with one
  within 60 m in most runs (`01-out` 0:10, `02-the-green-try1` 5:51 x9, `07-the-approach` 9:42-10:35,
  `08` 4:44, `09` 0:39 x4, `10` 2:11 x7); the frames show most leave the frame edge first, so
  check each with the video. Trees pop in at mid distance on Viaduct Road in 07 (8:33,
  `frames/t00513.jpg` vs `t00514.jpg`), and stand in the lake. Likely `core/src/animals.rs`
  (ambient traps despawning near), `map/src/town/dress.rs` (tree LOD). Fixed when: `popin`
  findings for traps are gone from the report.

  Done: traffic (and its horses and traps) comes on only out of sight; the snapshot's
  `trap_pops` counts traps coming or going where the drawn camera could see them, and the
  playthrough reports that instead of the count with one near (which a trap 260 m off going set
  off). `in_sight` reads the camera the frame was drawn from (`Sim::view`). Test
  `traffic_comes_on_out_of_sight`; `fix-handover-3` has no trap `popin`. Not this rule, left as
  it was: the trees popping in on Viaduct Road (07) are the town's tree detail (`town/dress.rs`).
- [x] **P57 The horses at The Green go from 10 to 2 at once with him 59 m away.** Batch `intD`,
  `continuous` 54:17, driving north up Garth Road at dusk past Number 31.
  **Done (nothing went at The Green).** Cause: the log's `horses` counts every horse in the
  loaded tiles. At that frame `cells` went from 100 to 95 as he crossed z = 0 and the row of tiles
  at z 400 to 480 was dropped, 440 m behind him: Cob Close's loose cobs and the Fair Field's five.
  `horse_dist` stayed 59 m (the cob on The Green) and The Green's two stayed. Horses are drawn
  only within 210 m (`HORSE_VIEW`) and tiles go past 400 m, so none went in view. The finding was
  the tool's: it took a whole-town count changing with a horse 59 m off for a pop. Fix: the game
  now watches what comes, goes or jumps within 80 m of the camera in sight itself (`pops`,
  `pop_last`, `core/src/sim/pops.rs`), and the playthrough reports that, not the counts.
  `horses_near` (within 100 m of him) is for scenarios. Tests
  `the_horses_on_the_green_stay_while_he_is_about` (stood 60 m off, then two laps 40 to 80 m
  round them at dusk: the same two horses throughout, no pops) and
  `nothing_pops_in_near_the_camera_across_the_tiles` (Garth Road to The Green as driven at
  54:17: 8 horses come or go, the nearest 444 m off). Scenario `green-horses` (stood and walked
  on Garth Road, Crane Road and Back Green, 25 to 64 m off at dusk: `horses_near` 2 at every
  stand, `pops` 0).
- [x] **P58 Seam Row: props +63 and cars -14 in one frame.** Batch `intD`, `continuous` 5:06
  and 5:26 (01's walk). **Done (nothing popped near him).** Cause: tile edges, not the props'
  detail ring, parked cars or the stable keys. At 5:06 he crossed x = -160. The props of the
  column of tiles made 320 m ahead joined the list (props are drawn only inside 150 m of him,
  `render::sync_props`). Then the half-second clean-up took away the cars and props standing in
  the column dropped 400 m behind (car-park and site cars, `Cell::parked`; the kerb cars,
  `parked`, did not change). `cells` stayed 99 because a column was made as one went, so the
  tool's "no cells loading" was wrong. 5:26 is the same at z = -320. Checked across other edges
  too: `nothing_pops_in_near_the_camera_across_the_tiles` walks and drives Seam Row, the
  playthrough's own walk, Garth Road, the High Street, the Coast Road and Langrigg Road (88 tile
  edges): no car, prop, horse, sheep or stray comes, goes or jumps within 80 m of the camera in
  sight. Of everything that comes or goes, the nearest prop is 322 m off, horse 360 m, sheep
  321 m, and car 75 m (out of sight: traffic and kerb cars behind him). Scenario `boundaries`
  (Seam Row walked over x = -160, Garth Road driven at dusk, the High Street: `pops` 0,
  `trap_pops` 0, `cars_gone_in_sight` 0). Playthrough batch `popin`, 01 played alone with the
  new detector: 12 tiles crossed, `pops` 0, no `popin` finding.
- [ ] **P59 Passers-by come on 55 m from him in view.** Seen by `people_pops` (low `popin` in
  the playthrough). `spawn_ped_graph` (`core/src/sim/graph.rs`) puts a passer-by on any pavement
  55 to 200 m from him, whichever way the camera looks. The routes of
  `nothing_pops_in_near_the_camera_across_the_tiles` see up to 13 a drive, 50 to 79 m off. Leaving out spots within 100 m in sight (`Sim::seen_near`) fixes it, but it reshuffles the
  town's random draws: `a_crowd_with_prams_never_overlaps_and_still_gets_about` then walks a pram
  into a wall at (-604, -737) (frame 3133, seed 41). That is a pram-routing fault to fix first.
  Done for the people at places: when the part of the day turns, a new one whose spot the camera
  can see within 100 m waits until it cannot, or for a new picture (`crowd_manage`, test
  `the_part_of_the_day_changes_who_is_about`).
- [ ] **P81 Freezes of 0.6 to 2 s where a cut jumps across town; 0.13 s on 01's bus cut.** Batch
  `gpu-2026-11-27`, run with `--perf` (the frame-time overlay's hitches in `log.jsonl` as `hitch`
  events): where a story cut or stage jumps him far (a fade or letterbox) all 81 tiles are built
  in one frame: `01-out` 1:06 1.1 s (far map + 81 tiles 663 ms + 206 MB uploaded),
  `07-the-approach` 17:02 1.35 s, `09-the-exchange` 8:27 2.0 s, `09-the-horsebox` 14:41 1.3 s,
  `10-the-warehouse` 1:52 0.7 s, `11-the-viaduct` 2:06 0.9 s, `06-market-day` 4:29 1.0 s. Most are
  under the fade, but the fade lifts with the picture frozen. `01-out` 0:57 the bus cut's hard cut
  190 m along builds 27 tiles in one frame (133 ms). In play nothing over 100 ms is the game's
  (the PF work holds while driving and walking). Likely the tile streamer after a teleport
  (build the ring round the new spot over the fade's frames, and hold the fade until it is
  built). Fixed when: no `hitch` over 100 ms at these times in a re-run with `--perf`.
- [x] **P82 With the clock running, a 16-17 MB GPU upload every few seconds: an 83 ms hitch each
  time in free play.** Batch `gpu-2026-11-27-days` (2026-11-27, main `0cf9068`, `--clock --perf`),
  `continuous` (04 to 06 with the days): 488 `hitch` events "GPU upload 16 MB" (or 17 MB), 83-117
  ms each, from 1:46 to 26:22, 480 of them with no scene on (the days, the clock running: on the
  Green, Garth Road, the allotments, on foot and driving; `log.jsonl` `type: hitch`), one every
  2-3 s; `meta.json` `perf`: 517 frames over 50 ms, 1% low 15 fps. The scene-by-scene batch
  `gpu-2026-11-27` (every scene has a `time`, so the clock is held) has one or two such hitches a
  run. So something the time of day drives is uploaded again as the minutes pass (the lit
  windows, the sky or its light maps, the lamps). Likely `webgpu/src/sky.rs` or the lit windows'
  texture in `webgpu/src/mats.rs` rebuilt on every change of the hour's minutes. Repro: free play
  with `clock run` and the perf overlay up (`?perf=1`): its hitch list. Fixed when: a run of the
  days with `--clock --perf` has no "GPU upload" hitch while nothing is loading.
  (Done 2026-11-28. Measured with the new `harness/gpu/clockcost.mjs` (he stands on the Green,
  the clock running, every write to the GPU counted by label): the 16 MB was Bevy's
  `scattering_medium_scattering_lut`, the air's 1024 x 1024 table of four floats, worked out on
  the CPU and uploaded whole each time the haze or fog had moved a fiftieth with the hour
  (`sky.rs` replaced the `ScatteringMedium` asset): at 21:30, one every 1.84 s, 32 in a minute
  and every one a frame over 50 ms (the worst 117 ms); through a day at sixty times the speed,
  382. Now the medium is made once and never touched: `webgpu/src/air.rs` writes the mist's
  change into Bevy's own textures in the render world, only the columns the mist can change (the
  lowest ten kilometres, a quarter of the table) and an eighth of the rows a frame (0.5 MB), the
  same numbers Bevy would have put there. After: three minutes on the Green from 21:30 with the
  clock running, no frame over 50 ms (the worst 43 ms, p99 32.7; with the clock stopped the worst
  49 ms, p99 32.7), no large write but one mesh; the day at sixty times, none either. The check:
  `node gpu/clockcost.mjs --day --check` fails on anything written a megabyte or more at a time
  again and again. The days again (`--continuous --scene 04 --until 06 --clock --perf`, batch
  `clockfix`, the first 29 minutes of it, as long as the run that found this): 21 `hitch` events
  where there were 488, three of them with a "GPU upload", each while tiles were being built
  (the start, 6:43 and 18:37), none while nothing was loading.)
