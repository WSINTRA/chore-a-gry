# Movement quality

`node harness/anim-quality.mjs` (`harness/animq/`), over the probe `core/src/render/animq.rs`: how
the characters move, as numbers, on a fixed suite of movements. It reports problems; it is not
a target. The snap measure (`blend.md`) was one number, and damping everything made it pass
while the run went soft: so here several measures pull against each other (snappy against
soft, a smooth turn against a late one, a planted foot against a body that is where the
simulation has it), each is reported on its own as well as in a summary, and a change is judged
by the whole table against a baseline, not by one score. Part of the harness's reference:
`harness/README.md`. Research behind the bands: `docs/animation/research/`; the report:
`docs/animation/report.html`; the tasks: `harness/tasks/animation.md`.

    cd harness
    node anim-quality.mjs                       # the whole suite, about 8 minutes -> out/animq/run/
    node anim-quality.mjs --from out/animq/run  # measure a run's kept frames (--frames) again, without the game
    node anim-quality.mjs --batch locomotion    # one batch (--list names them); --only run,sprint: some movements
    node anim-quality.mjs --name fix --against animq/baselines/93a66e1.json
    node anim-quality.mjs --compare animq/baselines/93a66e1.json out/animq/fix/results.json
    node anim-quality.mjs --selftest            # the unit tests of the measuring maths (node --test animq)
    node anim-quality.mjs --feel <folder>       # the feel tests' record (blend.md, `feel_record`) by regime: fixed, real, slow
    harness/remote.sh animq --batch stance --name try    # on the build machine; out/animq comes back

It needs a build (`node hw.mjs build`). It plays every movement on the real game under
`?auto=test` (1/60 s a frame whatever the machine's load: the measures are of poses, so a busy
machine changes nothing), on the low quality setting with the frame rate uncapped. Because the
fixed step hides what uneven frames do (it hid a figure drawn metres behind the simulation),
the run and the sprint are also played with the game's step changed under them: dropped
frames, ragged frame times, and 30 frames a second. Output:
`out/animq/<name>/results.json` (every measure and check of every movement, and eight poses of
each for a diagram), `table.md` (the per-movement table and every check outside its band),
`compare.md` with `--against`; `--frames` keeps every frame in `frames/<movement>.json`. The
exit code says only whether the suite ran: nothing here fails a build.

## What is measured

Every check is one measure of one movement against a band (`animq/norms.mjs`): inside the
band's good range scores 100, outside its bad range 0, in proportion between. Each band says
where it comes from: **human** (a norm of human movement, `docs/animation/research/human.md`),
**games** (what shipped games do, `techniques.md`), **baseline** (the reference build's own
value, a "do no harm" check) or **chosen** (ours, with the reason). A movement's score in a
category is the mean of its checks there; a headline score is the mean over the movements.

