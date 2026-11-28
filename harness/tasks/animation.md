# Animation: how the characters move

The report behind this list is `docs/animation/report.html` (research in
`docs/animation/research/`): where the movement stands by measure, what people's movement is,
how games solved it, how our code differs and the architecture recommended. The gate for every
task is the movement-quality harness (`harness/docs/animq.md`):

    harness/remote.sh animq --name <task> [--batch <names>]      # compared with animq/baselines/reference.json

A task is done when **its own measure is in the band named** and the comparison printed shows
**no harm**: no check outside its own subject scores lower than in the reference, and the "do no
harm" list (no slower than the build before by more than a fifth, limbs swinging no less than
nine tenths as far) is empty or explained. The author then judges the feel by playing. When a
task lands, take the reference again (`--save animq/baselines/reference.json`) in the same
commit, with the comparison in the commit message. Numbers below are of main at the commit the
report names, against the build before the animation merges (93a66e1).

The order is by how much the player sees. Sizes are agent-hours. "Files" are where the change
is expected; nothing here edits `Sim::step` or `Render::sync`.

## The architecture the tasks build (decided in the report, section 7)

One pipeline, each stage in one obvious place under `core/src/render/pose/`:

1. **The capsule is the truth.** The simulation moves him; posing reads it and never draws him
   anywhere else (no lag on the root, no heading held back by more than a head's turn).
2. **A locomotion model**: the stride's phase from distance travelled, the stride's length from
   speed by people's cadence, a stance and a swing that are not mirror images, feet planted in the
   world while down and the legs solved to them, the pelvis carried by the legs, the lean from
   acceleration.
3. **A pose is a value** (`Pose`: joint angles and a few goals for feet, hands and head), and
   everything that poses him returns one: a stance, an action, a mount. Layers with masks put
   them together; a table of transitions says how long each change takes and on what curve.
4. **Actions as data**: key poses and named curves in a file an action, played by one player.
5. **Springs only for what follows** (head, arms, a settle); **inertialization only where posing
   declares a switch**, never as a net under everything.

## First batch (independent: can run in parallel)

- [ ] **AN1 He is drawn where he is, whatever the frame times.** With uneven frames (as play
  has: a dropped frame doubles the step) the drawn figure falls behind the simulation and the
  camera, which follows the simulation, leaves him behind: `sprint-hitch` `root_lag_max_cm` 492
  (0 before), `off_screen_pct` 31; `run-hitch` 123 cm; at an even step a sprint's start still
  drops him 55 cm back. Cause: `blend::Inertia` blends the root's place, and takes a frame's
  travel that differs from the last frame's by 3 cm (`JUMP_M`) for a jump, though the travel is
  not scaled by the frame's time; every restart adds a frame's travel to the offset. The root's
  place is the simulation's and is never blended (a drop onto a seat or out of a ragdoll is
  posing's to declare: AN2). Files: `render/blend.rs`. Measure: `run-hitch`, `sprint-hitch`,
  `sprint`, `crouch-run`, `bedtime` `root_lag_max_cm` at most 8; `sprint-hitch`
  `off_screen_pct` 0. Size 2. **The author's "the camera loses Ladjo when running forward".**
  (The feel fix in progress may land this: measure it before starting.)
- [ ] **AN2 No damping under the gait.** A blend starts whenever any joint leaves its last
  frame's motion by 7 degrees, and no joint may turn more than 22 degrees a frame: a sprint
  starts 23 blends in 3.6 s and its limbs lose a seventh of their swing (`sprint`
  `knee_swing_max_deg` 111 to 97, `hip_range_deg` 87 to 77, `arm_swing_deg` 98 to 87: the "do
  no harm" list), and the legs no longer reach the ground on time (`reach_cm`, `flight_pct`
  12.5 where the pose has no flight). Inertialization starts only where posing says a pose
  switched (`HumanGfx::interrupt`: a seat, a ragdoll's end, a mount, a blow), for a time given
  there; the 22 degree hold goes. The snaps it hid in the sprint (39 frames with the shin over
  25 degrees a frame) are the gait's to fix (AN6), not a filter's. Files: `render/blend.rs`,
  the callers in `render/people.rs`, `render/moves.rs`, `render/motos.rs`. Measure: `sprint`,
  `run`, `walk` "vs baseline" checks pass; `game.blends` 0 over a steady gait; the vehicles',
  the crouch's and the sit's Snappiness no lower than now (93). Size 3. After AN1 (same file).
  **The author's "he runs like Mr Soft".**
- [ ] **AN3 Turning: the head leads, the body is not left behind.** The drawn heading follows
  the simulation's on a spring (`turn_follow`), so in a quarter turn he is drawn facing up to
  47 degrees away from the way he is going, and in an about-turn 92 (`turn-spot`, `turn-run`
  `heading_off_max_deg`; 0 before), and takes twice as long (`t90_s` 0.35 against 0.17).
  Before, the turn was a plain lerp at 2,000 degrees a second. Wanted: the root within 25
  degrees of the simulation, the head and shoulders turned ahead of the hips into the turn
  (people's heads lead by about 0.2 s and up to 25 degrees), the hips no quicker than 540
  degrees a second. Files: `render/people.rs` (`turn_follow`, `pose_head`), `sim/moves.rs`
  (the heading's own rate, if the simulation's turn is what is too quick). Measure: `turn-spot`
  and `turn-run`: `heading_off_max_deg` at most 25, `t90_s` 0.1 to 0.4 and within a fifth of
  the reference, `root_turn_peak_dps` at most 540. Size 3. After AN2.
- [ ] **AN4 Getting up through the ground.** After a knock-down the figure's feet are 27 cm
  under the ground for a third of a second as it comes out of the ragdoll (`knockdown`
  `penetration_cm` 27.3; 0.2 before), and a roll at a run ends 12 cm under (`run-roll` 11.7;
  1.0 before): the blend out of the last pose carries the root's old height. Files:
  `render/blend.rs` (`after_ragdoll`), `render/moves.rs`. Measure: `knockdown`, `roll`,
  `run-roll` `penetration_cm` at most 1; `knockdown` "get up" `tail_s` at most 0.3 (0.85: a
  soft tail). Size 2. Parallel with AN5, AN15, AN16; after AN1 if the same agent.
- [ ] **AN5 The probe sees hands and what they hold.** The harness cannot yet say whether a
  hand is on the bars, the reins, the door handle or the bale: the targets are inside
  `pose_limbs`. Posing keeps the hand targets it used this frame beside the figure (an additive
  field, read by the probe; no posing changes), the probe gives them and the things held, and
  the harness measures `hand_off_cm` (hand to target) and `prop_gap_cm` in a Pose validity
  check; loose horses and the dogs keep their hoof and paw points for the probe as horses in
  the shafts do. Files: `render/animq.rs`, one field in `render/people.rs` (`HumanGfx`),
  `render/traps.rs`, `harness/animq/`. Measure: the new checks exist, with unit tests; the
  told goldens change only by the `aq` layout. Size 4.
- [ ] **AN15 The camera frames him by rule.** The follow camera is fixed to the simulation's
  point with no dead zone, no lead and one distance for every stance; the harness's framing is
  only as good as the root's lag (AN1). Give it the conventions of `docs/animation/research/
  techniques.md` section 12: a lead in the direction of travel that grows with speed, closer
  and lower when crouched, short hops ignored, and a cap on how far he may sit from the
  middle. Extend the harness: `occluded_pct` (something between the camera and his chest) and
  a batch that runs along a wall and down a slope. Files: `sim/camera.rs`, `harness/animq/`.
  Measure: every movement `out_of_centre_pct` at most 3, `off_screen_pct` 0, `height_min` at
  least 0.16 (the car's and bikes' are 0.13 to 0.14 now); `occluded_pct` reported. Size 4.
- [ ] **AN16 Hooves on the ground.** A horse in the shafts at a trot: `hoof_sink_cm` 6.5 and
  the hooves slide (`trap-traffic`, `ride-along`: `hoof_slide_cm_per_step`). The same
  treatment as the feet (AN7) on `beasts::animate_horse`, which already knows each hoof's
  point. Files: `beasts.rs`. Measure: `hoof_slide_cm_per_step` at most 3, `hoof_sink_cm` at
  most 1.5. Size 4. Independent of the rest.

## The locomotion model (in order: each builds on the one before)

- [ ] **AN10 One pose type, in layers (no change to what is drawn).** Poses come from five
  places in five shapes: `pose_figure`'s sums of angles with a hook per feature (`Gait` has 30
  fields: boxing, sneak, floor, splay, legs, hands, sit, drive, duck, rise), `moves::Pose`
  (the only real pose value), `gesture::Body`, `boxing::BoxPose`, and `motos::mount_gait`.
  Make `render/pose/` with `Pose` (from `moves::Pose`: angles, and goals for feet, hands and
  head), `Layer` (a pose, a mask, a weight) and one `apply`; move each source to return a
  `Pose` from its own file, and `Gait`'s hooks become layers. Files: new `render/pose/*.rs`,
  `render/people.rs`, `render/moves.rs`, `gesture.rs`, `boxing.rs`, `render/motos.rs`.
  Measure: `--compare` with the reference shows no check moved by more than rounding, and the
  told goldens are unchanged. Size 8 (split by source if it helps: people, moves, gesture,
  boxing, motos: 2 each). After the first batch has merged (it edits the same functions).
- [ ] **AN6 The stride from distance, and a run that is a run.** The legs are a sine of a
  phase that the simulation advances by `gait_rate(speed)`. At W's pace, 4.2 m/s (a jog: people
  change from walking to running at 2 m/s), he is drawn in a walk's pose: no flight
  (`flight_pct` 0, wanted at least 12), elbows straight (`elbow_mean_deg` 20, wanted 70 to
  110), leaning back (`trunk_lean_deg` -2.3, wanted 6 to 15), each foot down for 53% of the
  stride (wanted 28 to 45). In `render/pose/gait.rs`: the phase from distance travelled
  (a stride wheel), the stride's length from speed by people's cadence (112 steps a minute at
  1.3 m/s, 172 at 3.5, about 250 at 8.6), a stance and a swing as key poses (contact, down,
  passing, up for a walk; a flight pose for a run) blended by speed across the change at 2 m/s.
  Measure: `walk`, `run`, `sprint` Gait realism at least 90 each (92, 55, 79 now) with every
  check listed above in its band; `sprint` `snaps` 0 without AN2's filter and
  `knee_vel_peak_dps` 800 to 1400 (1,756 before the damping). Size 6. After AN10.
- [ ] **AN7 Feet planted.** No foot is fixed to the ground: at a walk a foot that is down
  slides 35 cm a step (38% of the ground covered), at a run 80 cm (51%), in a sprint 54 cm;
  the townspeople the same (36 cm); stood, turning on the spot slides them 3.5 m in all. In
  `render/pose/feet.rs`: when a foot comes down its place in the world is kept until it lifts
  (chosen under the hip at mid-stance for the stride's length), the leg is solved to it by the
  two-bone reach that the arms already use (`reach`), the pelvis's height comes from the legs,
  and a foot is let go with a short blend if the body gets further from it than a leg reaches.
  Files: `render/pose/feet.rs`, `render/people.rs`. Measure: `slide_cm_per_step` at most 2 and
  `slide_pct` at most 5 in `walk`, `run`, `sprint`, `crouch-walk`, `strafe`, `walkers`;
  `slide_total_cm` at most 3 in `crouch`, `draw`, `point` and at most 25 in `turn-spot`
  (it steps); `penetration_cm` at most 1 everywhere. Size 8. After AN6. Closes P10.
- [ ] **AN8 Lean from acceleration, and into the turn.** He starts, stops and turns upright:
  a turn at a run needs 36 degrees of lean and is drawn with none (`turn-run`
  `turn_lean_ratio` 0). In `render/pose/lean.rs`: the trunk and pelvis tip along the
  simulation's acceleration (forward as he sets off, back as he stops, into a turn by a share
  of atan(v²/gr), capped at 20 degrees) on a spring with its own half-life. Measure:
  `turn_lean_ratio` 0.4 to 1.3; `walk` `trunk_lean_deg` 2 to 9; the starts' and stops'
  `shaped` 1 (a lean is the anticipation). Size 3. After AN10; parallel with AN6.
- [ ] **AN9 The body's weight in the stride.** `pelvis_bob_cm` is 1.8 at a walk (wanted 2.5 to
  5.5), 18 in a sprint (25 before the damping; wanted 4 to 10: he bounds). With the pelvis
  carried by the legs (AN7): lowest in double support and highest over the standing leg at a
  walk, lowest at mid-stance in a run, a flight no higher than 12 cm. Measure: `pelvis_bob_cm`
  in band in `walk`, `run`, `sprint`; `float_max_cm` at most 12; `knee_stance_max_deg` in
  band. Size 3. After AN7.
- [ ] **AN14 Arms that belong to the gait.** `arm_swing_deg` 23 at a walk (people: 25 to 65),
  `crouch-walk` 11 where it was 24. Arm swing and elbow bend from the gait's speed, the arm
  trailing its leg by a tenth of a stride; the head and the arms follow the trunk on springs
  (follow-through), the only place springs shape a pose. Measure: `arm_swing_deg` and
  `elbow_mean_deg` in band in every gait; `arm_leg_corr` at most -0.6. Size 3. After AN6.

## Transitions and actions

- [ ] **AN11 A table of transitions.** How long a change of stance takes and on what curve is
  spread over `pose_figure` (`g.crouch.go(.., 0.36, Ease::Settle(0.07), ..)`), `seat_fade`,
  `board_pose` and the springs' stiffnesses. One table in `render/pose/transitions.rs`: from,
  to, seconds, curve, what leads (the legs before the trunk before the arms), an
  anticipation's size. Measure: every pose transition `t90_s` in its band, `start_kick` at most
  0.4, `shaped` 1 (`guard-punch` "guard up" 0, `draw` "aim"); nothing slower than the
  reference by a fifth. Size 4. After AN10.
- [ ] **AN12 A jump with a crouch and a landing.** The take-off has no dip to speak of and the
  landing no give (`jump`, `run-jump` "take-off": `dip_cm`, `peak_at` 0, `start_kick` 0.78).
  People take 0.4 s to load a jump and 0.25 s to land it; a game gets 0.12 s (`CROUCH_T`):
  spend it on a visible dip of 8 cm and arms back, and land through the knees (60 degrees) over
  0.2 s without holding the controls. Files: `render/moves.rs`. Measure: "take-off" `dip_cm` at
  least 5, `shaped` 1, `latency_s` at most 0.067; a new "landing" transition `t90_s` 0.1 to
  0.3. Size 3. After AN10.
- [ ] **AN13 Actions as key poses in files.** The story actions (`examine peer kindle lift
  setdown bed rise`) are tracks of numbers in `gesture.rs` and `gesture/varder.rs`, eased from
  key to key in straight lines. They read well where they kneel (`examine`), and less well
  where the feet move under him (`examine` `slide_total_cm` 108, `bed` and `rise` 7 m) or his
  weight leaves his feet (`examine` `com_out_cm` 12.6, `peer` 22). One file an action
  (`core/src/render/pose/actions/<name>.rs`, or text files read as the story's are): key poses
  as `Pose` values with a time, a curve's name and which feet are planted; one player; the
  pelvis placed so that the weight stays over the planted feet. Measure: each action
  `slide_total_cm` at most 3 while planted, `com_out_cm` at most 2, `shaped` 1 on taking up
  and letting go, `start_kick` at most 0.4 (`examine` and `kindle` "let go" are plain lerps
  now). Size 6. After AN7 and AN11.
- [ ] **AN17 Getting on the bike.** `bike-front`, `bike-left`: a forearm 6.6 cm into the trunk,
  the root turning at 880 degrees a second in the vault, arms at 1,490 degrees a second.
  Measure: `intersect_max_cm` at most 1.5, `root_turn_peak_dps` at most 540,
  `ang_vel_peak_dps` at most 1,100; with AN5, `hand_off_cm` on the bars at most 2. Files:
  `render/motos.rs`, `sim/moto/mount.rs`. Size 3. After AN5.
- [ ] **AN18 A blow turns the head no further than a neck goes.** `be-hit`: `head_yaw_max_deg`
  111 (67 before; a neck turns 80), four snaps in the arms. Joint limits applied to a pose as
  its last step (`Pose::clamp`, AN10) rather than left to each source. Measure: `be-hit`
  `head_yaw_max_deg` at most 80, `limit_worst_deg` 0. Size 2. After AN10.

## Order and what can run together

| Batch | Tasks | Together? |
| --- | --- | --- |
| 1 | AN1 → AN2 → AN3 (one agent: the same two files); AN4; AN5; AN15; AN16 | the five lines in parallel |
| 2 | AN10 | alone (it moves the functions the rest edit) |
| 3 | AN6 → AN7 → AN9 (one agent); AN8; AN11 | the three lines in parallel |
| 4 | AN12, AN13, AN14, AN17, AN18 | in parallel |

About 71 agent-hours in all; the first batch is 22.
