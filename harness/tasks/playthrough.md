# Playthrough (bugs found by playing the story through)

Found by `node playthrough.mjs` (`harness/docs/playthrough.md`): every story scene played at real
speed (walked, driven, ridden over the road network; fights, choices and cut scenes as they play),
filmed and logged, the log checked and the frames looked at. Batch `gpu-1` (WebGPU, every scene
one by one, and `continuous`: 01 straight on into the next scenes; `continuous-try1` is an
earlier continuous run that stopped in 04) and `gl-1` (WebGL: 01, 02, 08), on main as of
2026-11-24 (before the parked-cars and road fixes). Paths are under
`harness/out/playthrough/<batch>/<run>/` (not in the repository; re-run to get them):
`video-small.mp4` at the time given (m:ss), `frames/tNNNNN.jpg` (that second), `ev/eNNNNNN.jpg`
(a line or cut shot, tenths of a second). `report.html` in the batch has every finding with a
thumbnail and jump-to links; `findings.json` lists them.

Repro: `node playthrough.mjs --scene <scene> --batch <name>` plays the scene again the same way
(the run opens on the same seed); `--continuous --scene <from> --until <to>` for a hand-over.
Each task says when it is fixed; after a fix, re-run the scene and check the finding is gone
from `report.html` and from the frames.

## Scenes that cannot be finished or break as played

- [x] **P1 The getaway in 10 ends in a police shoot-out and the scene soft-locks.** `gpu-1/10-the-warehouse`
  stage `away`, 1:41-2:07: taking Mallone's van (`story mount getaway`) counts as a theft
  ("KUSHTI +£89", "MUSKRA'S CALLED"), a knock on Dock Road brings armed response, a roadblock on
  Staithe Road burns the van and a police car explodes: heat 1 to 5 in 18 s (chopper, riot vans),
  FLOGGED at 2:02 (`frames/t00118.jpg`, `t00122.jpg`). He comes back by the burning wreck, "JOB
  LOST: the motor is a write-off", the objective still points at the van and the scene never
  finishes (`story_n` stays 7; `warehouse.out` and `praster` never set; timeouts at 6:00 and 7:20).
  Cash also jumps from £129 to £2,908 in the explosions (`t00119.jpg`). Likely
  `core/src/story/director.rs` (a scene's own vehicle is not a theft; a ride stage whose vehicle is
  destroyed or whose rider goes down must put the vehicle back, as the pipeline doc promises),
  `core/src/sim/police.rs`, `core/src/sim.rs` (cash from wrecks). Fixed when: `--scene 10` finishes
  with `warehouse.out` set, and a run where the van is wrecked retries the stage.
  **Done.** Causes: the police (P42: a pedestrian run down at 1:41 called them, a roadblock and
  the cars that rammed him burned it all up to heat 5), the bounties and the bill (P44), and going
  down put him on a street far from the stage, which the journey never went back from. Fix: P42,
  P44 and the stage retry point: going down in a stage he wakes where it began, behind a fade, as
  its job is set up again with the van back on its mark (`ready_vehicle`). Proof:
  `fix-police/10-the-warehouse` finishes at 2:21 with `warehouse.out`, `wooder` and `praster`, heat
  and cops 0 the whole way (the getaway 1:35-2:19, `sheets/play-002.jpg`; a pedestrian run down at
  1:55 called nobody). Wrecked: test `a_wrecked_getaway_goes_down_and_retries_the_stage_with_the_police_stood_down`,
  and on WebGPU `remote.sh do` (`out/webgpu/police-wreck-retry`): the van mounted at heat 0
  (`heat 3` raised nothing), written off and blown up with him in it, FLOGGED £12 (cash 129 to
  117 and no more), the screen black, awake where the stage began on stage `away` with its job
  set up again and a new van on the mark, mounted.