| Category | What | Measures (`measures.<group>` in `results.json`) |
| --- | --- | --- |
| Foot contact | a foot that is down stays where it is, on the ground | `slide_cm_per_step`, `slide_pct` (sliding as a share of the ground covered), `slide_total_cm` (stood: all of it), `penetration_cm`, `reach_cm` (how near the lower sole gets to the ground), `float_max_cm`, `stance_s`, `double_support_pct`, `flight_pct` |
| Gait realism | a steady walk, run or sprint against people at that speed | `cadence_spm`, `step_m`, `duty_pct`, `flight_pct` (none in a walk, some in a run), `arm_swing_deg`, `arm_leg_corr` (-1: each arm against its leg), `elbow_mean_deg`, `knee_swing_max_deg`, `knee_stance_max_deg`, `pelvis_bob_cm`, `pelvis_rotation_deg`, `pelvis_list_deg`, `trunk_lean_deg`, `knee_vel_peak_dps` (too slow is soft, too fast is snappy) |
| Root and balance | the drawn figure against the simulation, and his weight over his feet | `root_lag_cm`, `root_lag_max_cm`, `heading_lag_deg`, `com_out_cm` (the centre of mass outside the feet, stood), `turn_lean_ratio` (the lean drawn over the lean the turn needs) |
| Snappiness | too fast | `snaps` (frames with a joint turning 25 degrees or more), `ang_vel_peak_dps` and its joint, `root_turn_peak_dps`, `start_acc_dps2`; also kept: `ang_acc_*`, `jerk_rms_dps3` |
| Responsiveness | too slow | per transition: `latency_s` (input to the first visible change), `t90_s` (to nine tenths of the way, two-sided: instant is a snap), `tail_s` (the last tenth: a long soft tail is over-damping), and `t90_s vs baseline` |
| Transition shape | a move, not a lerp | per transition: `start_kick` (1: sets off at full speed), `peak_at` (where its speed peaks: 0.5 a bell, 0 a spring), `shaped` (anticipation, overshoot and settle, or an arc off the straight line), `curve` |
| Pose validity | a body could do it | `limit_frames_pct`, `limit_worst_deg` and its joint, `intersect_max_cm` (a forearm in the trunk or head, shins or feet through each other; `intersect_what` and `intersect_at`, the frame of the worst, in `measures.pose`), `head_yaw_max_deg`, `hand_off_cm` (the furthest a wrist is from where posing meant the hand to be, while it means it altogether: on the reins, the bars, a handle, the gun at the aim), `prop_gap_cm` (the furthest a wrist is from the thing in the hand as that is drawn: the reins); also `arm_locked_pct` (an arm at full stretch: a hand target out of reach), `hands_meant_pct`, `hands_holding_pct` (how much of the time a hand had a goal, held something) |
| Camera framing | the follow camera keeps him in the picture | `off_screen_pct`, `out_of_centre_pct`, `height_min`, `screen_x`, `screen_y`, `cam_dist_m`, `occluded_pct` (the share of frames with something solid of the world between the camera and his chest: reported, no band) |
| Punches | at a punch's moment the fist is on the man it hit | `measures.punches`, one a punch thrown by him or by a man near him: `who` (0: him), `at`, `move`, `mark` (the mark it was thrown after), `landed` (1 it counted, 2 on a guard, 0 neither), `d_m` (their middles apart at its moment), `fist_gap_cm` (from the fist as drawn, a ball of 4.5 cm about the palm's middle, to his surface: his head a ball about the point the probe gives, his trunk a rod from hips to the top of the back; under 0 the fist is inside him), `fist_gap_min_cm` (the least over that frame and the six after). Checks only in a movement of his punches (`spar-range`): `<mark>: counted`, `<mark>: fist_gap_cm` (in Pose validity) |
| Follows | a punch pressed while he could not throw it (`spar-follow`: a cross as a jab comes back, a jab as a slip ends) | `measures.follows.<name>`: `thrown` (1 or 0), `pressed_before_free` (frames), `latency_s` (from the first frame he was free to the punch in flight); checks `<name>: thrown`, `<name>: latency_s` (in Responsiveness) |
| The two men | the fight camera holding him and the man he is squared up to (`bout-camera`: a fair fight, round him a full turn each way) | `measures.pair`: the other man (the one nearest him over the movement): `other_off_screen_pct` (his head or hips off the picture), `pair_span` (how far apart across the picture the two men's hips are, as a part of its width, for every 1.2 m between them on the ground: the mean) and `pair_span_min` (the least), `cam_turn_max_dps` (the fastest the picture's heading turns, degrees a second); checks of all four (in Camera framing) |
| Squared up | his feet while he moves about a man he is squared up to | `measures.squared.<part>`: the foot contact measures over each part (`in and out`, `round to his left`, ... and the same behind a guard); checks `<part>: slide_cm_per_step`, `<part>: slide_pct` against a steady gait's bands; `measures.feet` has the worst of the parts |
| Others | the same checks on people near him, drivers, horses in the shafts | per person: the foot and gait checks walking, limits and intersections; per driver also `hand_off_cm`, `prop_gap_cm`; `hoof_slide_cm_per_step`, `hoof_sink_cm`; loose horses and dogs near him, for the record (`measures.others.animals`: the same two of their feet, no check) |

A foot is down when its sole is within 3 cm of the surface and it is not swinging through
(travelling, a foot going forward against the hips is in its swing however low it skims).
Latency counts frames from the one the key is read in: one frame (0.017 s) is the least there
can be.

Not measured yet: self-intersection with what he carries, the eyes; of the things held only
the reins say where they are drawn (the bale hangs from his hands, the gun is in one: no gap to
measure; a door's handle, the bars and a wheel are what the hand's goal is worked out from, so
`hand_off_cm` is their gap too).

## The suite

