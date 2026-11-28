# Playthrough: Scenes that cannot be finished or break as played

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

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
- [x] **P64 Up past 05:00 on a job, he never nods off and the calendar stays on Monday all the
  next day.** Batch `gpu-2026-11-27` (2026-11-27, main `0cf9068`, the clock running: `--clock`),
  `continuous` 37:32-69:00 (vt 2252-4139, days-1): Monday evening after 04 he took the hay job
  off Maureen's board at 00:00 (the board offers it at midnight), was flogged at about 01:00,
  took it again at 04:50 and was on it at 05:00, so `DOZE` passed him by (as `days.rs` says: not
  on a job). The job was done at 09:00 and the day never turned: `story_day` stayed `mon` from
  09:00 to 14:00 (log at vt 3345-3903), the HUD still "Monday, four days till the fair",
  Tuesday's evening with Abraham (`days-tue`) not offered, and the chores not offered either. Only
  going to bed at 14:00 brought Tuesday (07:00), so Tuesday was lost. A tester who works through
  the night meets a calendar that no longer matches the daylight. Likely
  `core/src/story/director/days.rs` (`DOZE`: nod off once the job is done or failed, while it is
  still the small hours or the morning; or turn the calendar at 05:00 whatever he is doing).
  Repro: `scenarios/days-clock.hw` with a job taken at 04:30 (`job start hay` near the board).
  Fixed when: up through 05:00 on a job, he nods off (or the day turns) when the job ends, and
  `story_day` is `tue` by the next morning.
  **Done, 2026-11-28.** The day used to turn only under the doze's or the bed's dip, and the
  doze needed him free at five. Now the calendar turns at 05:00 whatever he is doing
  (`Director::calendar`, every frame, scene or no scene: the rule is in `docs/story/days.md`):
  the new day's errands are offered at once, a job in hand is left alone, he nods off when he is
  next free if that is before seven (after seven he has been up all night), bed between five
  and seven is the rest of that night, and a scene the calendar brings (05, 06) waits for a job
  in hand. Tests `story::director::days::tests` (on a job, on foot, in a motor, wanted, down, in
  the middle of a line, Thursday's night on a job); scenario `days-job-night` (the repro: a hay
  job at 04:30, `story_day` `tue` at five with the job still on).
