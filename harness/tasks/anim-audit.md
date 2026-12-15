# The animation audit's findings (AQ)

From the animation audit (`harness/remote.sh anim`, `harness/docs/anim.md`) run on b004ad35 on
2026-12-14: 205 checks, 5,461 measures, nothing worse or better than the baseline; 953 findings
past where they start to show, in 105 groups (one likely cause in one piece of code), ranked by
priority (severity x how often the player meets it; `harness/anim/recs.mjs`). One task a group,
in that order. The causes are the audit's likely ones, not proven: read the code first.

Each task: **fixed** when its measures fall under where they start to show (`BAD` in
`harness/anim/recs.mjs`) in `CAG_SLOT=<slot> harness/remote.sh anim --only '<check>'`, with no
other measure worse in a full `harness/remote.sh anim`; then re-bless the baseline
(`anim --bless`) and say in the commit which measures moved. A feel change gets a rule to compare
it in play (`core/src/compare.rs`), and the author judges it by playing. To see the frame a
measure points at: `ANIMQA_DUMP=<check>`.

Tasks marked *parked* are foot slide on Ladjo's own running, sprinting, turning and jumps: the
author has judged his running fine, so they wait until asked.

## Housekeeping

- [x] **AQ0 Give the police checks an owner, and the new measures a rule.** The audit has no
  owner for `fight.police.crowd`, `fight.police.officer`, `fight.police.shove_close`,
  `fight.police.body_close`, `fight.police.officer_down`, `police.truncheon.squared`,
  `police.truncheon.drawn`, `police.truncheon.chase`, `police.truncheon.arrive` (their groups show
  "?" below), and no rule for `carried_glide_s`, `carried_glide_peak_cm_s`, `hip_drop_cm`,
  `clip_max_cm`. Add them to `OWNERS` and `RULES` in `harness/anim/recs.mjs` (the officers are
  posed in `core/src/truncheons.rs` and `core/src/boxing.rs`). Fixed: the report lists no checks
  without an owner and no measures without a rule. Size small. Do first: it names the code for
  the "?" tasks.
  *Done: owners `police-fight` (him against officers: `boxing.rs`, `fight.rs` `box_auto`), `police` (the officer squared up: `truncheons.rs`, `boxing.rs`, `fight.rs` `fighter_update`), `police-chase` (`sim/police.rs` `cop_update`), `police-down` (`floor_gait`, `truncheons::floored_from`); rules `apart` (clip), `bow` (bow, hip drop; a slip's duck is not a fault, `IGNORE`), `glide` (carried glide).*

## The top ten
- [ ] **AQ1 Turning on the spot and on the move: slide.** Priority 20.2, size large.
  The player sees: his feet skate while they are planted, 430 cm/s on average, in `foot.sprint.circle` and 6 more checks.
  Measured: `foot.sprint.circle` foot_slide_cm_s 430 cm/s, 53.7x where it starts to show (8); also `foot.run.turn.right90` foot_slide_cm_s 209; `foot.run.circle` foot_slide_cm_s 201; `foot.run.turn.about180` foot_slide_cm_s 196; `foot.sprint.circle` foot_slide_peak_cm_s 834 f32 heel_l; `foot.turn_spot.about180` foot_slide_peak_cm_s 775 f13 ball_r; and 10 more.
  Likely cause: the figure is turned as a whole about his middle (its heading, `turn_to`), so a foot that is down is swept round with him; on the move the gait's swing and `gait_rate` do not follow the slower speed of a turn either.
  Where to look: `core/src/sim/moves.rs` (`turn_to`); `core/src/render/people.rs` (`pose_figure`, `leg_angles`).
  Fix: step round: pin a planted foot while the heading turns and move it in steps (a turn-in-place step), and on the move scale the stride to the speed round the curve.
  *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [x] **AQ2 Sat at the wheel: root pop.** Priority 18.7, size medium. *Done: the steer and brake were a crash at 45 m/s into the walls at the street's end (the staging, now on the open field west of Cold Keld); the pull away's pops a wheel flicking on and off a kerb's line (the rule `kerbspring`, `render/kerbspring.rs`); and he sits to the car's pull, brake, knocks and turns (the rule `drivelife`, `render/drivelife.rs`). The `car.*.sat` hand jerk at f4 (1.01 to 1.05x) is the end of the get-in's blend, left to AQ4.*
  The player sees: his whole body jumps 36.6 cm in one frame (f36), in `car.drive.steer` and 12 more checks.
  Measured: `car.drive.steer` root_pop_cm 36.6 f36 cm, 9.16x where it starts to show (4); also `car.drive.steer` jerk_peak 112116 f26 hand_r; `car.drive.brake` jerk_peak 45843 f36 foot_r; `car.drive.pull_away` jerk_peak 20933 f175 head; `car.drive.brake` root_pop_cm 11.6 f37; `car.bus.sat` jerk_peak 3153 f4 hand_r; and 9 more.
  Likely cause: the driver is fixed in the car's frame (`seated_gait`), so his root goes exactly as the car does: a pop here is the car's own movement (in `car.drive.steer` at f36 the car, at 28 cm a frame, stops dead against something and comes back 8 cm), and nothing in him gives.
  Where to look: `core/src/render/people.rs` (`seated_gait`, `sync_player`); `core/src/render/cars.rs` (`car_frame`).
  Fix: first see whether the play runs into something (`core/src/render/animqa/checks.rs`); if a knock should read, give his body a spring against the car's acceleration (the head and trunk thrown and coming back).
  Copy: `render/scooters.rs` `Life`: braced against the pull, pitched by the brake (`BRACE`, `PITCH`).
- [ ] **AQ3 Standing, the run and the sprint: slide.** Priority 18.5, size medium.
  The player sees: his feet skate while they are planted, 285 cm/s on average, in `foot.sprint` and 6 more checks.
  Measured: `foot.sprint` foot_slide_cm_s 285 cm/s, 35.6x where it starts to show (8); also `foot.sprint.start` foot_slide_cm_s 239; `foot.side_step` foot_slide_cm_s 209; `foot.run` foot_slide_cm_s 198; `foot.run.start` foot_slide_cm_s 180; `foot.sprint` foot_slide_peak_cm_s 833 f118 heel_r; and 9 more.
  Likely cause: the swing (`amp`, `knee_swing` in `people::pose_figure`, the sprint's `moves::sprint`) and the cycle rate (`sim/people.rs` `gait_rate`) are separate curves of speed; where they do not match, a planted foot is carried back at a speed other than his.
  Where to look: `core/src/render/people.rs` (`pose_figure`, `leg_angles`); `core/src/sim/people.rs` (`gait_rate`); `core/src/render/moves.rs` (`sprint`).
  Fix: make the leg's swing follow speed over cycle rate so a planted foot stands still, or pin a planted foot (foot IK to where it came down, as the hooves are).
  *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [x] **AQ4 Getting in and out of a car: pose pop.** Priority 16.5, size medium.
  *Done (rule `boardease`, branch `aq4-board`): the run to the door eased up and down and its corners rounded (`update_board`), the turn on a spring, the hands taken to the wheel through the In stage and off it through the Out, the duck eased; worst get_in pop 20.4 -> 11.0 cm, jerk 67592 -> 17884; get_out 4.9 -> 2.5 cm; sat 3.3 -> 0.02. What is left in get_in is the 6 m/s run's own footfalls (AQ5).*
  The player sees: his left foot snaps 20.4 cm in one frame (f38 sole_l), in `car.bus.get_in` and 20 more checks.
  Measured: `car.bus.get_in` pose_pop_cm 20.4 f38 sole_l cm, 5.11x where it starts to show (4); also `car.hatch.get_in` jerk_peak 67592 f40 foot_l; `car.horsebox.get_in` jerk_peak 63108 f14 hand_l; `car.van.get_in` jerk_peak 62152 f14 hand_l; `car.bus.get_in` jerk_peak 61134 f5 hand_l; `car.jeep.get_in` jerk_peak 60739 f13 hand_l; and 112 more.
  Likely cause: `board_pose` shapes him by the stage and its `k` (the hand to the handle, the fold, the duck, `SEAT_SINK`, drawn `SEAT_SCALE` smaller as he settles), but where he is comes from the simulation (`Sim::update_board`), so a pop at a stage's start (`in.root_pop_cm`) is his root moved there; the inside leg is folded by its own curve (`g.sit[near]`) ahead of the other.
  Where to look: `core/src/render/people.rs` (`board_pose`, `sync_player`); `core/src/sim/people.rs` (`update_board`); `core/src/render/doors.rs`.
  Fix: see which part jumps at the frame given (`ANIMQA_DUMP=<check>`): a root moved by `update_board` wants easing there; a leg past its range wants the fold's thigh and knee kept together.
- [ ] **AQ5 Standing, the run and the sprint: pose pop.** Priority 13.9, size medium.
  The player sees: his right foot snaps 11.9 cm in one frame (f23 sole_r), in `foot.sprint.start` and 6 more checks.
  Measured: `foot.sprint.start` pose_pop_cm 11.9 f23 sole_r cm, 2.97x where it starts to show (4); also `foot.sprint.start` jerk_peak 37440 f9 hand_r; `foot.sprint.stop` jerk_peak 31759 f52 hand_l; `foot.sprint` jerk_peak 29401 f142 hand_l; `foot.run.stop` jerk_peak 11567 f11 foot_l; `foot.sprint` root_pop_cm 11.4 f143; and 16 more.
  Likely cause: a pose switched in a frame: a key or a weight that steps, or an IK target that jumps.
  Where to look: `core/src/render/people.rs` (`pose_figure`, `leg_angles`); `core/src/sim/people.rs` (`gait_rate`); `core/src/render/moves.rs` (`sprint`).
  Fix: ease the weight (`blend::Tween`, `blend::ease`) or let `blend::Inertia` catch it (keep the joint out of the `fast` mask).
- [ ] **AQ6 The jumps: slide.** Priority 13.6, size medium.
  The player sees: his feet skate while they are planted, 441 cm/s on average, in `foot.jump.sprint_rollout` and 2 more checks.
  Measured: `foot.jump.sprint_rollout` foot_slide_cm_s 441 cm/s, 55.2x where it starts to show (8); also `foot.jump.run` foot_slide_cm_s 208; `foot.jump.sprint_rollout` foot_slide_peak_cm_s 838 f3 ball_l; `foot.jump.run` foot_slide_peak_cm_s 430 f100 heel_l; `foot.jump.sprint_rollout` sink_cm 3.24 f3 ball_r; `foot.jump.stand` foot_slide_peak_cm_s 63.8 f67 ball_r.
  Likely cause: the stride or the cycle rate does not match the ground speed: a planted foot is carried back slower or faster than he goes.
  Where to look: `core/src/render/moves.rs` (`pose`, `air`, `land`, `crouch`).
  Fix: make the leg's swing follow speed over cycle rate so a planted foot stands still, or pin a planted foot (foot IK to where it came down, as the hooves are).
  *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [x] **AQ7 Riding the bike: jerk.** Priority 13.3, size small. *Done (branch `aq7-bikehead`, rule `motohead`): the bike as drawn eases what the simulation starts and stops in a frame (its lean's clamped roll, the front's set-rate rise and drop, the foot put down and the hips' slide, and the ground's creases: a few cm of give on its springs, a wheelie pitched by the slope under the back tyre); the head's `jerk_peak` 5,400 to 32,000 -> 770 to 2,000 m/s3 on every riding check. AQ23 (sway in a straight pull-away) and AQ25 (the left foot put down at a stop, counted as off its peg) are other causes, left.*
  The player sees: his head is kicked rather than moved (32321 m/s3) (f197 head), in `moto.npc.lad_riding` and 6 more checks.
  Measured: `moto.npc.lad_riding` jerk_peak 32321 f197 head m/s3, 10.8x where it starts to show (3000); also `moto.wheelie` jerk_peak 25776 f112 head; `moto.pull_away` jerk_peak 19010 f1 head; `moto.rear_brake_skid` jerk_peak 6291 f92 head; `moto.turn.right` jerk_peak 5505 f76 head; `moto.weave` jerk_peak 5491 f113 head; and 1 more.
  Likely cause: a curve with a kink: a ramp switched on or off at full rate, a key whose speed steps, a state's pose taken over in one frame on a joint left sharp (`fast`).
  Where to look: `core/src/render/motos.rs` (`rider_gait`, `moto_frame`, `sync_motos`); `core/src/sim/moto.rs`.
  Fix: ease the ends of the ramp (`blend::ease`, `smoother`) or spring the value (`blend::spring`) instead of setting it.
- [ ] **AQ8 Turning on the spot and on the move: root pop.** Priority 13.0, size medium.
  The player sees: his whole body jumps 11.9 cm in one frame (f119), in `foot.sprint.circle` and 6 more checks.
  Measured: `foot.sprint.circle` root_pop_cm 11.9 f119 cm, 2.98x where it starts to show (4); also `foot.sprint.circle` jerk_peak 30131 f119 foot_l; `foot.turn_spot.back90` jerk_peak 12392 f4 foot_l; `foot.turn_spot.about180` jerk_peak 8921 f4 foot_r; `foot.sprint.circle` pose_pop_cm 11.3 f221 toe_r; `foot.run.circle` jerk_peak 7703 f156 foot_r; and 9 more.
  Likely cause: the root is placed from something that steps: the simulation's position or the ground under him (a teleport, a step, a height taken at one point).
  Where to look: `core/src/sim/moves.rs` (`turn_to`); `core/src/render/people.rs` (`pose_figure`, `leg_angles`).
  Fix: find what moved the root that frame (`ANIMQA_DUMP=<check>`), then ease that height or move the simulation over several frames.
- [ ] **AQ9 Climbing onto a wall or a car: root pop.** Priority 12.6, size large.
  The player sees: his whole body jumps 12.0 cm in one frame (f6), in `foot.mantle.wall` and 1 more check.
  Measured: `foot.mantle.wall` root_pop_cm 12.0 f6 cm, 2.99x where it starts to show (4); also `foot.mantle.car_roof` foot_slide_cm_s 317; `foot.mantle.car_roof` jerk_peak 76677 f11 hand_l; `foot.mantle.wall` jerk_peak 41853 f5 head; `foot.mantle.wall` foot_slide_cm_s 103; `foot.mantle.car_roof` pose_pop_cm 29.7 f12 hand_l; and 17 more.
  Likely cause: nothing poses the climb: `sim/moves.rs` `foot_vertical` puts him on the top in the frame he meets the face (`MANTLE`: x, z and y set to the top at once), and on foot the root is drawn where the simulation has him (`blend::Settle::at`), which is never blended.
  Where to look: `core/src/sim/moves.rs` (`foot_vertical`); `core/src/render/moves.rs` (`pose`).
  Fix: a climb: in the simulation take him up over 0.4 to 0.6 s, and pose it in `render/moves.rs` (hands to the top, a knee up, the hips over).
  Note: the climb was given real time (rule `mantle`) before this run; the 12 cm pop at f6 is what remains: check the cause text against today's `foot_vertical` first.
- [x] **AQ10 Getting on and off the bike: knee.** Priority 12.3, size small. Done (branch `aq10-mountknee`, rule `frontmount`): the keyed tuck (2.4 rad at most) was not the fold; the blend restarted every frame over the bars and carried the knee on to 179. The front mount is now drawn as posed (`mount_gait`: legs and arms `fast`), a foot out of reach eased into it, the hands kept within reach and off the shoulder with the elbows back; knee 179 to 0.
  The player sees: a knee folds past what a knee does (179 degrees) (f36 knee_r), in `moto.mount.front`.
  Measured: `moto.mount.front` knee_backward_deg 179 f36 knee_r deg, 35.8x where it starts to show (5).
  Likely cause: over the bars from in front (`mount_gait`, `Way::Front`) the legs are keyed outright: the `tuck` track bends the knee 2.2 to 2.4 rad (126 to 137 degrees) with the thigh 1.7 to 1.9 rad forward, heel to hip, at 0.42 to 0.56 of the way.
  Where to look: `core/src/render/motos.rs` (`mount_gait`, `leg_ik`, `mount_dip`); `core/src/sim/moto/mount.rs`.
  Fix: bend the knee less in the `tuck` keys and get the height from the hips (the hop) instead.
  Unfinished work toward this, untested: branch `anim-fix-motomount-wip` (an agent stopped mid-way, 2026-12-14).

## The rest, by priority

- [ ] **AQ11 The crouch and the crouch-walk: slide.** Priority 11.9, size medium. Worst: `foot.crouch.run_off` foot_slide_cm_s 248 (+4). Look at `render/people.rs` `pose_figure`. *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [ ] **AQ12 His punches, guard and footwork: pose pop.** Priority 11.9, size medium. Worst: `fight.punch.hook` pose_pop_cm 33.4 f13 hand_l (+31). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ13 His punches, guard and footwork: slide.** Priority 11.7, size medium. Worst: `fight.footwork.circle` foot_slide_cm_s 232 (+16). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ14 The rolls: slide.** Priority 11.2, size medium. Worst: `foot.roll.run` foot_slide_cm_s 197 (+7). Look at `render/moves.rs` `pose`. *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [x] **AQ15 Getting on and off the bike: hand goal.** Priority 11.0, size small. Done with AQ10 (same cause, rule `frontmount`): 90.5 cm to 5.7 (mean 29.1 to 0.07, a blend's tail at the hands' first frames on the board, so no longer a finding). Worst: `moto.mount.front` hand_goal_max_cm 90.5 f21 hand_l. Look at `render/motos.rs` `mount_gait`.
- [ ] **AQ16 Getting on and off the bike: pose pop.** Priority 10.9, size medium. Worst: `moto.dismount.after_front` pose_pop_cm 19.9 f38 hand_l (+43). Look at `render/motos.rs` `mount_gait`.
- [x] **AQ17 Getting in and out of a car: knee.** Priority 10.7, size small. Worst: `car.hatch.get_in` knee_backward_deg 29.5 f40 knee_l (+10). Look at `render/people.rs` `board_pose`.
  *Done with AQ4 (`boardease`): the knee bent back where the blend's inertia broke into the run and the sudden stop, not the fold; 29.5 -> 0.*
- [ ] **AQ18 The crouch and the crouch-walk: pose pop.** Priority 9.9, size medium. Worst: `foot.crouch.run_off` pose_pop_cm 12.1 f10 hand_r (+11). Look at `render/people.rs` `pose_figure`.
- [ ] **AQ19 The jumps: pose pop.** Priority 9.7, size medium. Worst: `foot.jump.sprint_rollout` pose_pop_cm 16.0 f2 sole_r (+11). Look at `render/moves.rs` `pose`.
- [ ] **AQ20 The rolls: pose pop.** Priority 9.6, size medium. Worst: `foot.roll.stand` pose_pop_cm 15.3 f3 sole_l (+15). Look at `render/moves.rs` `pose`.
- [ ] **AQ21 The police officers (owner unknown until AQ0): hand goal.** Priority 9.6, size small. Worst: `fight.police.crowd` hand_goal_max_cm 5749 f797 hand_r.
- [ ] **AQ22 Turning on the spot and on the move: facing.** Priority 9.3, size small. Worst: `foot.turn_spot.about180` facing_lag_max_deg 171 f2 (+4). Look at `sim/moves.rs` `turn_to`.
- [ ] **AQ23 Riding the bike: sway.** Priority 9.0, size medium. Worst: `moto.pull_away` rider_sway_rms_deg 0.01 (+5). Look at `render/motos.rs` `rider_gait`.
- [ ] **AQ24 Riding a mobility scooter: root pop.** Priority 8.8, size medium. Worst: `scooter.turn.left` root_pop_cm 11.5 f64 (+5). Look at `render/scooters.rs` `scooter_gait`.
- [ ] **AQ25 Riding the bike: contact.** Priority 8.3, size small. Worst: `moto.rear_brake_skid` peg_l_max_cm 27.1 f167 (+1). Look at `render/motos.rs` `rider_gait`.
- [ ] **AQ26 The townspeople walking: slide.** Priority 7.7, size medium. Worst: `npc.walker` foot_slide_cm_s 57.6 (+1). Look at `render/people.rs` `pose_figure`.
- [ ] **AQ27 Standing, the run and the sprint: facing.** Priority 6.8, size small. Worst: `foot.side_step` facing_lag_max_deg 96.2 f101. Look at `render/people.rs` `pose_figure`.
- [ ] **AQ28 The police officers (owner unknown until AQ0): pose pop.** Priority 6.7, size medium. Worst: `fight.police.officer_down` pose_pop_cm 44.4 f35 hand_l (+5).
- [ ] **AQ29 Taking a punch, a man throwing one: pose pop.** Priority 6.6, size medium. Worst: `fight.npc.throws.hook` pose_pop_cm 51.9 f16 hand_l (+20). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ30 Getting on and off the bike: slide.** Priority 6.6, size medium. Worst: `moto.dismount.after_front` foot_slide_peak_cm_s 295 f47 heel_r (+7). Look at `render/motos.rs` `mount_gait`.
- [ ] **AQ31 The police officers (owner unknown until AQ0): pose pop.** Priority 6.6, size medium. Worst: `fight.police.crowd` pose_pop_cm 46.0 f608 hand_r (+3).
- [ ] **AQ32 The rolls: facing.** Priority 6.3, size small. Worst: `foot.roll.stand` facing_lag_max_deg 180 f6 (+7). Look at `render/moves.rs` `pose`.
- [ ] **AQ33 The jumps: facing.** Priority 6.3, size small. Worst: `foot.jump.sprint_rollout` facing_lag_max_deg 180 f79 (+1). Look at `render/moves.rs` `pose`.
- [ ] **AQ34 His punches, guard and footwork: facing.** Priority 6.3, size small. Worst: `fight.footwork.in_out` facing_lag_max_deg 180 f62 (+2). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ35 The police officers (owner unknown until AQ0): pose pop.** Priority 6.3, size medium. Worst: `police.truncheon.arrive` pose_pop_cm 47.7 f231 hand_l (+2).
- [ ] **AQ36 The police officers (owner unknown until AQ0): pose pop.** Priority 6.1, size medium. Worst: `fight.police.officer` pose_pop_cm 42.8 f194 hand_l (+3).
- [ ] **AQ37 The police officers (owner unknown until AQ0): pose pop.** Priority 6.0, size medium. Worst: `police.truncheon.squared` pose_pop_cm 26.1 f182 hand_l (+3).
- [ ] **AQ38 The police officers (owner unknown until AQ0): pose pop.** Priority 6.0, size medium. Worst: `police.truncheon.drawn` pose_pop_cm 26.1 f182 hand_l (+3).
- [ ] **AQ39 Riding a mobility scooter: lean.** Priority 6.0, size small. Worst: `scooter.npc.rider` body_lean_ratio 0.03 (+6). Look at `render/scooters.rs` `scooter_gait`.
- [ ] **AQ40 The gun: slide.** Priority 6.0, size medium. Worst: `gun.strafe` foot_slide_cm_s 253 (+1). Look at `render/people.rs` `pose_figure`. *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [ ] **AQ41 The horse and trap: animal pop.** Priority 5.9, size medium. Worst: `trap.drive.move_off` parts_pop_cm 32.5 f162 ear_l (+12). Look at `render/traps.rs` `sync_trap`.
- [ ] **AQ42 Slopes and steps: slide.** Priority 5.9, size medium. Worst: `foot.steps.staithe` foot_slide_cm_s 241 (+4). Look at `render/people.rs` `pose_figure`. *Parked: the author judged his running fine (2026-12-14) and left the foot-slide fix (branch `anim-fix-footslide`) out; take it up only if they ask.*
- [ ] **AQ43 The police officers (owner unknown until AQ0): slide.** Priority 5.8, size medium. Worst: `fight.police.crowd` foot_slide_peak_cm_s 1670 f695 heel_l (+2).
- [ ] **AQ44 Knocked down and getting up: pose pop.** Priority 5.8, size medium. Worst: `fight.npc.get_up` pose_pop_cm 46.6 f1 hand_l (+10). Look at `render/people.rs` `floor_gait`.
- [ ] **AQ45 The police officers (owner unknown until AQ0): pose pop.** Priority 5.7, size medium. Worst: `police.truncheon.chase` pose_pop_cm 21.3 f55 hand_l (+3).
- [ ] **AQ46 Knocked down and getting up: slide.** Priority 5.5, size medium. Worst: `fight.npc.get_up` foot_slide_cm_s 183 (+5). Look at `render/people.rs` `floor_gait`.
- [ ] **AQ47 Getting on and off the scooter, the farm machines and the trap: pose pop.** Priority 5.5, size medium. Worst: `scooter.get_on` pose_pop_cm 19.9 f20 sole_r (+64). Look at `render/people.rs` `board_pose`.
- [ ] **AQ48 Riding a mobility scooter: contact.** Priority 5.4, size small. Worst: `scooter.turn.right` grip_l_max_cm 13.0 f35 (+17). Look at `render/scooters.rs` `scooter_gait`.
- [ ] **AQ49 The horse and trap: contact.** Priority 5.2, size small. Worst: `trap.drive.turn` seat_max_cm 152 f21 (+6). Look at `render/traps.rs` `sync_trap`.
- [ ] **AQ50 The horse and trap: screen off.** Priority 5.2, size small. Worst: `trap.npc.driver_and_horse` screen_off_pct 89.1. Look at `render/traps.rs` `sync_trap`.
- [ ] **AQ51 The gun: edge pop.** Priority 5.0, size medium. Worst: `gun.aim_fire` aim.pose_pop_cm 22.0 f0 hand_l (+7). Look at `render/people.rs` `pose_figure`.
- [ ] **AQ52 The police officers (owner unknown until AQ0): slide.** Priority 4.9, size medium. Worst: `police.truncheon.chase` foot_slide_cm_s 120 (+1).
- [ ] **AQ53 The police officers (owner unknown until AQ0): slide.** Priority 4.7, size medium. Worst: `fight.police.officer` foot_slide_peak_cm_s 781 f358 ball_l (+1).
- [ ] **AQ54 Sat at the wheel: contact.** Priority 4.7, size small. Worst: `car.horsebox.sat` seat_max_cm 11.8 f0 (+12). Look at `render/people.rs` `seated_gait`.
- [ ] **AQ55 The police officers (owner unknown until AQ0): slide.** Priority 4.6, size medium. Worst: `police.truncheon.arrive` foot_slide_peak_cm_s 709 f16 ball_l (+1).
- [ ] **AQ56 The tractor and the quad: root pop.** Priority 4.4, size medium. Worst: `farm.quad.ride` root_pop_cm 7.14 f85 (+3). Look at `render/farmgfx.rs` `quad_gait`.
- [ ] **AQ57 The stray dogs: hoof slide.** Priority 4.2, size medium. Worst: `animal.stray.scratch` hoof_slide_cm_s 75.5 (+7). Look at `beasts.rs` `animate_stray`.
- [ ] **AQ58 The police officers (owner unknown until AQ0): slide.** Priority 4.2, size medium. Worst: `police.truncheon.squared` foot_slide_cm_s 72.2 (+1).
- [ ] **AQ59 The police officers (owner unknown until AQ0): slide.** Priority 4.2, size medium. Worst: `police.truncheon.drawn` foot_slide_cm_s 72.2 (+1).
- [ ] **AQ60 Getting on and off the scooter, the farm machines and the trap: slide.** Priority 4.1, size medium. Worst: `farm.quad.get_off` foot_slide_cm_s 69.1 (+3). Look at `render/people.rs` `board_pose`.
- [ ] **AQ61 Sitting down and getting up: sink.** Priority 3.7, size medium. Worst: `foot.sit.up` sink_cm 13.4 f13 ball_r (+3). Look at `render/people.rs` `seat_fade`.
- [x] **AQ62 Getting in and out of a car: hand goal.** Priority 3.7, size small. Worst: `car.carjack.get_in` hand_goal_max_cm 54.7 f85 hand_l. Look at `render/people.rs` `board_pose`.
  *Done with AQ4 (`boardease`): the seated gait put the hands on the wheel at full weight in one frame; now they go there through the In stage; 56.5 -> 5.7 cm.*
- [ ] **AQ63 The townsfolk with their things: slide.** Priority 3.7, size medium. Worst: `npc.folk.postie` foot_slide_cm_s 51.4 (+7). Look at `render/folk.rs` `hold_folk`.
- [ ] **AQ64 The police officers (owner unknown until AQ0): pose pop.** Priority 3.6, size medium. Worst: `fight.police.body_close` pose_pop_cm 8.96 f10 elbow_r (+4).
- [ ] **AQ65 Swimming and out by a ladder: pose pop.** Priority 3.5, size medium. Worst: `foot.swim.in_and_along` pose_pop_cm 50.4 f86 hand_l (+9). Look at `render/people.rs` `player_on_foot`.
- [ ] **AQ66 Carrying a bale: slide.** Priority 3.5, size medium. Worst: `foot.carry_bale.walk` foot_slide_cm_s 44.5 (+3). Look at `render/people.rs` `hang_bale`.
- [ ] **AQ67 The horse and trap: wheel.** Priority 3.3, size medium. Worst: `trap.drive.turn` hoof_wheel_sink_cm 14.6 f107 wheel1 (+3). Look at `render/traps.rs` `sync_trap`.
- [ ] **AQ68 His punches, guard and footwork: hand goal.** Priority 3.2, size small. Worst: `fight.stand_down` hand_goal_max_cm 6.02 f3 hand_r. Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ69 Taking a punch, a man throwing one: facing.** Priority 3.2, size small. Worst: `fight.hit_by.cross` facing_lag_max_deg 180 f34 (+4). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ70 The police officers (owner unknown until AQ0): facing.** Priority 3.2, size small. Worst: `police.truncheon.chase` facing_lag_max_deg 180 f165.
- [ ] **AQ71 The police officers (owner unknown until AQ0): facing.** Priority 3.2, size small. Worst: `fight.police.officer` facing_lag_max_deg 180 f316.
- [ ] **AQ72 The police officers (owner unknown until AQ0): facing.** Priority 3.2, size small. Worst: `fight.police.crowd` facing_lag_max_deg 180 f148.
- [ ] **AQ73 The police officers (owner unknown until AQ0): screen off.** Priority 3.1, size small. Worst: `fight.police.officer` screen_off_pct 21.9.
- [ ] **AQ74 Taking a punch, a man throwing one: slide.** Priority 3.1, size medium. Worst: `fight.npc.throws.cross` foot_slide_peak_cm_s 262 f89 heel_l (+9). Look at `boxing.rs` `pose_aimed`.
- [ ] **AQ75 Slopes and steps: facing.** Priority 3.1, size small. Worst: `foot.steps.staithe` facing_lag_max_deg 171 f2 (+1). Look at `render/people.rs` `pose_figure`.
- [ ] **AQ76 The police officers (owner unknown until AQ0): facing.** Priority 3.0, size small. Worst: `police.truncheon.arrive` facing_lag_max_deg 165 f16.
- [ ] **AQ77 The horse and trap: hoof slide.** Priority 3.0, size medium. Worst: `trap.drive.turn` hoof_slide_cm_s 30.9. Look at `render/traps.rs` `sync_trap`.
- [ ] **AQ78 The police officers (owner unknown until AQ0): pose pop.** Priority 2.9, size medium. Worst: `fight.police.shove_close` pose_pop_cm 4.08 f2 hand_r (+2).
- [ ] **AQ79 The stray dogs: animal pop.** Priority 2.8, size medium. Worst: `animal.stray.scratch` body_pop_cm 14.0 f51. Look at `beasts.rs` `animate_stray`.
- [ ] **AQ80 Sitting down and getting up: jerk.** Priority 2.8, size small. Worst: `foot.sit.up` jerk_peak 10496 f27 head. Look at `render/people.rs` `seat_fade`.
- [ ] **AQ81 Carrying a bale: pose pop.** Priority 2.8, size medium. Worst: `foot.carry_bale.stop` pose_pop_cm 4.67 f2 sole_l (+1). Look at `render/people.rs` `hang_bale`.
- [ ] **AQ82 Swimming and out by a ladder: slide.** Priority 2.7, size medium. Worst: `foot.swim.in_and_along` foot_slide_cm_s 174 (+3). Look at `render/people.rs` `player_on_foot`.
- [ ] **AQ83 The coursing dog: hoof slide.** Priority 2.7, size medium. Worst: `animal.dog.course_run` hoof_slide_cm_s 174 (+2). Look at `beasts.rs` `animate_dog`.
- [ ] **AQ84 The townspeople walking: jerk.** Priority 2.7, size small. Worst: `npc.walker` jerk_peak 3799 f253 foot_r. Look at `render/people.rs` `pose_figure`.
- [ ] **AQ85 The gestures and story actions: pose pop.** Priority 2.7, size medium. Worst: `act.winarm` pose_pop_cm 26.1 f8 hand_r (+121). Look at `gesture.rs` `body`.
- [ ] **AQ86 Knocked down and getting up: hand goal.** Priority 2.4, size small. Worst: `fight.get_up` hand_goal_max_cm 10.4 f32 hand_l (+2). Look at `render/people.rs` `floor_gait`.
- [ ] **AQ87 Slopes and steps: pose pop.** Priority 2.4, size medium. Worst: `foot.steps.staithe` pose_pop_cm 4.53 f29 sole_r (+3). Look at `render/people.rs` `pose_figure`.
- [ ] **AQ88 The police officers (owner unknown until AQ0): slide.** Priority 2.3, size medium. Worst: `fight.police.officer_down` foot_slide_cm_s 20.1 (+2).
- [ ] **AQ89 The gun: facing.** Priority 2.2, size small. Worst: `gun.strafe` facing_lag_max_deg 90.0 f2. Look at `render/people.rs` `pose_figure`.
- [ ] **AQ90 The gestures and story actions: sink.** Priority 2.2, size medium. Worst: `act.peer` float_cm 40.0 f115 (+8). Look at `gesture.rs` `body`.
- [ ] **AQ91 The police officers (owner unknown until AQ0): wrist in.** Priority 2.1, size small. Worst: `fight.police.officer` wrist_in_trunk_cm 4.36 f364 wrist_r.
- [ ] **AQ92 Knocked down and getting up: knee.** Priority 2.1, size small. Worst: `fight.get_up` knee_backward_deg 10.7 f8 knee_r (+1). Look at `render/people.rs` `floor_gait`.
- [ ] **AQ93 Riding a mobility scooter: steady offset.** Priority 2.0, size small. Worst: `scooter.hard_stop` hand_goal_max_cm 3.72 f0 hand_l (+5). Look at `render/scooters.rs` `scooter_gait`.
- [ ] **AQ94 Getting on and off the scooter, the farm machines and the trap: knee.** Priority 1.8, size small. Worst: `trap.ride_along.get_up` knee_backward_deg 8.82 f56 knee_r. Look at `render/people.rs` `board_pose`.
- [ ] **AQ95 The tractor and the quad: contact.** Priority 1.7, size small. Worst: `farm.tractor.drive` peg_r_max_cm 13.4 f158 (+3). Look at `render/farmgfx.rs` `quad_gait`.
- [ ] **AQ96 The gestures and story actions: hand goal.** Priority 1.7, size small. Worst: `act.feet` hand_goal_max_cm 19.7 f126 hand_r (+3). Look at `gesture.rs` `body`.
- [ ] **AQ97 The police officers (owner unknown until AQ0): hand goal.** Priority 1.5, size small. Worst: `fight.police.officer_down` hand_goal_max_cm 24.0 f23 hand_l.
- [ ] **AQ98 The coursing dog: animal pop.** Priority 1.5, size medium. Worst: `animal.dog.course_run` parts_pop_cm 15.8 f237 hr_l (+2). Look at `beasts.rs` `animate_dog`.
- [ ] **AQ99 The tractor and the quad: wheel.** Priority 1.5, size medium. Worst: `farm.tractor.drive` wheel_sink_cm 2.77 f160 wheel3 (+1). Look at `render/farmgfx.rs` `quad_gait`.
- [ ] **AQ100 A loose horse: animal pop.** Priority 1.5, size medium. Worst: `animal.horse.loose` parts_pop_cm 5.53 f259 hr_l. Look at `beasts.rs` `animate_horse`.
- [ ] **AQ101 Getting on and off the scooter, the farm machines and the trap: hand goal.** Priority 1.4, size small. Worst: `scooter.get_off` hand_goal_max_cm 5.42 f11 hand_l (+3). Look at `render/people.rs` `board_pose`.
- [ ] **AQ102 The tractor and the quad: lean.** Priority 1.4, size medium. Worst: `farm.tractor.drive` body_lean_ratio 0.04. Look at `render/farmgfx.rs` `quad_gait`.
- [ ] **AQ103 The townsfolk with their things: jerk.** Priority 1.4, size small. Worst: `npc.folk.postie` jerk_peak 3898 f130 foot_l (+1). Look at `render/folk.rs` `hold_folk`.
- [ ] **AQ104 The police officers (owner unknown until AQ0): sink.** Priority 1.3, size medium. Worst: `fight.police.body_close` sink_cm 2.55 f14 ball_r.
- [ ] **AQ105 The gestures and story actions: wrist in.** Priority 1.0, size small. Worst: `act.feet` wrist_in_trunk_cm 3.94 f81 wrist_r (+1). Look at `gesture.rs` `body`.
- [ ] **AQ106 The audit's numbers depend on which checks ran before.** `map/src/footing.rs` keeps
  thread-local caches (`LAYS`, `KEPT`), so a play's measures change with the plays run before it
  on the same thread: `moto.brake` `jerk_peak` is 301 with `--only 'moto.*'` and 318 with
  `--only 'car.van.*,moto.brake'` or a full run, on the same code (found by AQ7, 2026-12-15), and
  the last digits of the `car.*` lines move in a bless. `harness/docs/anim.md` says `--only`, order
  and threads change no number. Fixed: each play starts from cleared footing caches (or the caches
  hold nothing a play can see), and a full run, `--only 'moto.*'` and `--only
  'car.van.*,moto.brake'` give the same `moto.brake` numbers to the digit. Size small.
