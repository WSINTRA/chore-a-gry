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
commit, with the comparison in the commit message. Numbers below are of main at 463b768 (after
the feel fix), with the build before the animation merges (93a66e1) and the build with them
(0cf9068) where it matters: `harness/animq/baselines/` has all three.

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

- [x] **AN1 He is drawn where he is, whatever the frame times.** Done by the feel fix (463b768).
  With the animation merges the drawn figure fell behind the simulation whenever a frame's
  length differed from the last (the root's place was blended, and a frame's travel that
  differed from the last frame's by 3 cm counted as a jump): `sprint-ragged` `root_lag_max_cm`
  1,776 and off the screen 54% of the time, `sprint-slow` 1,099, `sprint-hitch` 475, `run-ragged`
  673; at the fixed step only 55, which is why no test saw it. Now 0 in all of them (and 0.7 cm
  mean in the feel tests' own record in its three regimes, `anim-quality.mjs --feel`). The
  suite keeps the six uneven-frame movements so that it cannot come back unseen. **The author's
  "the camera loses Ladjo when running forward".**
- [x] **AN2 No damping under the gait.** Done by the feel fix. A blend restarted whenever a
  joint left its last frame's motion by 7 degrees and no joint could turn 22 degrees a frame:
  the sprint lost a seventh of its swing (`knee_swing_max_deg` 111 to 97, `hip_range_deg` 87
  to 77). Now as before the merges, and the "do no harm" list has no gait in it; blends are
  events only (a seat, a mount, a get-up). What came back with it is the gait's own fault,
  which the filter had hidden: the sprint's shin turns over 25 degrees a frame on 39 frames
  (AN6). **The author's "he runs like Mr Soft".**
- [x] **AN3 Turning: the head leads, the hips turn at a body's pace.** Done (behind `rule
  turn`: `?turn=0` is the plain lerp again). The simulation's own turn (`sim/moves.rs`,
  `turn_to`) is the old follow held to 520 degrees a second and to gathering speed over a
  twelfth of a second: steering round a bend or in a circle is the old follow to the bit, only
  a sharp turn is slowed; let go of part way, it is finished. He is drawn facing as the
  simulation has him, as before. His head and shoulders go ahead of his hips into the turn
  (where his heading will be in 0.2 s, 25 degrees at most, on a spring that is at rest whenever
  he is not turning), and while they do his head does not also look back to where the camera
  looks. `turn-spot`, `turn-run`: `root_turn_peak_dps` 2,008 and 2,052 to 521,
  `heading_off_max_deg` 0, `t90_s` 0.25 (a quarter turn) and 0.38 (about), `start_kick` 1 to
  0.34, `latency_s` 0.017, `snaps` 2 to 0. The step: on the keys he is always walking as he
  turns, so the gait steps; a turn stood still (aiming, squared up) is not this task's and is
  as it was. Under the sprint's own pose (`render/moves.rs`) the shoulders' share is lost: AN10.
  Two wrong answers so
  far. Before the merges and again now, a turn is a plain lerp: 90% of a quarter turn in 0.17 s,
  the whole body at 2,008 degrees a second (`turn-spot` `root_turn_peak_dps`; people peak near
  200 to 270), sliding the feet 3.5 m in all. With the merges the drawn heading followed on a
  spring: no snap, but he was drawn facing up to 92 degrees away from the way he was going
  (`heading_off_max_deg`). Wanted: the simulation's own turn slowed to a body's pace where it
  can be (stood, at a walk), the head and shoulders turned ahead of the hips into the turn
  (people's heads lead by about 0.2 s and up to 25 degrees), a step taken, and the root never
  more than 25 degrees off the simulation. Files: `sim/moves.rs` (the heading's rate),
  `render/people.rs` (`pose_head`, the trunk's twist). Measure: `turn-spot` and `turn-run`:
  `root_turn_peak_dps` at most 540, `heading_off_max_deg` at most 25, `t90_s` 0.1 to 0.4,
  `start_kick` at most 0.4; `latency_s` at most 0.067 (the controls are not held up). Size 3.
- [x] **AN4 Getting up through the ground.** After a knock-down the figure's feet are 17 cm
  under the ground as it comes out of the ragdoll (`knockdown` `penetration_cm` 16.7; 0.1
  before the merges), a roll ends 13 cm under and a roll at a run 11 (`roll` 12.5, `run-roll`
  10.6; 2.4 and 1.0 before): the blend out of the last pose carries the root's old height. The
  get-up also has a long soft tail (`tail_s` 1.6) and a hip 26 degrees past its limit. Files:
  `render/blend.rs` (`after_ragdoll`), `render/moves.rs`. Measure: `knockdown`, `roll`,
  `run-roll` `penetration_cm` at most 1; `knockdown` "get up" `tail_s` at most 0.3,
  `limit_worst_deg` 0. Size 2. Parallel with AN3, AN5, AN15, AN16.
  Done but for the last measure. The blend out of a ragdoll begins with the root where the
  body lay and brings it upright, the limbs keeping their turn against the trunk (it blended
  each part about a root already upright: the hips were up before the legs were under them);
  while he comes up out of a ragdoll or a roll, and as the roll opens, his soles are kept on
  the ground (`people::feet_up`); all of it within `blend::on`. `penetration_cm`: `knockdown`
  29.2 to 0.8, `roll` 12.5 to 0.2, `run-roll` 10.6 to 0.4; "get up" `tail_s` 0.12, `t90_s` 0.57.
  `limit_worst_deg` is not 0 (29) and cannot be from here: what is left is the ragdoll's own
  lying pose in the first third of a second of the get-up (legs 59 and 70 degrees out to the
  side: the Verlet ragdoll, `ragdoll.rs`, has no joint limits), dying away with the blend; the
  blend itself no longer adds any (it took a hip from 0 to 68 degrees behind the trunk in the
  middle of the get-up). A ragdoll that lies within its joints is a task of its own. The body
  is a hand off the ground for a moment as it tips up. The suite plays the knock-down first on
  its page now: it was played after the sparring, with its men still after him, and the tail
  and limits measured were the fight he got up into (`tail_s` 1.4 in one run, 0.1 in the next).
- [x] **AN5 The probe sees hands and what they hold.** Done; nothing is posed differently (the
  feel record is byte for byte the build's before, 37 movements frame for frame, the told
  goldens untouched). Posing keeps where it meant each hand to be and how strongly
  (`HumanGfx::hands_at`, from `pose_limbs`), and where the reins it holds are drawn
  (`sync_reins`); the probe gives them with each figure (`goal_l goal_r goal_w held_l held_r
  held`) and, as `a`, the feet of loose horses, coursing dogs, strays and guard dogs, read off
  their rigs as drawn (`Rig::soles`: nothing kept). The harness has `hand_off_cm` and
  `prop_gap_cm` as Pose validity checks (at most 2 cm; for drivers too) and the animals' feet
  by the horse's measure, for the record. What they say on this build: a hand is on its goal
  to under a centimetre wherever it is at rest on one (the gun 0.8, a driver's reins 0, the
  bars riding 3.9), and far off it where posing means a hand somewhere the arm has not got to
  or cannot reach: 47 cm as he sits down on the trap (and the reins, drawn from where his
  hands are meant, hang 47 cm from them meanwhile), 56 getting into a car, 19 to 90 in the bike
  mounts (AN17), 25 and 33 in `examine` and `kindle`, 23 in a punch. Those are the checks'
  findings, not fixed here. Of the things held only the reins say where they are drawn (the
  bale hangs from the hands and the gun is in one: no gap to measure; a handle, the bars and a
  wheel are what the goal is worked out from).
  The harness cannot yet say whether a
  hand is on the bars, the reins, the door handle or the bale: the targets are inside
  `pose_limbs`. Posing keeps the hand targets it used this frame beside the figure (an additive
  field, read by the probe; no posing changes), the probe gives them and the things held, and
  the harness measures `hand_off_cm` (hand to target) and `prop_gap_cm` in a Pose validity
  check; loose horses and the dogs keep their hoof and paw points for the probe as horses in
  the shafts do. Files: `render/animq.rs`, one field in `render/people.rs` (`HumanGfx`),
  `render/traps.rs`, `harness/animq/`. Measure: the new checks exist, with unit tests; the
  told goldens change only by the `aq` layout. Size 4.
- [x] **AN15 The camera frames him by rule.** Done but for the bike at speed (behind `rule
  camera`: `?camera=0` fixes it to him as it was). Each rule is an offset of what the camera
  looks at from where he is, none a lag behind him (`sim/camera.rs`, `Framing`): it looks 0.1 s
  of his travel ahead of him, 0.8 m at most (fixed to him to a millimetre at a steady run);
  crouched, 0.4 m lower from 1 m closer; in a jump it does not go up until he is 1.3 m up, and
  comes to where he lands; what it looks at is never more than 1.1 m from him, and less by as
  much as the camera is pushed in on him, when it also looks lower (with no room for it at all
  it is as it was). Behind a motor it is three
  quarters as far while that stands or crawls and where it always was from 12 m/s. The probe
  says whether anything solid is between the camera and his chest (`occluded_pct`: 0 in every
  movement); the suite has a `camera` batch, `wall-run` and `slope-run` (`goto alongside`,
  `goto slope`). Every movement: `out_of_centre_pct` 0, `off_screen_pct` 0, `height_min` at
  least 0.17 (the car and the trap 0.13 to 0.17, the bike mounts 0.14 to 0.17 and 0.18), but
  `bike-ride` 0.10: at speed the camera is where it was, and bringing it a third closer to make
  him a sixth of the picture is a change to how riding feels that wants deciding in play, not
  by a band. `wall-run` is what the new batch found: turned to the wall side, the camera a
  metre from him, he was off the picture a tenth of the time with the camera as it was (the
  look over his shoulder was the same half metre from a metre away); now 0. In every movement
  the simulation and the drawn figure are the reference's: only the camera moved.
  The follow camera is fixed to the simulation's
  point with no dead zone, no lead and one distance for every stance; the harness's framing is
  only as good as the root's place (AN1, done). Give it the conventions of `docs/animation/research/
  techniques.md` section 12: a lead in the direction of travel that grows with speed, closer
  and lower when crouched, short hops ignored, and a cap on how far he may sit from the
  middle. Extend the harness: `occluded_pct` (something between the camera and his chest) and
  a batch that runs along a wall and down a slope. Files: `sim/camera.rs`, `harness/animq/`.
  Measure: every movement `out_of_centre_pct` at most 3, `off_screen_pct` 0, `height_min` at
  least 0.16 (the car's and bikes' are 0.13 to 0.14 now); `occluded_pct` reported. Size 4.
- [ ] **AN16 Hooves on the ground.** A horse in the shafts at a trot: its hooves slide 22 cm a
  step and sink 4.9 cm (`trap-traffic`: `hoof_slide_cm_per_step`, `hoof_sink_cm`). The same
  treatment as the feet (AN7) on `beasts::animate_horse`, which already knows each hoof's
  point. Files: `beasts.rs`. Measure: `hoof_slide_cm_per_step` at most 3, `hoof_sink_cm` at
  most 1.5. Size 4. Independent of the rest.
  Done (`core/src/beasts/hooves.rs`, behind `rule plant`: `?plant=0` swings the legs as before).
  A hoof that comes down is a point in the world until it lifts: the leg is turned to it from a
  pivot that gives a little, on the ground that is drawn there (`Asker::Feet`: the pavement, not
  the land under it, which is where the 5 cm of sink was); the stance is cut to what the leg can
  reach of the stride (the swing takes the rest); a hoof leaves the ground straight up and comes
  straight down onto its spot; out of reach after a change of pace it takes a step; a horse that
  stops stands on the hooves that were down. `trap-traffic` at a trot: `hoof_slide_cm_per_step`
  17 to 22 (three runs) to 0.3 to 0.9, `hoof_sink_cm` 4.9 to 6.5 to 0; `ride-along`, with its
  stops and starts, 19 to 24 to 1.8. Loose horses are posed by the same code. What to look at
  in play: the trot's stance is shorter than it was (a third of the stride, not 0.44: the legs
  are no longer than they are) and a stopped horse is not stood square.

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
  boxing, motos: 2 each). After AN3 and AN4 have merged (they edit the same functions).
- [ ] **AN6 The stride from distance, and a run that is a run.** The legs are a sine of a
  phase that the simulation advances by `gait_rate(speed)`. At W's pace, 4.2 m/s (a jog: people
  change from walking to running at 2 m/s), he is drawn in a walk's pose: no flight
  (`flight_pct` 0, wanted at least 12), elbows straight (`elbow_mean_deg` 20, wanted 70 to
  110), leaning back (`trunk_lean_deg` -2.3, wanted 6 to 15), each foot down for 54% of the
  stride (wanted 28 to 45). In `render/pose/gait.rs`: the phase from distance travelled
  (a stride wheel), the stride's length from speed by people's cadence (112 steps a minute at
  1.3 m/s, 172 at 3.5, about 250 at 8.6), a stance and a swing as key poses (contact, down,
  passing, up for a walk; a flight pose for a run) blended by speed across the change at 2 m/s.
  Measure: `walk`, `run`, `sprint` Gait realism at least 90 each (92, 55, 67 now) with every
  check listed above in its band; `sprint` `snaps` 0 (39 now) with no filter over it and
  `knee_vel_peak_dps` 800 to 1400 (1,756); `jump` and `run-jump` `snaps` 0 (16 each: the legs
  thrown into the air pose). Size 6. After AN10.
- [ ] **AN7 Feet planted.** No foot is fixed to the ground: at a walk a foot that is down
  slides 37 cm a step (40% of the ground covered), at a run 82 cm (52%), in a sprint 51 cm;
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
  5.5), 25 in a sprint (wanted 4 to 10: he bounds). With the pelvis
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
  landing no give (`jump`, `run-jump` "take-off": `peak_at` 0, `start_kick` 0.72; the arms flung up at 3,650
  degrees a second, 16 snapped frames).
  People take 0.4 s to load a jump and 0.25 s to land it; a game gets 0.12 s (`CROUCH_T`):
  spend it on a visible dip of 8 cm and arms back, and land through the knees (60 degrees) over
  0.2 s without holding the controls. Files: `render/moves.rs`. Measure: "take-off" `dip_cm` at
  least 5, `shaped` 1, `latency_s` at most 0.067; a new "landing" transition `t90_s` 0.1 to
  0.3. Size 3. After AN10.
- [ ] **AN13 Actions as key poses in files.** The story actions (`examine peer kindle lift
  setdown bed rise`) are tracks of numbers in `gesture.rs` and `gesture/varder.rs`, eased from
  key to key in straight lines. They read well where they kneel (`examine`), and less well
  where the feet move under him (`examine` `slide_total_cm` 109, `rise` 32, `peer` 28), his
  weight leaves his feet (`examine` `com_out_cm` 12.6), or the pose carries him away from where
  the simulation has him (`bed` and `rise` `root_lag_max_cm` 220 and 243, `peer` 48: the
  simulation does not know he went up the steps; the action should ask the simulation to move
  him, and pose the rest). One file an action
  (`core/src/render/pose/actions/<name>.rs`, or text files read as the story's are): key poses
  as `Pose` values with a time, a curve's name and which feet are planted; one player; the
  pelvis placed so that the weight stays over the planted feet. Measure: each action
  `slide_total_cm` at most 3 while planted, `com_out_cm` at most 2, `root_lag_max_cm` at most
  8, `shaped` 1 on taking up and letting go, `start_kick` at most 0.4 (every action's "let go"
  is a plain lerp now, and `rise` sets off at full speed). Size 6. After AN7 and AN11.
- [ ] **AN17 Getting on the bike.** `bike-front`, `bike-left`: a forearm 6.2 cm into the trunk,
  the root turning at 880 degrees a second in the vault, arms at 1,490 degrees a second
  (20 snapped frames before the merges, 0 now).
  Measure: `intersect_max_cm` at most 1.5, `root_turn_peak_dps` at most 540,
  `ang_vel_peak_dps` at most 1,100; with AN5, `hand_off_cm` on the bars at most 2. Files:
  `render/motos.rs`, `sim/moto/mount.rs`. Size 3. After AN5.
- [ ] **AN18 A blow turns the head no further than a neck goes.** `be-hit`: `head_yaw_max_deg`
  120 (a neck turns 80), snaps in the arms that are not punches. Joint limits applied to a pose as
  its last step (`Pose::clamp`, AN10) rather than left to each source. Measure: `be-hit`
  `head_yaw_max_deg` at most 80, `limit_worst_deg` 0. Size 2. After AN10.
  Partly done 2026-12-04, for fighters only (with fight task F8, whose step made the blows
  land and the turn worse: 100° → 140°): the rule `neck` (`render/people.rs` `pose_head`,
  `NECK_TURN`) holds a fighter's head, turned by his look and a blow's snap together, to 75° off
  his chest, measured against the chest's own turn. The turn had come from a hook's snap and the
  look adding up, the head swung 160° in a frame. Numbers (Studio, all rules on): `be-hit`
  `head_yaw_max_deg` 140 → 74.9, `limit_worst_deg` 55 → 1.3 (overall 83 → 90); `spar-taken`
  117 → 75.9; every combat movement at most 78.8. Left: a clamp of every pose as its last step
  for everyone (not only fighters), and the arm snaps.

## Order and what can run together

| Batch | Tasks | Together? |
| --- | --- | --- |
| done | AN1, AN2 (the feel fix, 463b768) | |
| 1 | AN3; AN4; AN5; AN15; AN16 | the five in parallel |
| 2 | AN10 | alone (it moves the functions the rest edit) |
| 3 | AN6 → AN7 → AN9 (one agent); AN8; AN11 | the three lines in parallel |
| 4 | AN12, AN13, AN14, AN17, AN18 | in parallel |

About 66 agent-hours are left; the first batch is 17.