`animq/suite.mjs`: batches `locomotion` (stand, walk, run, sprint, the run and the sprint again
through dropped frames, ragged frame times and 30 frames a second, turns on the spot and at a
run, jumps), `stance` (crouch, crouch-walk, run from a crouch, rolls, sit), `hands` (draw, aim,
holster, strafe, a gesture), `story` (the actions `examine peer kindle lift setdown bed rise`),
`combat` (guard, jab, cross, slip, hit, knock-downs; then, each a fresh fight with a man held
where he is put, `spar-footwork`: squared up, in, out and round him each way, and again behind
a guard; `spar-range`: a jab, a cross, a hook and a body shot each from the near edge, the
middle and the far edge of its reach; `spar-taken`: the man's jab, cross, hook and body shot
each taken from a metre and from toe to toe, he told which to throw (`box foe throw <move>`), so
that the same punches are measured whatever his dice would have had him do; `spar-follow`:
presses made 6 frames before he is free),
`vehicles` (car, trap, riding along),
`bike` (the three mounts, riding), `bed` (bedtime at the varder), `camera` (a run along a
building's wall, the camera behind him and then looking across at the wall; a run down a slope)
and `others` (townspeople, a trap going by). Each batch runs on a fresh page. A movement's script is played inside the page on
exact frames (`animq/page.mjs`). The knock-down is the first of `combat`, before any sparring:
after it the men sparred with are still after him, and a get-up measured there is the fight he
gets up into.

Two runs of one build are the same frame for frame in every movement, and so are two builds
whose game does the same: the page's frames are held whenever no script is being played
(`animq/page.mjs` `hold`: from the game's first frame once it is ready until the first script,
and from each script's last frame to the next one's first), so each movement begins on the same
frame of the game however long the harness took to come back to it. (Before, the game ran on
between two movements for as long as the last one's frames took to hand over and measure, some
tens of frames that went by the machine's load and the build: `be-hit`, `npc-knockdown`,
`guard-punch`, `ride-along`, `trap-traffic`, `jump`, `run-jump`, `sprint-ragged` and
`sprint-slow` moved by themselves, and `be-hit`'s `hand_off_cm` read 0.2, 0.9 or 3.5.) A
movement still begins where the ones before it in its batch left the game: with `--only` it
is another fight, or another trap going by, than in the whole batch, so compare like with
like. A movement a build does not have is reported as missing, not
failed.

## Baselines

`animq/baselines/93a66e1.json` is the build before the animation merges of 2026-11-27 (blend
facility, bedtime), `0cf9068.json` the build with them (kept as the warning: the same overall
score, the figure drawn up to 17.8 m from where he was), `main.json` main after the feel fix
(463b768); each is that build with the probe added. `fight.json` is the fights' own (task F1 of `harness/tasks/fight.md`):
the `combat` batch on the build that first had the punches' probe and the two `spar` movements,
nothing in play changed; the fight tasks compare with it (`--against animq/baselines/fight.json`).
Retaken 2026-12-04 (F10) when `bout-camera` was added: the build of F10 with every fight rule off
(`buffer=0&aim=0&react=0&tells=0&weight=0&ringcam=0`), the eight movements before it the same in
every number as the first take.
`reference.json` is the run new runs are
compared with by default (`--against`): main of 2026-12-03 (`ea1aaf22`), the first taken with
the page's frames held between movements (two whole runs of that build, the same in every
number); when a task lands, the main of that day. To take one: `node anim-quality.mjs --name x
--save animq/baselines/x.json` on that build. A task in `harness/tasks/animation.md` is done
when its own measure is in its band **and** `--compare` against the reference shows nothing
else worse ("do no harm").

## Commands

| Command | Meaning |
| --- | --- |
| `animq 1\|0` | the movement-quality probe on or off: on, every frame's snapshot carries `aq` |

## Snapshot fields

`aq`: 0 while the probe is off. On, an object: `keys` (the keys held, the game's bits), `dt`
(the frame's step of game time), `layout` (what the numbers of a figure are, `name:count ...`:
the root in the world, its turn and size, then in the root's own space the turns of the pelvis,
chest and head and the points of the body, the ground under the soles), `cam` (the camera's
place, what it looks at, its field of view, and 1 while something solid of the world is between
it and his chest), `p` (the player: x y z heading speed phase and
speed upward as the simulation has them, then his figure), `n` (the people within 30 m, at most
four: id, x y z heading speed phase, 1 dead + 2 ragdoll + 4 aiming, the figure), `d` (drivers
near him: the vehicle's id, x, z, speed, the figure), `h` (horses in the shafts: the trap's id,
x, z, speed, each hoof's sole and the ground under it), `a` (loose horses and dogs near him:
1 a loose horse, 2 a coursing dog, 3 a stray, 4 a guard dog; its id, where its root is drawn
(x, z), each foot's sole and the ground drawn under it), `f` (the punches in flight, his and
those of the men near him who are after him: who throws it (0: him, else the man's id), whom at
(0: him, a man's id, -1 nobody), which (1 jab, 2 cross, 3 hook, 4 body, 5 shove), how far to its
moment (1 at it and after), 1 on the frame its moment came (and while the picture is held on
it), what became of it (0 nothing yet, missed or slipped; 1 it landed; 2 on a guard), then the
point it is thrown at in the world, the middle of the other man's head or his lower ribs as he
is drawn, and how far his surface is from that point). A figure's numbers end with its hands
(`goal_l goal_r goal_w held_l held_r held`): where posing meant each to be and how strongly,
where the thing each holds is drawn and whether it holds one. Read only: the probe is given the
scene after all the posing.