- [x] **P2 The police arrest him one second into the exchange cut (09).** `gpu-1/09-the-exchange`
  6:56-7:38: on the walk in Mallone's lads start fist fights (lookout toasts, boxing HUD), the fight
  raises heat 1, two constables follow him through the side door, and 1.2 s into the `exchange` cut
  NICKED (-£12) fires over Garbo's "Hands, Ladjo" (`frames/t00455.jpg`, `ev/e004534.jpg`); he is
  released 41 m away outside (the log's unexplained 41 m jump at 7:38). Every later shot of the cut
  then frames him alone on the quay: "Got him. Come here, you" over nobody, Sophi's hug and the
  key (beat 9's point) over an empty wall (`t00480.jpg`, `t00505.jpg`, `t00510.jpg`), the last
  xwide a dark wall (`t00530.jpg`). Likely `core/src/gang.rs` (stand down for a story walk-in),
  `core/src/story/director.rs` (a cut suspends heat and arrests, and pins the cast to its marks
  each shot). Fixed when: `--scene 09` shows no fight, no police in the warehouse and Ladjo with
  Sophi in shot 11.
  **Done.** Cause: the walk in raised Mallone's threat (`gang.rs` `gang_lookouts`: a lookout's call
  sends lads, the fight raises heat 1), and nothing kept the police out of a cut: at heat 1 an
  officer within 2.4 m sets `heat.busting` (`sim/police.rs` `cop_update`) and `Sim::step` calls
  `end_run(true)` 1.3 s later, which moves him out of the car park and off the cut's marks.
  Fix: the stand-down of P42 (no lookout calls or heat in a scene) and `StoryHold::shield`
  (set while the director has control: cut scenes and conversations): `hurt_player`,
  `knock_player` and `end_run` (`sim/hazards.rs`) do nothing, so he is never hurt, knocked down,
  arrested or put in hospital in one. Proof: `fix-police/09-the-exchange` heat 0, gang threat 0,
  no fight (`box_foes` 0) and no NICKED for the whole run; the `exchange` cut 7:19-8:47 plays with
  him on his marks: "Got him" on him (`ev/e004910.jpg`), shot 11 Sophi with Ladjo at 8:17
  (`ev/e004970.jpg`); scene done at 8:48.
- [x] **P3 A talk or go stage will not finish with him on a vehicle; follow-on scenes start him on
  the last scene's trap.** `continuous-try1` 20:45-29:54: 04 began with him still on 03's trap
  (parked across the pavement; pulling out it hit a car: "HEAT x1" at the scene's start, 18:50,
  `frames/t01130.jpg`), the `lesson` cut showed him on foot at the gate though he sat on the trap
  before and after (`t01210.jpg`), and `words` (talk abraham) never started while he sat on the
  trap; the scene never finished. Also `gpu-1/07-the-approach` 9:57 (`sign1`, a `go`, needs him
  off the trap; the trap jams in the gateway, `frames/t00598.jpg`). Nothing tells the player to get
  down. Likely `core/src/story/director.rs` (talk approach and `go` with a vehicle), `jobs.rs`
  `Sim::job_story`. Fixed when: `--continuous --scene 03 --until 04` finishes 04 without the run
  having to get down (`dismount` events), or the objective says to.
  Done: on a vehicle within 9 m of whoever he is to talk to, or of a fetch or deliver mark, he
  gets down himself (`exit_car`) and the talk begins once he is down; a cut that walks him
  (`move ladjo`) stands him down off it; a story `go` counts a vehicle pulled up 3 m beyond its
  radius (07's `sign1`); a scene following on takes the vehicle he brought onto its mark as its
  own (07's mare, which 06 leaves on that very spot: a second trap was put out on it).
  `fix-handover/continuous` 19:09-22:02: 04 follows on with him on 03's trap, the lesson stands
  him down, the talk and the rest need no `dismount`; `fix-handover-3/continuous` (05 to 08): 07
  rides its own mare from the follow-on, `sign1` is done on the trap, no `dismount`, `remount`
  or `story mount` jump.
- [x] **P4 The fight in 05 is over in a second and the loser stays locked to him.**
  `gpu-1/05-crossing-over` 0:44-1:26: one lad down within a second, the stage moves on with the
  other untouched (`frames/t00044.jpg`, `t00045.jpg`); lad-two then stays chest to chest with
  Ladjo, bodies through each other, pushing him across The Green into the road and a parked car
  while Maureen is 30 then 75 m away (`t00052.jpg`, `t00064.jpg`, `t00084.jpg`; the journey to
  her fell back to a jump). The fight HUD stays up throughout. Likely `core/src/fight.rs` (street
  fight end and release). Fixed when: the fight runs several exchanges and both lads back off when
  it ends; the walk to Maureen needs no jump.
  (Done. Over in a second: the scenarios fought story fights at `box edge 4` (a cross put a man
  down), a street man stays down the first time, and the coward ran the moment his mate fell,
  untouched. Now `box edge 2`, a story's man gets up once if his style has it in him and its
  coward has his go before he runs, and the harness's fighter goes for the scene's men first.
  Locked on: a man the stage gave back to the director kept the lock (`box_lock` only let go of
  a fighter who was out), so the lock, the fight camera and W walked Ladjo into him. Now the
  lock lets go of anybody the director has, the stage stands down from them
  (`Sim::boxing_release`), and when it ends they let him be: one on the floor stays down a good
  while, the rest walk off the way that is clear (`Director::send_off`); a fight the police break
  up ends there instead of "they're not done with you". `story::director::tests::a_story_fight_has_exchanges_and_the_losers_leave_him_be`;
  batch `fix-fights` 05: 18 s of exchanges, the walk to Maureen 1 s, no jump. What still spoils
  05 is the police: the fight rings them after 11 s and a panda runs Ladjo down on The Green
  (`fix-fights/05-crossing-over` 1:02), P1/P2.)

## Things vanishing, popping and jumping in view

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
  (ambient traps despawning near), `core/src/town/dress.rs` (tree LOD). Fixed when: `popin`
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
## Cut scenes and conversations badly staged

- [x] **P11 The game's first shots are of a wall.** `gpu-1/01-out` release cut shots #0 (0:00-0:09,
  `ev/e000015.jpg`) and #4 "Nobody came" (0:33-0:38, `ev/e000341.jpg`): the camera
  (`angle 160`) is in the prison yard and Ladjo is behind the wall; same on WebGL. Shot #1 puts the
  camera flat on the wall end with Ladjo small, back turned, under the title (`ev/e000105.jpg`).
  No fade-in at 0 although the cut says `fade in 3`. Likely `story/scenes/01-out.txt` cut
  `release`, and `core/src/story/director.rs` (no check that the subject is visible). Fixed when:
  Ladjo is in every release shot on the lines sheet.
  Done: the release cut is re-staged from the road side (STORY.md section 8): he starts at the
  wicket of HMP North Sands' new gatehouse (`core/src/town/gatehouse.rs`, `assets/prison_gate.py`)
  and steps out into a long lens down the wall (`from wallend`), the gatehouse square on from over
  the road under the title (`from road`), him full length with the gates behind, the close-up,
  and "Nobody came" rising from across the road (`from across`). Ladjo is in all five shots of
  `story-01-out` on both clients. (The fade-in at 0 was not looked into.)
- [x] **P12 The bus cut has no bus.** `gpu-1/01-out` 0:46-0:58 (`ev/e000465.jpg`, `ev/e000491.jpg`):
  shot #0 is Ladjo on a verge by the coast road, shot #1 "The bus station, half past eight" has him
  standing on the yellow line in the carriageway, no bus or station in view. Likely
  `story/scenes/01-out.txt` cut `bus`, mark `busdoor`. Fixed when: a bus is in the cut and he
  stands on the pavement or platform.
  Done: the cut is staged with the 12 (a scene vehicle of the new kind `bus`: the town's bus with
  its driver, held so nobody else gets in, put out only when the cut first drives it) and the new
  timeline verbs `drive <vehicle> [from <mark>] to <mark> <secs> [on]` and `door <vehicle>
  open|shut` and effect `board <vehicle>` (docs/STORY_PIPELINE.md). The prison has a stop now
  (shelter and flag, `bus::OUT_STOPS`): the bus comes down the Coast Road past the gate and pulls
  up, its door opens, he walks to it; the camera keeping pace beside it along the Coast Road under
  n4 (not through the window: WebGL's glass is not clear), then the long lens of it coming into town; fade; under the title it pulls onto a
  stand at Skelby Bus Station, door open, he steps up onto the platform (`busdoor` is on it now)
  and the door shuts. The bus stays on its stand, and goes with the scene once out of sight.
  Found on the way: a cell made, dropped and made again in one frame (a jump across town and
  back) was drawn and then removed by the renderer, and stayed missing (`World::ensure`).
  Then the bus was the panel van in the bus colour, which read as a van: it is a bus of its own
  now (`assets/bus.py`, `CarKind::Bus`: a 9 m Arrayva midibus with big windows, a folding
  entrance, the 12 on its blind, its driver in the cab and seats behind the glass), the 12
  Circular's buses too; the marks moved for its length, so he gets on and off at its entrance.
- [x] **P13 Silent cut in 08 has no Abraham; strangers loiter at the phone box.** `gpu-1/08-the-ordeal`
  6:44-7:30 (`ev/e004097.jpg`, `e004160.jpg`, `e004280.jpg`) and `gl-1/08-the-ordeal` 6:44
  (`ev/e004037.jpg`): "full on ladjo+abraham" has Ladjo's back to camera and no Abraham; both
  "close on abraham" shots frame Ladjo; "Say something, old man" is said to nobody. Two men (WebGL: a
  constable and a workman) stand by the kiosk through the call and the silent cut, one inside
  Ladjo (`ev/e003441.jpg`, `e004344.jpg`). Likely `core/src/story/director.rs` (`put abraham`
  walking in from out of sight too late for a cut), `core/src/crowd.rs` (clear a cut's set).
  Fixed when: Abraham is in shots #0, #1, #3 and nobody else stands at the box.
  **Done.** Cause: Abraham was lost on the way (the actor removed while Ladjo searched the town;
  nothing put him back), and nothing cleared a cut's set, so the crowd's people waiting at the
  kiosk stood in the shots. Fix (director, `sight.rs`): one of the scene's people who has gone is
  put back where wanted (`restore_cast`: out of sight, or at once when a cut begins); a cut scene
  closes the roads within 14 m of its set while it plays and clears the passers-by, traps and
  people standing about there (`clear_cut_set`, the same machinery as `clear`), and the crowd puts
  nobody at a place inside a closed set (`crowd.rs`). Proof: `fix-stage/08-the-ordeal` 6:37-6:44
  (`sheets/lines-002.jpg`): Abraham in "full on ladjo+abraham" and "close on abraham", nobody else
  at the box; story-08 shots 15-19 on both clients; test `a_cut_scene_has_its_cast_and_its_set_to_itself`.
- [x] **P14 08's call: the close-up crops his face, no receiver; the camera ends inside the kiosk.**
  `gpu-1/08-the-ordeal` 5:49 (`ev/e003495.jpg`) and 7:24 (`ev/e004441.jpg`), `gl-1` the same:
  the mclose cuts the top of his head at the letterbox (WebGL: his eyes), his hand holds nothing,
  and after the call the play camera sits inside the red box through `found` and `after`.
  Likely `story/scenes/08-the-ordeal.txt` cut `call`, a phone prop, `core/src/sim/camera.rs`.
  Fixed when: his eyes are in the call close-up and the camera is outside the box after.
  **Done.** New held gesture `phone` (hand to the right ear) with the call box's receiver in his
  hand (`models::receiver_geo`, under the palm pivot); the close-up no longer pushes in, and
  close/mclose framings aim higher for the letterbox; when a cut ends the game camera is turned to
  a side of him with room (`hand_back_camera`). Proof: `fix-stage/08-the-ordeal` 5:43-6:21 (receiver
  at his ear, eyes in frame) and 6:30 `found` (camera on the street, the kiosk beside it), `sheets/lines-002.jpg`.
- [x] **P15 03's offer: Garbo's key close-up shows Ladjo's waistcoat; Garbo stands inside the trap.**
  `gpu-1/03-graft` 5:08-5:53: "mclose on garbo" for o6 is a full-frame waistcoat (`ev/e003414.jpg`);
  "close on ladjo" shows the back of his head (`ev/e003198.jpg`); the opening wide has the trap on
  the pavement and no Garbo (`ev/e003083.jpg`); Garbo stands in the trap's body behind the seat
  and rides off in it (`ev/e003535.jpg`, `e003703.jpg`). Likely `story/scenes/03-graft.txt` (mark
  `lean`, `park cart`, shot angles), `core/src/story/director.rs` (occlusion). Fixed when: Garbo's
  face is in his close-ups and he stands beside the trap.
  **Done.** Cut shots check their line of sight when they begin and go round to where they see the
  subject (`clear_view`, `Aim`): Ladjo up on the trap counts as in the way; a mark under a parked
  vehicle is a step clear of it (`off_vehicles`), so Garbo stands beside the trap; "close on ladjo"
  at 40 degrees, not 90. Proof: `fix-stage/03-graft` 5:46 and 5:59 Garbo's face in both close-ups,
  6:11-6:24 Garbo beside the trap (`sheets/lines-001.jpg`, `lines-002.jpg`).
- [x] **P16 Horses walk through the cast and the camera in conversations.** `gpu-1/02-the-green`:
  the mare's neck through Maureen (0:22, `ev/e000225.jpg`) and her head sweeping across the camera
  over Maureen's line (0:31-0:33, `frames/t00032.jpg`); `07-the-approach` 13:27 the mare's head
  over Ladjo's (`ev/e008074.jpg`); `06-the-horse-fair` 0:18 Ladjo inside the mare's flank
  (`ev/e000188.jpg`). Likely `core/src/animals.rs` (keep horses clear of a talk), marks in
  `story/scenes/02-the-green.txt`, `06-the-horse-fair.txt`. Fixed when: no horse overlaps a cast
  member in the lines sheets of those runs.
  **Done.** The loose horses keep out of `Sim::keep_clear` (the scene's people, him and the camera,
  set each frame); nobody's mark is inside a parked vehicle (06's `move ladjo to mare` stops at
  its side) or a tethered horse. Proof: `fix-stage/06-the-horse-fair` 1:37 Ladjo beside the mare
  (`sheets/lines-002.jpg`); `fix-stage/02-the-green` lines sheet (the tethered mare beside Maureen,
  not through her; the last fix moves her mark out of it, story-02 on WebGPU).
- [x] **P17 Cast sit on thin air.** `gpu-1/07-the-approach` 0:16 Abraham "on the wagon step" sits on
  nothing metres from the wagon (`ev/e000160.jpg`); 12:53 at the camp he sits on air, no bale
  although the scene puts `prop bale at abseat` (`ev/e007806.jpg`); in the fire talk he is seated in
  one shot and standing in the reverse (`ev/e008040.jpg`, `e008129.jpg`); 06-the-horse-fair 1:22
  the counted-out dealer stands fresh where the note says sat on the grass. Likely
  `story/scenes/07-the-approach.txt` marks, `core/src/story/director.rs` (props, poses kept into a
  talk). Fixed when: he sits on the step and the bale in those shots.
  **Done** (step, bale, dealer). The step mark is on the wagon's bottom tread; a scene's props
  are kept while it runs (the bale had gone with its map cell); `sit-bale` with no bale gets one;
  06's dealer sits on the grass after the bout. Proof: `fix-stage/07-the-approach` 0:15-1:05 on
  the step (`sheets/lines-001.jpg`), story-07 shots 12, 16 on the bale; story-06 shot 15. Not
  fixed: in 07's fire talk Abraham still looks stood in the reverse shots (13:27, `lines-003.jpg`).
  **That too, 2026-11-25 (polish).** He was sat all along (`h.pose` 4 every frame, checked); the
  shots framed him from his eyes down to his waist, with no bale in frame, so he read as stood:
  the talk camera's wider shot of a sat speaker now takes in the seat (`talk_camera`, aimed at
  the middle of the sat figure), and 04's lesson shot of him (`36 shot 10 full on abraham ...
  height 1.7`, was `medium`) shows him on the bale. Proof: `webgpu/story-04-the-old-man` 11 and
  17 (on the bale in the cut and in the tea talk), `story-07-the-approach` 17 (sat by the fire,
  the fire talk's opening).
- [x] **P18 Talks shot through a vehicle or from behind.** `gpu-1/06-market-day` 4:05-4:22: in
  `paid` Sophi is on the far side of her van and every shot of her lines is Ladjo staring at the
  van's blank side (`ev/e002459.jpg`, `e002522.jpg`); she is pressed into the van's side at 0:29
  (`ev/e000293.jpg`). `05-crossing-over` 1:31: both of Maureen's lines framed from behind them both
  (`ev/e000917.jpg`). `08-the-ordeal` 0:17: Ladjo's lines framed on a bystander's head standing in
  Brenda's stall (`ev/e000172.jpg`, both clients). `01-out` 5:30: the constable sunk into a parked
  car and the camera pressed on the Gazette board (`ev/e003304.jpg`). Likely
  `core/src/story/director.rs` talk camera (sides, occlusion, people off the marks),
  `story/scenes/06-market-day.txt`. Fixed when: each speaker's face is in their lines' shots.
  **Done.** The talk camera tries both shoulders, closer, higher and side-on, keeping the one that
  sees the speaker's face clear of vehicles, walls and people; those who speak turn to him and he to
  them. Proof: `fix-stage/06-market-day` 3:21-3:25 Sophi's face against her van (`sheets/lines-002.jpg`);
  story-05 shot 14 Maureen's face.
- [x] **P19 Cut shots that miss their subject.** `gpu-1/06-the-horse-fair` 1:37 after#3 "medium on
  ladjo+mare" shows neither (`ev/e000974.jpg`); 1:30 after#2 the pair 8 m apart split by a pole
  (`ev/e000900.jpg`); `04-the-old-man` 0:31 "mclose" two-shot plays as a wide with a shed between
  (`ev/e000318.jpg`); `09-the-exchange` 8:17 "full on sophi+garbo" crops Garbo's head
  (`frames/t00497.jpg`). Likely the cut's marks and `director.rs` framing. Fixed when: the
  lines sheets show the named subjects.
  **Done.** Line-of-sight aim for every cut shot, and 06's `after` re-staged (`abafter`, no pole
  between them). Proof: `fix-stage/06-the-horse-fair` 1:30 the pair together, 1:37 Ladjo and the
  mare (`sheets/lines-002.jpg`); `fix-stage/04-the-old-man` 0:31 both in the two-shot (the shed is
  behind them now).
- [x] **P20 Objective markers and job rings drawn in cut scenes and close to the camera.**
  `05-crossing-over` 0:11 and 0:39 (`ev/e000113.jpg`, `e000393.jpg`), `06-the-horse-fair` 0:04,
  0:09, 1:37, `07-the-approach` 0:10; the objective beam filling half the screen in 04 (1:27,
  `frames/t00087.jpg`); a giant job ring by Garth Road in `gl-1/02-the-green` 1:52
  (`frames/t00112.jpg`). Likely `executor-wasm/main.js`, `webgpu/src/mirror.rs` (hide markers in a
  cut, fade near the camera). Fixed when: no marker in any cut frame.
  **Done.** While a cut or talk holds the camera (`StoryHold::shield`) the job markers, the boards'
  markers and the pickups are not drawn and `jobs_json` sends no `mk` (the page draws no marker);
  a job marker within 3.5 m of the camera is not drawn. Proof: no marker in the cut frames of
  `fix-stage` (the pickup token in 06 at 1:37 is hidden by the last fix, story-06 on WebGPU).

## The story's things missing

- [x] **P21 Props the lines are about are not there.** `gpu-1/04-the-old-man` 1:27: no kettle,
  brazier or water butt; the ring stands on empty grass and the word labels float in the sky
  (`frames/t00089.jpg`, `ev/e000604.jpg`; see `story.md` S6). `07-the-approach` 9:58: no patrin on
  the gatepost or at the turning, only a floating label (`frames/t00598.jpg`, `t00629.jpg`); 12:53
  the camp fire has no flame, smoke or glow (`ev/e007733.jpg`). `08-the-ordeal` 3:25: The Ship
  Launch has no pub at its door marker (`frames/t00205.jpg`, both clients). Fixed when: each is in
  its frames.
  **Done** for the scenes' things: new prop kinds `brazier` (with the kettle), `butt`, `patrin`,
  `fire` (alight), built in code; 04 puts out its brazier and butt, 07 its patrin and camp fire.
  Proof: `fix-stage/04-the-old-man` 0:16 the brazier and kettle (`sheets/lines-001.jpg`); story-07
  shots 11, 16 the fire. Not fixed (town, others own): The Ship Launch has no pub building.
- [x] **P22 05: a constable watches the trap burn; the cob stands by the fire though Maureen "has
  him".** `gpu-1/05-crossing-over` 0:11-1:31 (`ev/e000113.jpg`, `e000343.jpg`, `e000393.jpg`).
  Likely `core/src/crowd.rs` (police at story set pieces), `story/scenes/05-crossing-over.txt` (the
  cob). Fixed when: neither is in the burning shots.
  **Done.** Causes: the constable was no policeman (cops 0 all run) but a townsperson whose random
  look had bit 30 set, `sim::NAMED_LOOK`, so `render::ped_model` drew him as one of the story's
  own people (`CAST_MODELS[look % 6]`): half the town walked about as Abraham, Sophi, Maureen,
  Garbo, Mallone or the constable. And 05 never took the cob off his tether. Fix:
  `Sim::spawn_human` never gives a random look that bit; 05 sets `cob.gone` as it begins (out of
  sight) and unsets it when done. Proof: `fix-cont/05-crossing-over` `ev/e000114.jpg`,
  `e000344.jpg`, `e000394.jpg` (no constable, the tether empty; her mare by Maureen); test
  `the_cob_is_off_the_green_while_the_trap_burns`.
- [x] **P23 02: the stolen cob is found in the open road on Seam Terrace** while Ladjo then says "Tied
  up behind the garages on the Garth"; it wears the same coat and rug as Maureen's mare
  (`gpu-1/02-the-green-try1/frames/t00215.jpg`). Likely `core/src/jobs.rs` gry job place. Fixed
  when: the place matches the line.
  **Done.** Cause: the gry job left the trap on the kerb of any house plot 160-480 m off, at any
  heading. Fix: it is tied up on one of the estates' garage courts (`PlotKind::Garages`, the
  lock-ups behind a concrete apron) when one is in reach, on the apron at the far end of the row
  and along it (`jobs/catalog.rs` `garage_court`, `Job::fetch_h`), and the stage says "seen round
  the garages on <street>"; from the wagon all three in reach are on Whinney Garth. (The coat is
  his own cob's, coat 0 as on the tether; Maureen's mare is the skewbald.) Proof:
  `fix-cont/02-the-green` 2:40-2:50, "the garages on Blea Rigg Road" (`frames/t00160.jpg`,
  `t00168.jpg`); test `the_chored_gry_is_tied_up_on_a_garage_court_on_the_garth`.
- [x] **P24 08: a burning pile-up with a police car on the High Street during the search.**
  `gpu-1/08-the-ordeal` 1:50-2:15 (`frames/t00135.jpg`): traffic crashes by the pinched pavement
  (P25) and burns over the quiet of the search. Likely `core/src/sim/cars.rs`. Fixed when: no
  wreck burns there in a re-run.
  **Not the police (checked with P42):** heat and cops are 0 for the whole of `gpu-1/08-the-ordeal`
  and the explosions at 1:46-1:52 are traffic crashing into itself (`frames/t00106.jpg`); left for
  the traffic and vehicles work (`core/src/sim/cars.rs`).
  **Done.** Three causes, none the police. The Post Office's two parades (`town::centre_block`)
  were square to the map whatever the angle of its site: the back one stood across Dorman Street's
  carriageway by the High Street and the front one's gable came to the High Street's kerb, and
  the traffic ran into them (the pile-up of `frames/t00106.jpg`, `t00135.jpg`). Traffic went into
  dead ends (`world::through_neighbors` was all the ways on) and was spawned heading into them:
  at the stub of Chapel Street, which ends without a turning head, cars turned round and round
  into each other. And where two roads join end to end at a sharp bend (Dorman Street into
  Lowther Street, a right angle) the way through was a quarter circle under 3 m across: cars ran
  wide into the other lane and into each other, and a car that is hit panics off at 24 m/s.
  Fix: the parades turn with the site's frame; traffic keeps out of dead ends and is started out
  of them; a bend's lanes leave off short of it for a 9 m curve (`Net::bend_back`). Test
  `sim::tests::the_traffic_runs_by_the_post_office_without_crashing` (3 min, two seeds, round the
  Post Office: 15 cars hurt at Dorman Street, the High Street and Chapel Street before, none
  after; a brush with a kerb car on Lowther Street is told apart, `sim/parking.rs`'s). Shots:
  scenario `fix-town`, `out/fix-town-before/fix-town/07-p24-dorman-street-traffic.png` (smoking
  wrecks) against `out/webgpu/fix-town/07-...` (none, `fires == 0`).
- [x] **P25 01: the walk passes home to reach the search and turns back.** `gpu-1/01-out` 5:00:
  the wagon is in view before the stop-and-search at Number 31 Garth Road, then `home` walks 136 m
  back (`frames/t00300.jpg`). Likely `story/scenes/01-out.txt` (mark `corner`). Fixed when: the
  search is on the way, in sight of home.
  **Done.** Cause: the search's marks were at Whinney Garth Shops, which lie past The Green from
  the bus station. Fix: `corner` and `copmark` are on Garth Road 70 m short of The Green, on the
  pavement he walks down (`green front -72 6`, `-68 7.2`), the green ahead of him; `home` then
  goes on 74 m the way he was going. Proof: `fix-cont/01-out` 6:20 the walk stops on the pavement
  with the constable ahead (`frames/t00378.jpg`), 6:22 the search with The Green behind them
  (`ev/e003852.jpg`), 7:02 on to the wagon (`frames/t00422.jpg`); `story_done` at 7:08.

## The town as he walks it

- [x] **P26 A building stands across the High Street pavement by the Post Office.** `gpu-1/01-out`
  1:43-1:58 (`frames/t00104.jpg`), `08-the-ordeal` 1:59 and both WebGL runs: the gable reaches the
  kerb at (-496, -573) and he walks into it for 12-24 s (the report's `blocked on the way` finding).
  Likely `core/src/town/graph.rs` (a plot or building over the pavement). Fixed when: `blocked`
  findings there are gone.
  **Done.** The gable was the Post Office's front parade, square to the map instead of to its
  site (P24's fix turns it). Checking every site and building against the roads found more: the
  sites are stood back from the authored roads only at 20 points round their edge before the
  districts' streets are laid out, and those streets keep only their centre lines 3 m off a
  site. The Post Office's site reached over Dorman Street, The Miners Arms' stood across School
  Lane (its walls in the carriageway), six more over streets; Cold Keld Farm's barn stood on Keld
  Lane and Carr House Farm's house on a lane. Fix: a site an authored road runs deep into is
  searched clear of every authored road's pavement before the streets (`layout::build`); after
  them it is moved a little if it can be (`layout::resite`: the Post Office 4 m, The Ship Launch
  8 m; nothing else moves) and otherwise is paved and kerbed only off the roads
  (`graph::site_paving`: St Hilda's, the Wagon and Horses, Savemore, Whinney Garth Shops, the
  Drovers Arms, Langrigg School, The Miners Arms), and a railing that would cross a carriageway
  is left open there (Langrigg School's fence across Moss Road); farms face their nearest road,
  stand back from every road and take their track from the gate (`layout::stand_farms_back`).
  Tests `town::graph::tests::no_building_stands_on_a_road_or_its_pavement` (4,700 buildings over
  the town's 631 tiles) and `every_named_site_is_paved_off_the_roads`. Shots: `fix-town`
  01/02/05/06, before in `out/fix-town-before/fix-town/`, after on both clients
  (`out/webgpu/fix-town/`, `out/fix-town/`).
- [ ] **P27 Vehicles parked on pavements and in odd places.** `01-out` 3:32 Herring Street, two cars
  wholly on the pavement (`frames/t00212.jpg`); `gl-1/01-out` 2:01 a van across the pavement nose
  to a wall; `04-the-old-man` a purple hatch on the allotment path (`ev/e000007.jpg`); `06-market-day`
  3:38 a saloon in the middle of the Market Place, which the stall job's "stock from the van"
  marker points at (`frames/t00218.jpg`); Sophi's van with wheels on the pavement (0:32, 4:04).
  Re-check after the parked-cars merge. Fixed when: none of these in a re-run.
  Seen again in batch `ptE` (2026-11-26, main `175c09a`): `continuous` 2:16-2:56 Forge Street
  (-764, -475), two cars nose-on across the pavement and a wheelie bin close it; the walk home in
  01 is blocked 40 s (the game's `way` goes round walls, not cars) and jumps
  (`frames/t00150.jpg`); `06-market-day` 0:32 Sophi's van drives along the pavement at 11 km/h
  (`frames/t00032.jpg`).
- [x] **P28 A fingerpost stands in the middle of a junction; Sophi's van drives through it.**
  `gpu-1/06-market-day` 1:36 (`frames/t00096.jpg`). Likely `core/src/town/signs.rs`. Fixed when:
  every fingerpost stands on a pavement or verge.
  **Done.** The post went 6 m along the first road out from the junction, on its right; where
  that road's corner is still the junction's (Garth Road coming up to Staithe Bank, five arms) it
  stood on the junction's tarmac. Fix: `Net::clearance` (how far a point is outside every
  carriageway, roundabout ring and plain junction's rim, `Net::junction_rim`); the fingerpost
  takes the first spot along the roads out that is half a metre clear (`signs::off_carriageway`),
  so do the name plates; guard-rail panels in a carriageway are left out (Langrigg School's gate,
  the High Street signals by Coble Row), the promenade lamps on The Front stand clear of its kerb
  and the town signs' boards half a metre from the kerb. Tests
  `town::signs::tests::fingerposts_and_name_plates_stand_off_the_carriageway` and
  `town::graph::tests::every_sign_and_post_keeps_off_the_carriageway` (every post, sign, lamp,
  pole, cabinet and railing panel in the town). Shots: `fix-town` 03/04 before and after.
- [x] **P29 Follow camera inside things.** A fingerpost and lamp posts (`03-graft` 1:56,
  `frames/t00116.jpg`), tree foliage (`05` 2:07, `t00127.jpg`), a stall awning (`06-market-day`
  3:42), the fair's tent and the varder (`06-the-horse-fair` 1:48, 2:30), racking (`10` 1:10), an
  escorting constable (`09` 7:28). Likely `core/src/sim/camera.rs` (collide with props, trees and
  people). Fixed when: none of these frames show the inside of a thing.
  **Done** for what is solid and for people (the other agents' cut shots are theirs). The camera
  cast a ray back from him and stopped 0.4 m short of what it hit: a ray slips past a post or a
  lamp column by a hand's breadth, and a fingerpost's arms were not solid at all. Now a 0.3 m
  ball is cast (`World::cast_sphere`), against buildings, walls, posts, lamps, signs, the
  fingerposts' arms (`Cell::screens`: the camera keeps out of them, nobody walking under bumps
  into them) and the people about; with no room behind him it looks down from higher over him
  (`Cam::lift`); it comes in at once and eases back out (2.5/s), so a post passing behind him
  does not make it jump. The over-the-shoulder point keeps out of a wall beside him. Tree
  foliage, stall awnings, the fair's tent and racking are not solid and are not covered. Test
  `sim::camera::tests::the_follow_camera_keeps_out_of_posts_arms_and_walls`; scenario
  `follow-camera` (walking by the fingerpost, along the High Street's lamps, back to a yard wall,
  driving), before `out/fix-town-before/follow-camera/`, after `out/webgpu/follow-camera/`.
  Playthrough `fix-town` (01, 03, 08 on WebGPU): all three finish, no fires, heat 0, no
  `blocked` at the Post Office (08 walks past it at 2:00 without a stop). Left: walking under a
  glass bus shelter the camera stops above its roof, which then fills the view
  (`fix-town/08-the-ordeal/frames/t00116.jpg`).
- [x] **P30 The passenger ride in 06 overshoots the market by 2.5 minutes.** `gpu-1/06-market-day`:
  the ride's lines end at 0:52; the van passes Skelby Market Place at 2:18 and drops him on Lowther
  Street at 3:22 (`frames/t00138.jpg`, `t00202.jpg`). Likely `story/scenes/06-market-day.txt` mark
  `drop`, `core/src/driven.rs`. Fixed when: the ride ends at the market soon after the lines.
  (Done: the ride arrived only within 11 m of the mark, and `drop` is 5 m back from the market's
  front on its own ground, 12 m and more from the lane; the van passed it, drove on with no route
  left and came back round by chance. It now pulls up at the point of the road it is driving
  along that is nearest the mark (`Driven::stop`), the first time it gets there:
  `driven::tests::she_pulls_up_at_the_market_the_first_time_she_gets_there`.)
- [x] **P31 Getting stuck on the way.** The ride home from the fair stops against the Fair Field
  hedge for 30 s (`06-the-horse-fair` 1:58-2:28, `frames/t00125.jpg`; the run jumped); the trap
  backs and fills by a bench on The Green (`03-graft` 4:42); the `cover1` mark in 10 is behind the
  racking (0:44-1:06, `frames/t00050.jpg`); he walks into the wall beside the store-room door
  (`10` 0:28). Some may be the driver; check each with the video. Fixed when: no `travel` findings
  in those runs.
  (Done. All four were the driver steering a straight line off the road graph: into the Fair
  Field's hedge (the nearest road is across it), at a bench, at the store room's wall beside its
  door and behind the racking. The game now finds a way round what is solid (`Sim::clear_way`,
  `core/src/sim/way.rs`, harness command `way` and snapshot field `way`): through a field's
  gate or a doorway; the driver follows it for the stretches off the road graph, asks it again
  when stuck, and starts a journey over when he is pulled out of the seat. `sim::way::tests`
  (a gateway in a thin wall, from the open and hard against it; out of the store room by its
  door). The way round off the road is taken at a walk (at a trot over the pavement the mare ran a
  walker down and brought the police). Batches `fix-fights` (06-market-day, 10: the floor stage
  4 s, was 44 s) and `fix-fights-b` (03, 06-the-horse-fair: the ride home walks across the Fair
  Field to its gate and on home, 164 s): no `travel` finding.)
- [x] **P32 He walks through the trap's wheel and shafts to board it.** `gpu-1/02-the-green` 2:54
  (`frames/t00174.jpg`), `02-the-green-try1` 4:15 (`t00255.jpg`). Likely `core/src/sim.rs`
  boarding point for traps. Fixed when: he walks round to the seat.
  (Done: `Sim::try_enter` took anybody closer in than the door's line as being on the wrong side
  and sent him round the far corner, across the trap; a trap's step is always on his side, so he
  went through the wheel or the shafts. Now one on the right side steps out to the door's line
  and goes along it, or round the near corner from off an end; `sim::tests::he_walks_round_to_the_trap_step_not_through_the_wheel_or_the_shafts`
  tries 144 starts round a trap; scenario `mount-trap`.)

## Light, materials and the WebGL client

- [x] **P33 WebGL: white octahedra float over the Savemore car park and the High Street; cars
  unpainted.** `gl-1/08-the-ordeal` 2:02-4:44 (`frames/t00282.jpg`, `t00122.jpg`); a pale one also on
  WebGPU by the market (`gpu-1/08-the-ordeal/ev/e000007.jpg`). Looks like a fallback mesh where a
  model failed. Likely `game/src/backend.rs`, `core/src/meshgen.rs` (a newly shipped model).
  Fixed when: none in `gl-1` 08.
  (Done. Not a model: the WebGL client draws no sprites, and `fx.rs` stood a plain diamond in for
  each one; a damaged engine's steam (white) and smoke (black) puffs were octahedra metres across
  over every car the traffic and the driver had knocked about. Smoke has no stand-in now (flames,
  embers, debris and drops keep theirs). Snapshot field `fx_stand_ins` counts the stand-ins
  showing; it stayed 0 through `fix-gl/08-the-ordeal`, with no octahedra in its frames; scenario
  `small-faults`. A test checks every texture and model the core draws has a source on WebGL
  (shipped PNG in `game/assets/` or a generator of its own, not the sky fallback). The pale one
  on WebGPU by the market is a job marker, as meant. No unpainted cars were found in either run.)
- [ ] **P34 WebGL: far tower blocks are see-through streaked ghosts over the sky.**
  `gl-1/02-the-green` 0:22 (`ev/e000228.jpg`), also 01 and 08. Likely `game/src/backend.rs` far
  stand-in material. Fixed when: the towers are solid on WebGL.
- [x] **P35 The prison gate is a flat black slab** (both clients). `gpu-1/01-out` 0:19
  (`ev/e000190.jpg`), `gl-1/01-out` (`ev/e000187.jpg`). Fixed when: the gate has a material.
  Done: HMP North Sands' gatehouse (`town/gatehouse.rs`, `prop_prisongate`): stone arch, dark green studded gates with a wicket, lit at night; `prison-gate` scenario.
- [x] **P36 Night: too dark to see him, windows blown white, faces blown out.** `08-the-ordeal`
  3:27-3:44 black but one lamp (`ev/e002073.jpg`); `09-the-exchange` first minute (`frames/t00004.jpg`);
  shop windows flat white at night (`08` 4:16); his face white then black under a passing light at
  the warehouse (`09` 8:02, `frames/t00482.jpg`). The warehouse floor at 1:30 am lit evenly like
  day, nowhere to keep out of the light (`10` 0:44, `frames/t00050.jpg`). Likely
  `webgpu/src/sky.rs`, `lights.rs`, `mats.rs`, `core/src/docks.rs` lights. Fixed when: he can be
  seen at night and the warehouse has dark lanes.
  **Done (the street at night; the warehouse's lanes are left to the stealth work).** Causes on
  WebGPU: emission ignores the exposure, so lit windows at 6x white and lamp-lit far windows at 20x
  were clipped white whatever the night; away from the lamps the only light was a 6 lux moon and a
  4.5% fill, black at the night exposure; a 6M lm headlamp and 1.4M lm lamp blew out anyone within
  a few metres; and the deep dusk (sun 6-12 degrees down) was exposed a stop darker than the night.
  Fix (`webgpu/src/sky.rs`, tuning only): `window_night` 6 -> 2.2, `lamp_night` 20 -> 10, `moon`
  6 -> 40 lux (and up until sunrise, filling the dawn), `ambient_night` 0.045 -> 0.15, `lamp_lm`
  1.4M -> 0.9M, `spill_lm` 220k -> 110k, `head_lm` 6M -> 2M, the eye fully open once the sun is 10
  degrees down. AgX was tried (`gfx agx 1`): it holds faces under lamps better but greys and
  flattens the whole day, so ACES stays the default. On WebGL (which had no night at all: one
  fixed morning) the hour now drives its one light (sun, then a cool moon), the fill, the painted
  dome's tint and the lit windows, and the core's lamps come on after dark (`game/src/lib.rs`
  `Lighting`). Proof: `out/sheets/tod-webgpu.jpg`, `tod-webgl.jpg` (before over after, hourly
  00-07 and 18-23 at the Green, High Street, the estate and the viaduct), `out/webgpu/night`,
  `headlamps`, `story-08-the-ordeal` (the phone box and Abraham's face, warm windows),
  `story-11-the-viaduct`; the cuts re-rendered with `cutscenes.mjs`: `08-the-ordeal.mp4`,
  `11-the-viaduct.mp4`, `11-the-road-back.mp4` (on the build machine, slot `fxlight`,
  `harness/out/cutscenes/`; a frame every 6 s in `out/sheets/cut-*.jpg`). Left: a lamp-material
  stand-in façade beside the High Street (`tod-sweep` highst, right edge) still glows pastel-white
  at night; the warehouse floor's even lighting is unchanged.
- [ ] **P37 Small model and texture faults.** Abraham's bowler floats over his head (`04` 0:47,
  `ev/e000473.jpg`); a dealer knocked down floats a metre above the grass (`06-the-horse-fair` 0:44,
  `frames/t00044.jpg`); speaking mouths gape in a wide O (Ladjo, the constable, Maureen, Garbo:
  `01-out/ev/e000313.jpg`); a red cube and blue slabs on High Street walls (`01` 2:08); the bus
  station parade repeats KEBAB KING and one graffiti (`01` 0:49); puddles with white rims (`06` 2:44);
  Raven Gill Lane a glowing lime ribbon (`07` 10:30). Fixed when: each is gone from its frame.
  (Done but the mouths, which go with the face work. The hat sits 1.5 cm lower (`person_kit.trilby`,
  re-baked; checked again 2026-11-25 after the 65-bone mouth rebake: `faces` 01-abraham-neutral and
  02-abraham-3q have it down on his head, the brim a finger over the brows); the ragdoll no longer starts with its feet in the ground, which flung a man knocked
  down into the air; the red cube and blue slabs were a parade's bins and yard doors built at its
  front floor and hung on the lower back wall, now on the ground (`Gen::parade_backs`); shop
  plots take the parade's fronts in order along their row (`row_shop`); WebGPU puddles have no
  roughness band at the shore (`ground.wesl`); tracks are mud and shingle (`T_BANK`). Scenario
  `small-faults`, before and after on both clients.)

## HUD and sound

- [x] **P38 The subtitle runs into the minimap; prompts and banners on top of subtitles; the
  objective's second line prints over the job line.** The automatic `overlap` finding (subtitle over
  `#map` and `#district`) in 02, 03, 04, 05, 06, 07, 08, 09, 10; the NICKED banner over a cut's
  subtitle (`09` 7:33); "F Get down" and "F Enter vehicle" on narration (`03` 6:10, `09` 0:04); in
  03 the objective wraps and overprints the job line through the whole work stage
  (`03-graft/frames/t00116.jpg`); the job toast over the objective (`02` 1:28). Likely
  `executor-wasm/styles.css` (#sub, #sobj, #job, #toast), `core/src/app.rs` (no banners or prompts
  in cuts and narration). Fixed when: no `overlap` finding and no overprinting in a re-run.
  **Done.** Cause: the page placed everything by fixed CSS: the subtitle 900 px wide at 13vh ran
  into the 180 px map block, the prompt (22%) and choices sat at fixed heights over a two-line
  subtitle, the objective (`#sobj`) at the job panel's own corner, the toast unwrapped across the
  top. Fix: `executor-wasm/main.js` `layoutHud` measures the fixed blocks every frame and places
  the rest round them (objective under the job panel; toasts, banner, search below what is in their
  way; subtitle narrowed between the corner blocks or lifted above them; choices and prompt stacked
  above it; on a too-small screen the job panel, objective, toast or banner give way); smaller
  corner blocks under 640 px; no F prompt while a cut or conversation has him (`app.rs`); the big
  WASTED/BUSTED message hidden in cuts. Proof: scenario `hud-layout` (`layout play|talk|cut` at
  1280x720, 1920x1080, 1024x768, 800x600, 844x390, 390x844, 360x640; `hud_overlap == none`) passes
  on WebGPU and WebGL; `fix-hud` (02, 05, 08, 10): no `overlap` finding (gpu-1 had one in each).
- [x] **P39 The score plays on into play.** `02-the-green` 1:28 "Take What Is Yours" through the
  cob job; `05-crossing-over` 1:52 "The Boot..." through the chase; `08-the-ordeal` 3:44 "Gigatronic
  Message" after the call; `10-the-warehouse` 1:37 "Darkest Night" into the getaway, where the car
  radio also comes on over it (2:42). The author's rule: score only over staged moments. Likely
  the scenes' `music` and `stop` cues, `core/src/story/director.rs`, the radio in `main.js`. Fixed
  when: no `music` findings.
  **Done.** Cause: the cues were started on stages he plays (the cob job, the chases, the walk to
  the phone box, the getaway) or as a scene began (12), and only 01, 06 and 10 stopped theirs
  after a `wait 2`. Fix: a general rule in the director (`Director::score_clock`, `SCORE_TAIL`):
  the score plays over cuts, conversations, narration and a passenger ride and fades 2 s after
  play comes back or its scene ends; `music <cue> hold` keeps it (01-out's release track over the
  walk and the bus). Cues moved to the nearest staged moment: 02 on "You found him, then", 05 the
  burning cut, 08 the call, 10 the store-room narration, 11 the tip-off, 12 the homecoming cut
  (docs/STORY.md section 7, docs/STORY_PIPELINE.md). The radio already stays off under the score.
  Proof: `fix-hud`: no `music` findings (02 plays 282-302 s over the talk; 05 11-45 s, faded 2 s
  into the fight; 08 334-399 s, call to the `silent` cut; 10 0-25 s).
- [x] **P40 Voice takes cut off, and long silences in cuts.** Take `04-the-old-man.k9` cut by `w1`
  (0:56); `07.n3` by `a1` (13:00); `08.c6` by `c7` (6:22); `09.n3` by the next scene's `10.n1`;
  7.9 and 8.2 s silences in 08's `silent` cut; 3.3 s in 01's release. Likely the cut timelines in
  `story/scenes/` against the takes' lengths (`story linedur`). Fixed when: no `voice` findings.
  **Done.** Cause: a cut's lines start on fixed times and a take stops when the next starts; a
  cut ended on its time with its last take still playing (04.k9, 09.n3), and 07's a1 and 08's
  c4 and c7 were timed before the take before them was done. Fix: a cut holds its last picture
  until its last take is done (`stage.rs`, at most 4 s); 07 a1 11.3 s, 08 c4 19.5 s and c7 39.6 s,
  01 l1 29.4 s; the pipeline's step (a) reads each Opus take's length and warns of a cut line
  that would cut one off (`check::take_timing`, now clean). Proof: `fix-hud`: no cut-off takes.
  Left, as staged: 08's `call` 4.1 s (the fade to black before `found`) and the `silent` cut's
  7.9 and 8.2 s (the old man with nothing to say: the cut's point); 09's exchange and
  11-viaduct's gaps are action under the camera owners' shots (P13-P21).
- [x] **P41 Toasts that are wrong for the moment.** "MUSKRA'S LOST" in a chase against Mallone's
  motors (`05` 2:42, 3:12); "OUT. THE PURSE IS YOURS" when the stake is the mare (`06-the-horse-fair`
  1:18); "NEW PATCH" and "LOOKING FOR WORK?" over the captive narration and the stage title toasted
  at every stage (`10` 0:02); district names toggling at a boundary ("THE GREEN" / "BACK GREEN"
  four times in 30 s, `05` 2:04); a 10 s empty objective at 04's start in continuous play;
  "gry (horse)s" splitting a plural (`gl-1/08` 7:08); "They took his money" with £142 on the HUD
  (`09` 9:01). Fixed when: each reads right in a re-run.
  **Done** (but the last). Cause: the sim's free-play toasts ran through the story, and a few
  texts were wrong. Fix: while a scene runs no district toasts, no work hint, no job toast naming
  the scene at every stage, no pickups during a cut or conversation; a district's name changes
  only 8 m into it (no flicking at a boundary); a purse-less bout is "OUT. HE STAYS DOWN";
  `{gry}s` is "grys (horses)"; a new word's toast keeps its English meaning ("VARDER, WAGON", not
  "VARDER, VARDER"). MUSKRA'S LOST went with P42's stand-down. Proof: `fix-hud`: 05 and 10 toast
  only story things (words, the scene's own lines, DONE, money picked up in play); 08 shows
  "grys (horses)". The 04 empty objective is its opening narration (no stage to do yet). Not
  done: "They took his money" with cash on the HUD needs a scene effect that takes it (09/10's
  story owner).
- [x] **P53 The radio's caption over story narration; the title screen sells the genre.** The
  review (consultant report, #4 and #6): "North Wind Saviour" captioned under 11's tip-off
  narration after 10's getaway; the title screen a synthwave gradient with guns in its key list.
  **Done.** Cause: the page ducked the radio only under a named speaker's line (`!j.sub.narr`)
  and always showed its caption; a take that had ended still ducked it (`media.cur` was kept).
  Fix: the director's story panel says `staged` through a cut, a conversation, narration or talk
  on a ride (`Director::ui`); while that or the score is on the radio is silent, shows no caption
  and counts as not heard, so it comes back with its ident; only a playing take ducks it. The
  title screen (`index.html` #menu, `styles.css`): the hook line first, a red-top masthead
  lettered in wagon gold over a still of the wagon on the green at first light
  (`executor-wasm/title/`, scenario `title-still`), five lines of controls (walking, the trap,
  talking) with the rest and the guns under "More controls", "Free. In your browser." and the
  credits; PLAY is a button with the focus. The loading count no longer shows 99% before the
  texture index is in (`webgpu/src/lib.rs`). Proof: `radio-story` (no caption, silent through
  the tip-off in a motor; the score off 2 s into the chase; then the ident), `radio`,
  `hud-layout`, `smoke`, `story-10-the-warehouse`; `harness/title.mjs` (through tools/serve,
  compressed) at 1280x720, 1920x1080 and 390x844. Seen, not done: "F Exit vehicle" shows over
  narration in a motor (`01-tipoff-narration-in-a-motor`).

## The road back, the viaduct and home (11, 12)

- [x] **P42 The police are not stood down for the story's beats.** `continuous` 26:14-26:21: 05's
  `safe` narration ("They followed him as far as the allotments...") plays while two armed officers
  keep shooting at his stopped car; it burns and he is FLOGGED as the narration says he got away
  (`frames/t01576.jpg`, `t01580.jpg`). `11-the-road-back-try1` 0:32-0:46: in Mallone's chase the
  police ram him (HEAT x2, armed response) until the car blows up (`frames/t00033.jpg`,
  `t00045.jpg`). See also P1 (10) and P2 (09). Likely `core/src/story/director.rs` (a stage or cut
  holds or clears heat), `core/src/sim/police.rs`. Fixed when: no heat or police in those beats in
  a re-run.
  **Done.** Cause: nothing in a story scene held the police: `Sim::crime` (`core/src/sim/police.rs`)
  raised heat for anything the scene's driving or fights did, and `cop_update`, `dispatch` and the
  chopper answered it as in free play; Mallone's lookouts (`gang.rs` `gang_lookouts`) rang ahead
  on any walk onto his ground. Fix: `StoryHold` (`sim/police.rs`), set every frame by
  `Director::hold` (`story/director/stage.rs`): while a scene runs the police are stood down
  (`crime` raises nothing; `Sim::step` lets any heat there was go quietly, so the cars stop
  chasing, officers go back to walking, the chopper leaves) and the lookouts are held
  (`gang.rs`, as in captivity), except in a stage built on them (`escape` for the police; a
  `chase` forces Mallone's motors as before). Outside a scene nothing changes (tests
  `the_police_stand_down_for_a_story_and_come_as_ever_outside_one`;
  smoke, escape, stealth and gang pass).
  Proof: `fix-police-b/05-crossing-over`: heat 0 and no police for the whole run, the chase
  1:52-3:00 and the `safe` narration from 3:00 (`frames/t00180.jpg`); `fix-police-b/11-the-road-back`:
  heat 0, cops 0 through Mallone's chase 0:18-2:07 and the rest of the scene (`frames/t00060.jpg`).
- [x] **P43 A failed story chase is never set up again (11).** `11-the-road-back-try1` 0:46: after
  FLOGGED ("JOB LOST: you were in no state to finish it") `story_n` stays 1 with the same objective;
  Mallone's lads beat him, he is NICKED at 1:25, and three gang cars stand parked with nobody
  chasing (2:10-4:48, `frames/t00047.jpg`). The stage only finished when the run drove to its mark
  with no pursuers. Same family as P1. Likely `core/src/story/director.rs` (a stage's job failing).
  Fixed when: a failed chase restarts with its motors.
- [x] **P44 Going down: no fade, back on the street beside the wreck, and cash jumps.** FLOGGED
  ("Patched up at the General") puts him 82-92 m away on the street with no fade (`continuous`
  26:25 and 71:18, `frames/t01585.jpg`, `t04279.jpg`; `11-the-road-back-try1` 0:50 inside Mallone's
  ground, beaten again); cash goes from £129 to £2,908 (`10` 1:59-2:07) and from £141 to £1,533
  (`11` 0:51) while the hospital charges £14-£122. Likely `core/src/sim.rs` (respawn, cash from
  wrecks). Fixed when: he wakes at the General behind a fade and his cash only goes down.
  **Done.** Causes: `respawn` (`sim/hazards.rs`) moved him 90 m to a street with no fade, and
  charged a tenth of the cash he had on waking, not the sum `end_run` had shown; and bounties were
  paid for wrecks that were not his and while he was down: a car that rammed him was marked his
  (`collide_cars`, `sim/cars.rs`: `p_hit` for any car touching his), so a roadblock burning paid
  £500 a police car (`explode_car`), £200 an officer caught in it (`hurt_human`) and £2,000 for a
  chopper brought down by any blast (`update_heli`): the £129 to £2,908 in 10 (about £1,220 at the
  FLOGGED, more burning after). Fix: the bill or fine is taken in `end_run`, the sum it says;
  nothing is paid while he is down; a collision is his only when he drove into the other car;
  the screen fades out over the last 1.5 s before he is moved and back in after (`Sim::down_fade`,
  told to the page as the story's fade, in a scene or not; `executor-wasm/main.js` shows it); in a
  story scene he wakes where the stage he was on began (`StoryHold::retry`, recorded when a stage
  begins), and the scene's own police car and constable are left. Outside a scene he still wakes
  on a street near by: the town has no General to put him at yet. Proof: tests
  `going_down_fades_costs_what_it_says_and_puts_him_back_at_the_retry`, `a_car_that_rams_him_is_not_his_wreck`;
  `fix-police-b/11-the-road-back` 7:46 FLOGGED (£39) with the screen going down to black
  (`frames/t00466.jpg`, `t00469.jpg`); the wrecked-van run under P1.
- [x] **P45 In 11's hide talk Ladjo's lines cut to the constable 126 m away.**
  `11-the-road-back-try1` 20:12 (`frames/t01213.jpg`): for m4 and m8 the camera sits behind the
  constable at the Garth Road roadblock with the LADJO subtitle and no Ladjo. Likely
  `core/src/story/director.rs` (talk shot speaker lookup picks the cast `constable`). Fixed when:
  his lines are shot on him.
- [x] **P46 11's marks: no way out the back, Number 31's door on a fence.** The `ginnel` target is
  25 m away across a garden fence with no gap (`11-the-road-back-try1` 21:02, `frames/t01262.jpg`;
  the run jumped in both runs); `door31` puts the beam on the party fence between two gardens
  (10:36, `t00636.jpg`). Likely `story/scenes/11-the-road-back.txt` marks, `core/src/town` back
  gardens. Fixed when: he can walk both.
- [x] **P47 The viaduct: he cannot walk onto the deck, and the deck is not cleared for the scene.**
  `11-the-viaduct` 0:25-1:10: the walk from `approach` drops him onto the field under the arches
  (y 22 to 12), stuck in the dark until the run jumps (`frames/t00025.jpg`); in the confrontation a
  horse and trap ("Get on the trap" in the cut), two strangers and a queue of cars, one driving
  between him and Mallone (`t00071.jpg`, `t00093.jpg`, `t00140.jpg`); Mallone's car is along the
  kerb, not across the road; after the fight Ladjo stands inside Mallone, who lies flat, then stands
  at the parapet during "he left Mallone sat on the road" (`t00122.jpg`, `t00155.jpg`); the fight is
  over in 10 s at 100 hp. Likely `story/scenes/11-the-viaduct.txt` (marks, vehicle),
  `core/src/story/director.rs` (clear the set; after-fight placement), `core/src/fight.rs`. Fixed
  when: the lines sheet shows an empty deck with the car across it and Mallone sat on the road.
- [x] **P48 The sky at 03:00 is a lavender dusk, and first light reads as hazy noon.**
  `11-the-road-back-try1` 24:32 and `11-the-viaduct` throughout (`frames/t00155.jpg`): no "town lights
  below, moor dark behind him"; `12-home` 3:06 the camp milky white and bleached (`ev/e001867.jpg`).
  Likely `webgpu/src/sky.rs` (hours 3 and 5). Fixed when: 03:00 is night and 05:00 a warm low light.
  **Done.** Cause: the sun was midsummer's at 54.6 N on solar time (`core/src/sun.rs`), which never
  goes more than 12 degrees down: 03:00 was 3 degrees down (twilight) and 06:00 nineteen degrees
  up. Fix: mid-August (declination 15) on summer time: 03:00 16 degrees down (night, stars), 05:00
  4 down (first light), sunrise about 05:30, 06:00 4 up, noon 50 up at 13:00, sunset about 20:30;
  the compass turned so the opening hour's sun keeps the painted sky's bearing. The lamps follow
  the sun (on below 3 degrees) instead of fixed hours. WebGPU's early morning (sunrise till 20
  degrees up) is graded a little cooler and softer (`morning_cool`, `morning_soft`). Proof:
  `out/sheets/tod-webgpu.jpg` and `tod-webgl.jpg`; `story-11-the-viaduct` (night, town lights
  below); test `default_hour_puts_the_sun_where_the_painted_sky_has_it` checks the hours.
- [x] **P49 12's homecoming: no horses on the skyline, no bale, no fire, horses in the camp.**
  `12-home` 3:28 "xwide on horses" is an empty fence (`ev/e002087.jpg`; reused in 12-the-papers);
  Abraham sits on nothing (`ev/e002179.jpg`, the bale is there in 12-the-papers); the fire is a dark
  slab with a kettle box floating on a post (`ev/e002009.jpg`); horses stand behind the fire and at
  his shoulder; the closing crane shot has a black blob in front (`ev/e002263.jpg`); "close on
  sophi" puts her face at the bottom edge (`ev/e000177.jpg`); the last drive's HUD is English
  though beat 12 has it all in Romanes (`frames/t00036.jpg`); no patrin on the gatepost. Likely
  `story/scenes/12-home.txt`, `core/src/animals.rs` (the camp herd), the camp's fire. Fixed when:
  each shows in the lines sheet.
  **Done (the staging: horses, bale, fire; the rest is others').** Causes: the camp's two cobs are
  put out in Raven Gill Intake, 65 m from the camp, by the camp's own block, and a loose horse
  kept to the middle of its block, so they walked over to the fire (one was the black blob under
  the crane shot); a scene's props were dropped with the rest when their block was not loaded,
  and 12-home starts 750 m off on the moor road, so the bale went before he got there; and the
  fire was never lit, a flat black square with a box for a kettle. Fix: a horse put out away from
  its block's middle keeps to its own ground (`animals.rs`); story props are kept (`Prop::keep`);
  `burn <mark> <secs> low` lights a camp fire (low flames, `Fx::Hearth`, pale smoke) and 12-home
  and 12-the-papers light it; the hearth is a round bed of ash with charcoal, four logs leant
  together and a round kettle with lid, spout and hook (`town/graph.rs` `camp`); the horses shot
  is from low in the intake (`horsecam`) so the cobs stand against the sky. Proof:
  `fix-cont/12-home` `ev/e002088.jpg` (the cobs against the sky), `e002010.jpg` and `e002180.jpg`
  (the fire lit, Abraham on the bale, no horse in the camp), `e002264.jpg` (crane shot clear,
  smoke off the fire, the cobs in the intake); `fix-cont/12-the-papers` `ev/e000306.jpg`; test
  `the_homecoming_has_its_bale_its_fire_and_the_cobs_out_in_the_intake`. Left: "close on sophi"
  (cut framing, P13-P21), the drive's HUD in English (P38-P41), the patrin prop (story S6, S10).
- [x] **P50 12-the-papers: the Gazette front pages are faint title text over the scene.**
  `12-the-papers` 0:40 (`ev/e000399.jpg`): cream text with no page, pale sub-lines on a pale sky,
  "JAILBIRD PROPHET" across Abraham's face and on past its line; a dark untextured slab at the
  camp's edge (`ev/e000161.jpg`). Likely the cut's titles in `executor-wasm/main.js` (a front page),
  `story/scenes/12-the-papers.txt` durations. Fixed when: each headline reads as a front page.
  **Done.** Cause: the front pages were the cut's `title` (big cream text over the picture, the
  paper's name in the small line). Fix: a cut event `paper "<headline>" "<standfirst>" <secs>`
  puts up the Skelby Gazette's front page (`executor-wasm` `#spaper`, both clients): masthead and
  ears, a dateline rule, the headline in heavy capitals, the standfirst, a halftone picture and
  columns of print on newsprint, tipped and turning in, to the right of the shot's subject and
  clear of the subtitles; each page is up for its own shot only. A made-up paper, no real
  paper's name or masthead. Proof: `fix-cont/12-the-papers` `ev/e000162.jpg` ('SKIN AND BONE'
  JAILED), `e000306.jpg` (JAILBIRD 'PROPHET' over the cobs), `e000400.jpg` (gone with its shot,
  Abraham's face clear), `e000480.jpg` (CASH FOR ACCESS). The dark slab at the camp's edge
  (`e000161.jpg`) is not looked into here.
- [x] **P52 School Lane is shut by something solid 18 m past its bend by The Miners Arms.** The
  drive to the viaduct in `int5/11-the-road-back` and `int5b/11-the-road-back` (7:07 and 7:27):
  at 47 km/h westbound on the middle of School Lane the car stops dead at x = -1018.5 (z -340 to
  -347) every time, slides along it, and backing up and driving at it again burns the car out
  until he goes down. The road graph (`core/map/network.txt` School Lane `-898,-240 -1000,-335
  -1120,-380`) runs straight through there, but the game's own `way -1004 -336 -1040 -350 1.2`
  goes round it by (-1022, -335), and a hatch put in the lane there (`cartp lane -1005 -337
  -1.93`, W for 4 s) ends against it at (-1018.4, -350) with 27 damage, on a pavement by a
  hedged green (scenario steps below, shots `sl-aerial`, `sl-drove`). From the air the bend is
  laid as the pub's car park (bays and lamp posts on the road's line), with a hedge and a
  green beyond it where the lane should carry on. Likely `core/src/town/graph.rs` /
  `town/places.rs` (the pub's lot over the road) or the road's tile at the bend. Repro:
  `harness/remote.sh do "tp -1006 -337 -1.93; wait 4; aerial 30 20 250; wait 1.5; shot sl-aerial; aerial off; spawn hatch; wait 0.4; mount; wait 2; cartp lane -1005 -337 -1.93; wait 1; key w down; wait 4; key w up; state drove; shot sl-drove"`.
  Fixed when: a car driven west along School Lane's middle from the bend passes x -1030 with
  no damage, and `way` between those points is a straight line.
  **Done** by the town's P26 (merge `ec02d81`): The Miners Arms' site stood across School Lane
  with its walls in the carriageway; it is now paved and walled only off the roads
  (`graph::site_paving`, it could not be moved clear), and no building stands in a road
  (`no_building_stands_on_a_road_or_its_pavement`). The repro on WebGL (slot `intA`, `p52b`):
  from (-1006, -337) heading west, the hatch passes x -1029 at 85 km/h and -1048 at 108 km/h
  with `car_hp` 85 throughout (3 knocked off further on at 108 km/h, past -1060); `way -1004
  -336 -1040 -350 1.2` is the straight line `-1004.0,-336.0;-1040.0,-350.0`.

## Polish pass (batch `polish`, 2026-11-25)

After the staging fixes (P13-P21), continuity (P49) and the closer conversation camera (mouth.md
M12): STORY.md section 8's ten key shots looked at one by one, and scenes 02 to 08 played again.
Paths under `harness/out/` (`webgpu/story-*`, `cutscenes/`, `playthrough/polish/`).

- [ ] **P53 The call (08) is not one shot through the glass.** STORY.md section 8: "One shot through
  the glass; Mallone only as a voice". The kiosk is solid (one 1 m collider), so the cut stands
  him outside it in the doorway (`mark box`, 0.85 m east of its middle) and the close-up from the
  north side frames the red door beside him. Tried here and taken out again: a hollow kiosk (back
  and kick panels as `Obb`s, the door side open) with him inside at the phone and a small lamp
  in its roof; he stood inside, but on WebGPU at night the panes read as near-opaque dark red and
  he could not be seen through them (`webgpu/story-08-the-ordeal` 12-13 of that try: an empty
  kiosk; a cap behind dark glass). Needs see-through kiosk glass at night (`webgpu/src/mats.rs`,
  the `glass` surface of `PropModel::PhoneBox`) before the hollow kiosk is worth having. Fixed
  when: story-08's call close-up shows his face through the panes.
- [ ] **P54 The Green (02) has none of its three images.** STORY.md section 8: "Hand on the
  wagon's paint; the empty tether; the newspaper". 02 has no cut scene: the tether is a bare stake
  in a wide (`webgpu/story-02-the-green` 03-04), nobody touches the varder, and no paper is in
  the scene (the Gazette board is 01's and 03's). A short cut at the `tether` stage (a `gesture`
  of a hand to the paint, a close on the stake) is scene writing, not staging. Fixed when: the
  lines sheet of 02 shows the hand on the paint and the empty tether close.
- [ ] **P55 The offer (03): Garbo stands by the trap, not leaning on it.** STORY.md section 8: "Garbo
  leans on the trap; cob shifts; Ladjo never looks at him". Since P15 he stands a step clear of it
  (`off_vehicles`), there is no lean pose (`gesture::POSES` `lean` has none of its own), and the
  cob stands still (`webgpu/story-03-graft` 08, 12). Ladjo's looking away holds. Likely a lean
  pose with hands on the trap's rail (`render/people.rs`), let through `off_vehicles` for it.
- [ ] **P56 07's decide talk loses Abraham on the wagon step.** Over his shoulder for Ladjo's
  lines the camera stands against the wagon and he is out of frame; his own lines are far and
  small (`webgpu/story-07-the-approach` 01; `cutscenes/07-the-approach`). The talk camera's
  shoulder places are for two people standing; a sat listener needs the camera lower and nearer
  his side. Likely `talk_camera` (`core/src/story/director/camera.rs`).

## Hand-overs (only seen in `--continuous`)

- [x] **P51 What one scene leaves behind shows in the next.** `continuous` 31:39-31:46: market day
  to the horse fair, Sophi still stands in her van's door seven hours later with a passer-by
  inside her (`frames/t01900.jpg`); 54:37: her van still parked at the market as 08 says she is
  gone (`t03277.jpg`); 07 to 08 (`start pitch teleport`) is a 2 km jump and an hour change on a
  plain camera cut with no fade (`t03276.jpg`); 08 to 09 the camera stays jammed against the phone
  box for 40 s (`t03725.jpg`); 09's last narration is cut 9.6 s into its take by 10's first line
  (`t04146.jpg`); 10 opens with him standing while the narration says he sat (`t04164.jpg`). With
  P3, P5, P7, P8 and P9. Likely `core/src/story/director.rs` (follow-on start: clear the last
  scene's cast and vehicles out of sight, fade a teleport, wait for the last take),
  `director/sight.rs`. Fixed when: `--continuous` shows none of these.

  Done: at the dip's black the last scene's leftovers, what jobs left and cars still burning go;
  a teleport follow-on happens at black; the dip waits for a take still playing.
  `fix-handover/continuous` 32:04-32:08 market day into the fair: Sophi and her van gone
  (`frames/t01924.jpg`, `t01928.jpg`); 63:33-63:38 07 into 08's 2 km move under the fade
  (`t03813.jpg`, `t03818.jpg`). Not changed: 08's van is 08's own ("Her van's still here"); the
  camera in the phone box at 08 into 09 is the follow camera inside a prop (P29); 10 opening on
  him standing is 10's staging.

## Continuous run with the days played (batch `ptE`, 2026-11-26)

`node playthrough.mjs --continuous --batch ptE` on main `175c09a` (the author's voice in), WebGPU,
on the build machine: 01 to 12-the-papers in one run (2 h 14 min of play), with the week before
the fair played a block at a time (`days-1`: Monday's night, Tuesday's chores, the hay job, the
evening with Abraham, Tuesday's night, Wednesday's evening into 05; `days-2`: Wednesday's night,
Thursday's evening, the last night into 06). Every block of the days reached its goal on its first
try: no day skipped, no errand left, no game fault found in the days. `ptE/06-market-day` is 06
played again alone after the tool learned to go on with a job (the stall's fourth sale). Report,
videos and sheets on the build machine (`eggbox/cag-work/pt/harness/out/playthrough/ptE/`).

- [ ] **P60 A new subtitle's first frame lies over the minimap and the district.** `ptE/continuous`
  92:34 (08's `call`, narration over play) and `ptE/06-market-day` 0:32 (Sophi's line on the
  drive in): the `overlap` check finds the subtitle box at x 190-1090 over `#map` and `#district`
  for 0.25 s, then it is narrowed (`06-market-day/frames/t00032.jpg`). P38's `layoutHud` places a
  subtitle the frame after it appears, not the frame it does. Low. Likely `executor-wasm/main.js`
  (`layoutHud` / `drawStory`: lay out before the box is shown). Fixed when: no `overlap` finding in
  a re-run of 06-market-day and 08.
- [ ] **P61 Somebody stands inside a wall on the Market Place for eight minutes (08), and on the
  Green (07).** `ptE/continuous` 85:41-93:38, 08's `saturday` stage about Skelby Market Place
  ((-595, -581)): `humans_in_walls` 1 the whole time; 67:57-69:08, 07's `decide` on The Green
  ((-64, -48)), 71 s. The frames do not show who (`frames/t05141.jpg` is the fade; the count has no
  position). Med. Likely a market trader or a scene's cast put on a spot inside a stall or a
  wall (`core/src/crowd.rs` `place_spots`, `world::inside_solid`; the cast's marks in
  `story/scenes/08-the-ordeal.txt`, `07-the-approach.txt`). Fixed when: `humans_in_walls` stays 0
  through 07 and 08 (and a snapshot field saying where the one inside is would make it findable).

## Notes on the tool's own limits (not game bugs)

- The driver follows the road graph and can be blocked where a player would steer round; a
  blocked journey falls back to the scenario's jump and shows as a `travel` finding. Those in this
  batch that are game bugs are tasks above (P26, P31, P46, P47); the rest are the driver.
- `story mount` (as the scenarios do) puts him on a scene vehicle wherever he is: the 190 m jump of
  P8 and the jump back onto the trap at 07's `camp` stage come from that, not from the game alone.
- `02-the-green-try1` and `11-the-road-back-try1` are runs where the tool itself went wrong (it
  stopped short of the trap; it took a failed stage for a finished one) and fell a stage behind;
  their videos still show the game bugs cited, but their timeouts and "stage took" findings are
  the tool's. `continuous-try1` stopped in 04 on P3 before the tool learned to get down.
- Fixed in the tool (batch `fix-tool`): in `int5`/`int5b` 11-the-road-back the tool sent its
  `story goto` while he was down after the School Lane crashes (P52), which did nothing, and
  never travelled again; it drove onto the garden paths of the door stages (n31, n14, door) and
  up to Maureen's door, so the hide talk was shot through the car. It now waits out going down
  and plans again from where he wakes, sends nothing while he is down, slows for bends and
  junctions and backs up and steers past what it hits, parks at the kerb and walks to a target
  off the road or a talk, and logs `tool_fallback`; the report counts the tool's findings apart
  from the game's (`harness/docs/playthrough.md`).
- Fixed in the tool (batch `ptE`): the days before the fair stopped the continuous run after
  `days-2` in `intD` (the hay job failed, the bed was never offered, 06 never began). The causes
  were the tool's: it walked on through stop and searches (heat, then flogged or nicked), drove
  up to the bed in a car (no offer from a vehicle) and kept driving a burning car, the
  scenario's `tp` to his motor and its exact `job_items == 1` waits did not fit real play, and
  nothing tried a failed block again. The days are now played a block at a time with goals,
  retries, a diagnosis of the game's fault or the tool's, and fallbacks (`docs/playthrough.md`).
  The same run found two more of the tool's: a stall's fourth sale had no `job goto` in 06's
  scenario (the tool now goes on with a job while its end is waited for), and 12-the-papers'
  `gz6` and `gzend` waits time out because the tool does not play the scenario's `record demo
  chaotic` (the player's own record decides the sixth page): neither is a game bug.
