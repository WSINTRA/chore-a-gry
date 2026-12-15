# The animation audit

`node harness/anim.mjs` measures every animated action the game has today and compares the
numbers with a recorded baseline, `harness/anim/baseline.txt`. The author judges feel by playing;
this is the objective second opinion: numbers that move when an animation gets worse or better.
It is a periodic audit. It is not part of `cargo test`'s default run, the scenario runs, a build or the deploy.

    node harness/anim.mjs                         # the pose layer (under a minute on the Studio once built) -> out/anim/report.md
    node harness/anim.mjs --only 'moto.*,foot.run'    # some checks (a trailing * matches the rest)
    node harness/anim.mjs --screen                # and the screen layer (needs a build): out/anim/screen.*.png
    node harness/anim.mjs --noise                 # run twice and report the run-to-run noise (out/anim/noise.md)
    node harness/anim.mjs --bless [--screen]      # run twice and write the baseline from the first, tolerances from the noise
    node harness/anim.mjs --from out/anim/pose.txt    # compare a kept run again, without running anything
    CAG_SLOT=animqa harness/remote.sh anim --screen   # on the Studio; out/anim and the baseline come back

The exit code says only whether it ran. Worse numbers are the report's business, not a failure.

## Two layers

**The pose layer** (`core/src/render/animqa.rs`, `animqa/`) is the core of the audit. It is one
ignored test in `chore_core`, under `render/` so that it can read the figures' nodes:

    ANIMQA_OUT=... ANIMQA_ONLY=... cargo test -p chore_core --release --lib animqa -- --ignored --nocapture

It runs headless and deterministically:
- Each play (`animqa/checks.rs`) is a fresh `App` at the harness's fixed step, 1/60 s a frame. It has the heat off, him unhurt, and the time set to 11.
- The script is played on exact frames (`animqa/rec.rs`, the same steps as `harness/animq/page.mjs`). Waits on a snapshot field or a question of the game are kept as timeouts when they never come.
- Every frame after the script's `Begin` is read out of the scene after all the posing:
  - the measured figure's 27 points in the world;
  - its joints' turns in their parents;
  - the walkable surface under its soles (`footing::at`);
  - where posing meant its hands to be;
  - what the simulation says of it;
  - the camera;
  - what it rides or the animal measured, with named points (`animqa/props.rs`), the one found on the first frame followed throughout (not the nearest each frame). These are a bike's or a scooter's grips turned with the bars as drawn, its seat, its pegs or deck, and the contact point under each wheel; a trap's hooves, terrets, seat and wheels; an animal's feet and every part of its rig.
- The plays run several at once, one game a thread. A play is its own game, so `--only`, the order and the threads change no number.
- `ANIMQA_DUMP=<check>` writes that check's frames as numbers, `frames-<check>.tsv` beside the output, to look into one.

**The screen layer** (`harness/anim/screen.mjs`, with `--screen`) plays a few actions on the real client in Chromium with WebGPU, under `?auto=test` at `quality=high`, 960 by 540:
- The game is held through the page's own pause (`hw.active`, what a menu does: the world is not stepped and the game clock stands). It is let go one frame at a time, by the game clock, and each frame is screenshotted once drawn. Holding the page's animation frames alone does not hold the client: the game ran 3 to 17 frames between two screenshots that way. `frames_off_step` counts the captured frames that were not exactly 1/60 s of game time, so it should read 0.
- The HUD is hidden, as the scenarios' `hud off`, so that a prompt coming up over him is not counted as his pop.
- The figure's box on the picture is the movement-quality probe's figure (`animq 1`) projected through the probe's camera.
- It measures what the picture does:
  - `fig_change_mean`: how much the figure's box changes from frame to frame, in grey levels;
  - `fig_pop_ratio`: the largest change over the median, which is a pop on screen;
  - `fig_unevenness`: the RMS of the change's own frame-to-frame difference over the median;
  - `frame_pop_ratio`: the whole picture's largest change over its median;
  - `fig_height_px`: how tall he stands in the picture.
- Each check leaves a contact sheet, `out/anim/<check>.png`. It shows every third frame with the figure's box in yellow, and a strip under it of the change each frame with the peak in red.

## The measures

Every figure is measured by the first group below; the other groups are added by the kind of check (`Kind` in `checks.rs`). Where a measure has a worst frame, the report gives it as `f<n>`, counted from the check's first frame, with the joint or the hand. `better` in the baseline says which way is better:
- `lower`;
- `higher`;
- `near`: no better way, so any change past the tolerance is reported as changed (timings, liveliness, lean).

| Measure | What, and why it reads honestly |
| --- | --- |
| `pose_pop_cm` | Pops. This is the largest second difference, frame to frame, of any of the 27 points in the figure's own space, in cm per frame per frame. It measures how much a point's velocity changes in one frame, so steady movement, however fast, counts nothing; a snap counts its whole jump. A smooth walk at 60 Hz stays well under a centimetre. |
| `root_pop_cm` | The same for the figure's root in the world: the whole figure jumping. A ragdoll is drawn in the world's own frame (its root at the origin), so the pops in the figure's space and the root's are not taken across the frame it goes to or from that; the world jerk is. |
| `rot_pop_deg` | The same for the joints' turns. It is the change of each joint's angular velocity in one frame, in degrees. |
| `<mark>.pose_pop_cm`, `<mark>.rot_pop_deg`, `<mark>.root_pop_cm` | The pops in the frames about a change of state: 6 frames before the mark, 12 after. These are the snaps at the start and end of a mount, a blend in or a blend out. |
| `jerk_rms`, `jerk_peak` | Smoothness. This is the third derivative of the pelvis, head, wrists and ankles in the world, in m/s³: the root mean square and the peak. It is what the eye reads as jitter. Vehicle bumps count, as they are on screen. |
| `head_shake_rms` | Head stability. It is the head's acceleration minus the pelvis's, in m/s² RMS: how much the head is shaken over what carries it. |
| `life_turn_deg`, `life_head_cm` | Secondary motion. It is how far the chest and the head turn about their own average over the check (degrees RMS), and how far the head moves about its average place in the figure's space (cm RMS). Too little reads as wooden; too much as wobbly. It is `near`. |
| `knee_backward_deg` | Joint sanity: a knee bent the wrong way. It counts the knee behind the hip-to-ankle line in the figure's forward direction, in degrees of bend. |
| `bone_stretch_pct` | A thigh, shin, upper arm or forearm stretched or squashed against its length in the first frame. A rigid skeleton should read 0. |
| `wrist_in_trunk_cm` | A wrist inside his own trunk (a rod from pelvis to neck, 13 cm thick): how deep. |
| `shins_cross_cm` | The shins through each other (9 cm apart at least). |
| `hand_goal_max_cm`, `_mean_cm` | Contacts held. These are the wrists against where posing meant them, while it meant them altogether: reins, the wheel, the bars, a door handle, a gesture's hands. |
| `screen_pose_px` | Visibility. It is how far the pose moves across a 1920 by 1080 picture at the gameplay camera, apart from the root's own movement, in pixels a frame RMS: how much of the movement reads. |
| `screen_off_pct` | The share of frames his head or hips are off the picture. |
| `foot_slide_cm_s`, `foot_slide_peak_cm_s` | Feet (`Foot`, `Still`, `Rag`, `Board` when afoot). A heel or ball within 3 cm of the ground, and not swinging forward against the hips (a swinging foot that skims low is in its swing, not planted), is planted. This is how far a planted one drifts across it, in cm per second planted, and the fastest drift. |
| `sink_cm`, `float_cm` | The deepest a sole goes into the ground. Float is the most the lowest sole stays off the ground over any half second: a figure that never touches down floats. |
| `drawn_off_max_cm`, `_mean_cm` | The figure drawn against where the simulation has him (afoot). |
| `clip_max_cm`, `clip_frames_pct` | Two fighters through each other (`fight.*` afoot, with the other man of the fight recorded). Each man's head (a ball of `aim::HEAD_R`) and each fist (a ball of `aim::FIST_R` about the forearm's end) against the other's trunk (a rod `aim::TRUNK_R` thick from pelvis to the foot of the neck) and head: the deepest, cm, and the share of frames deeper than 2 cm. |
| `bow_max_deg`, `bow_held_s`, `hip_drop_cm` | A man on his feet bowed over (`fight.*` afoot): the most his trunk (pelvis to neck) leans off upright, the longest it stays over 25 degrees, and the most his hips come down from where they were at the start. |
| `carried_glide_s`, `carried_glide_peak_cm_s` | Carried on stiff legs (`fight.*` afoot and ragdoll): how long he goes over 1 m/s with both feet on the ground (within 3 cm) gliding with him (each at 0.7 of his speed or more), and the fastest. |
| `facing_lag_mean_deg`, `_max_deg` | The way the figure faces against the way it goes, above 1 m/s. |
| `grip_l`, `grip_r`, `seat`, `peg_l`, `peg_r` `_max_cm`, `_mean_cm` | Contacts held while riding (`Ride`): the wrists against the grips as drawn, the hips against the seat, and the shin's end under the ankle (what the legs are posed to put down) against the peg or the deck. A foot put down at a stop counts as off the peg, so it is in today's baseline. |
| `wheel_sink_cm`, `wheel_float_cm` | Its wheels against the surface under them. `float` is the least height of the lowest wheel held over a third of a second. |
| `lean_ratio`, `lean_max_deg` | Motion against its cause. Over frames above 2 m/s and turning, it is the lean drawn (the machine's roll) over the lean the turn needs, atan(v·ω/g). 1 is balanced; under 1 is stiff; negative leans out of the turn. |
| `rider_sway_rms_deg`, `_max_deg` | His lean across the machine he sits on (neck against hips in its frame): his own movement on it. |
| `seat_*` (`Seated`, `Shafts`) | Hips against the car's or trap's seat point. |
| `parts_pop_cm`, `body_pop_cm` | Animals (`Animal`, `Shafts`): pops of any rig part in the animal's frame, and of its root. |
| `hoof_slide_cm_s`, `_peak_cm_s` | A planted hoof or paw drifting. |
| `feet_sink_cm`, `feet_float_cm`, `hoof_wheel_*` | The feet, or the hooves and the cart's wheels, against the ground. |
| `<name>_s` | Timing: the time between two marks, such as `mount_s` (F pressed to astride) or `floored_s`. |
| `<mark>_settle_s` | How long after a mark until every point of the pose moves under 3 mm a frame for a fifth of a second. A long tail is a soft settle; never settling is reported as the window's length. |
| `driven` | 1 when the script reached its marks and there were frames to measure; 0 says what was missing. |
| `timeouts` | Waits in the play that never came (named in the line). The play goes on, so its checks may measure something else than they say: a non-zero count is the first thing to look at. |
| `body_lean_ratio`, `body_lean_max_deg` | `Ride`: the rider's own lean against the turn (as `lean_ratio`, of his figure), beside the machine's. |
| `stick_in_head_cm`, `stick_head_room_cm`, `stick_in_trunk_cm`, `stick_in_legs_cm`, `stick_in_arm_cm`, `stick_shown_pct` | A police truncheon in the figure's right hand (any check where one is drawn): how deep its shaft (1.8 cm thick, butt to tip) goes into his own head and helmet (a rod from the jaw to under the crown, 12.5 cm thick), his trunk (as `wrist_in_trunk_cm`), his thighs and shins, and his other arm, at the deepest frame; the least room it leaves his head (negative: inside); and the share of frames it was drawn in. |

None of these is tuned to make today's animation look good. The baseline records today's numbers,
warts and all, and the tolerances come from the noise and the unit, not from the values.

## The checks

One play is a script on a fresh game; the checks are stretches of it between marks, so a run, its start and its stop are three checks of one play. `node harness/anim.mjs` lists the checks it ran in the report; `checks.rs` is the list. The areas:

- `foot.*`:
  - idle;
  - run and sprint, each with its start and stop;
  - turns on the spot (left 90, about 180, back 90);
  - sharp turns at a run, running and sprinting in a circle (the camera turning), side steps;
  - jumps from a stand, at a run, and at a sprint into the roll-out;
  - crouch down, crouch-walk, up, and running off from a crouch;
  - rolls from a stand, at a run, left and right;
  - a run down a slope and up the staithe steps;
  - the mantle onto a wall and onto a car roof;
  - swimming and out by a ladder;
  - sitting down and standing up;
  - carrying a bale, walking and stopping.
- `act.*`: every gesture and story action of `gesture::GESTURES` but `bed` and `rise` (they need the varder), each taken up and let go at The Green. `talk.say_explain`: a line said with the explain gesture.
- `fight.*`:
  - guard up;
  - jab, cross, hook and body;
  - shove, slip, block, stand down;
  - hit by each punch;
  - an NPC throwing each (`fight.npc.throws.*`, measuring him);
  - footwork in and out and round him, bare and guarded;
  - knocked down and the get-up, his and a man's;
  - the police with truncheons (`fight.police.*`): him in a crowd of four, an officer fighting him, a shove and a body shot at 0.72 m, and an officer knocked down.
- `gun.*`: draw, aim and fire, holster, strafe.
- `police.truncheon.*`: an officer put down in front of him at three stars, his truncheon drawn (`drawn`), squared up and swinging it (`squared`); one who runs after him (`chase`) and comes up to him (`arrive`).
- `car.<kind>.get_in`, `.sat`, `.get_out`, for the hatch, sedan, van, sports, mini, jeep, pickup, police car, horsebox and bus:
  - each put down in front of him on open ground (`goto open 16`) and got into from `goto round 0`, measured against the car (its seat, its doors, its wheels); the bus is parked there by the check (`spawn bus` sends one along its route) and got into from `goto round 6`, beside its one door (its front is out of reach);
  - `car.carjack.get_in`, a driver at the wheel;
  - `car.drive.*` at the wheel: pulling away down a street from the nearest car; steering left and right and braking a hatch on the open field west of Cold Keld (from the street, the turn ran into the walls at its end: a crash measured as his steering).
- `moto.*`:
  - the mount from in front, the left and the right, and the dismount after each;
  - pull away, cruise, a turn each way, braking, stopping with a foot down (the right turn is a play of its own from the same start: after the left turn, a right one ran him off the open ground into a wall, a knock that throws him off), on the open moor of Ashby Fields;
  - a weave, the rear-brake skid, a wheelie, the hop-off at walking pace;
  - a lad from the recs riding (`moto.npc.lad_riding`: the lads come on only out of his sight inside 110 m, so he is put 150 m off first, then 45 m off).
- `scooter.*`:
  - pull away, cruise, a turn each way, a hard stop, sat still;
  - getting on and off a parked one;
  - an old lad riding his (`scooter.npc.rider`).
- `farm.tractor.*`, `farm.quad.*`: getting on, driving or riding with a turn, getting off.
- `trap.*`:
  - getting up onto a trap and down;
  - driving it: moving off, trot, pushed on, a turn, pulled up;
  - riding along beside a driver: up, sat, down;
  - a driver and his horse going by (`trap.npc.driver_and_horse`).
- `npc.*`: a townsperson walking; the folk with their gear (pensioner, mum with a pram, postie, busker with his guitar, an old lad on a scooter).
- `animal.*`:
  - a loose horse;
  - the coursing dog slipped and running;
  - a stray trotting, sniffing, sitting, scratching and lying;
  - sheep grazing and walking.
- `screen.*` (with `--screen`): the bike mount from the left, a left turn on the bike, a left turn on the scooter, a run's stop, a jab, and getting into the hatch.

### Not covered

- **A walk.** Natively only the binary keys reach the game; the part-stick walk is the browser's `pad stick`. The townspeople's walk (`npc.walker`) and the crouch-walk stand in.
- **An arrest, being hauled out of a car, and the carjack's pull.** These have no animation in the game: an instant `exit_car`, and a driver put beside the car.
- **Being tipped off a scooter.** It is a ragdoll and is covered by the ragdoll checks.
- **Lip sync to the recorded takes.** It needs the page's audio clock (`harness/mouth.mjs` measures it).
- **Horseback riding, cattle, and a dog on a lead.** They do not exist.
- **The site's watchman's dog, the stealth guard dogs, the hare's own feet, and the coursing men.**
  - The watchman's dog's node is private, with no accessor.
  - The guard dogs need the docks set up.
  - The hare and the men have no soles constant.
- **Cut scenes.** Their figures are the same posing as `act.*`. A scene's own blocking needs the story director and its voice clock.

## The baseline

`harness/anim/baseline.txt` has one line per measure:

    check  measure  value  unit  better  tolerance  noise

It is written by `--bless`, which runs everything twice. The noise is the difference between the two runs. The tolerance is the largest of:
- a floor by unit: 0.5 cm, 1 degree, 1 m/s³, 0.2 m/s², 1 cm/s, 1 %, two frames (0.034 s), 0.5 px, 0.05 of a ratio, 0.2 of a grey level;
- 5% of the value;
- three times the noise.

`--bless --only <checks>` replaces only those checks' lines. Re-bless after a change that is meant to move the animation, read the diff (only the checks you meant should move), and say in the commit message which moved and why, as for the told goldens.

The report (`out/anim/report.md`) lists:
- what is worse, worst first: the change over its tolerance;
- what is better;
- what changed with no better way;
- what is missing or new;
- the worst numbers today ("Worst today");
- what to do about them ("Recommendations", below).

"Worst today" ranks each measure by its value over where it starts to show. Those thresholds are `BAD` in `anim/recs.mjs`; they are chosen, not measured, and they rank the findings, nothing else.

## Recommendations

The report's last section turns the findings into advice, made from the run by
`harness/anim/recs.mjs` (`recommend`). It changes no measure, tolerance or baseline: it only reads
a run, so `node harness/anim.mjs --from out/anim/pose.txt` remakes it from a kept run in a second.
Each recommendation gives:
- **The player sees**: the finding in plain words ("a wheel goes 28.5 cm into the road").
- **Measured**: the worst number and the others of the same group.
- **Likely cause**: from the kind of measure, sharpened by what reading the owning code found.
- **Where to look**: the files and functions that pose that action.
- **Fix**, and **Copy**: a good pattern elsewhere in the game, where there is one.
- **Size**: small, medium or large, and the exposure.

The ten with the highest priority are written out; the rest are a line each in a table.

**What counts.** A `lower` measure is a finding past its `BAD` line. A `near` measure (the lean
into a turn, the rider's sway) is judged by the first line of `LOW` for its measure and check: one
with only `lo` is a finding under it (none at all counts as `LOW_CAP`, 4, times past it); one with
`lo` and `hi` is a finding outside that band, 1 at its edge and one more each band's width past it
(at most 4).
A contact off by the same amount all the time (`STEADY`: its mean within 5% of its most, 1 cm or
more) is an offset between the rig's point and the prop's, a finding at its line even under it,
because it is a number to correct. A contact or hand goal off for only a frame or two (its mean
under 0.3 of its most) is ranked by its mean: that is a blend taking the hand to a new target, not
a gap. `IGNORE` leaves out what is not a fault (a jump's float).

**Leaning on two wheels and on four.** A bike leans to balance its turn: its `lean_ratio` is
judged against 1 (a finding under 0.5) and its rider's `body_lean_ratio` under 0.3. A four-wheeler
(`FOUR_WHEELS`: the tractor, the quad, the mobility scooter, the old lad on his; the dumper too
when it has checks) does not lean like that. Its machine rolls a little out of the turn on its
springs, so its `lean_ratio` is expected at -0.12 to -0.05; upright, or leaning in, is a finding.
What reads on four wheels is the rider leaning in, a little: his `body_lean_ratio` is expected at
0.1 to 0.3, under it stiff, over it thrown in like a bike rider. On four wheels the rider's lean,
his sway and the machine's roll are one recommendation (the owner's `families` and `head`), told
by the rider's lean. These are how findings are judged and ranked only: the measures, their
tolerances and the baseline are as they were.

**Priority** is severity x exposure. Severity is 1 at the line and one more each time the value
doubles past it (1 + log2 of value over line), so a 30x pop does not drown everything else.
Exposure is how often a player sees the action (`EXPOSURE`): core 3 (standing, running, turning,
riding the bike, getting in and driving a car), often 2 (jumps, rolls, the crouch, the mantle,
punches, the bike's mount, the scooter, townspeople walking), sometimes 1 (the farm machines, the
trap, the gun, being hit, sitting, carrying, the animals), rare 0.5 (gestures, swimming, the
coursing dog).

**Groups.** The findings are grouped by owner and the rule's family (pops and their jerk are one
family, the feet another, the contacts another...), so one cause in one piece of code is one
recommendation however many checks and measures show it. A group is told by its worst finding,
a jerk only where nothing else in it shows (the jerk is the pop's third derivative; the pop says
where). An owner can fold one family into another (`families`: the bike's wheel in a rise and its
jump over it), put all its findings in one (`merge`: every number of the mantle comes from the one
missing climb), and say which rules head its group (`head`).

**The tables** (all in `harness/anim/recs.mjs`):

| Table | What |
| --- | --- |
| `BAD` | measure -> where it starts to show (ranks "Worst today" too) |
| `LOW`, `LOW_CAP`, `FOUR_WHEELS` | `near` measure and checks -> where it starts to show: too little, or outside a band |
| `STEADY` | the contacts whose steady offset is a finding |
| `IGNORE` | (checks, measure) that are not faults, and why |
| `RULES` | measure -> family, what the player sees, the likely cause, the fix, the size, a pattern to copy, how it is ranked; first match wins |
| `OWNERS` | check prefix -> the owning code (`look`: files and functions), what the actions are, exposure, and `notes` per rule: the cause found by reading that code, its fix, size and a pattern to copy |
| `EXPOSURE` | exposure -> weight |

The causes per measure:

| Measure | Likely cause |
| --- | --- |
| `<mark>.*_pop` | a state boundary with no blend or transition |
| `root_pop_cm` | the root placed from something that steps (the simulation's position, the ground at one point) |
| `pose_pop_cm`, screen pops | a key or a weight that steps, an IK target that jumps |
| `rot_pop_deg` | an unblended keyframe, an angle wrap, a two-bone solve whose twist flips |
| `jerk_*` | a curve with a kink: a ramp switched on at full rate |
| `foot_slide_*` | the stride or the cycle rate does not match the ground speed |
| `hoof_slide_*` | the same, and nothing pins a planted foot (copy `beasts/hooves.rs`) |
| `sink_cm`, `float_cm` | the soles not set on `footing::at` under them, or the wrong surface |
| `wheel_*`, `hoof_wheel_*` | the machine stood on the ground under one point, not each wheel |
| `knee_backward_deg` | an IK target out of reach, a degenerate solve, a keyed knee past range |
| contacts (`grip`, `seat`, `peg`), `hand_goal` | offsets between the rig and the prop, a target out of reach or a frame late |
| `body_lean_ratio` | the posing does not lean the rider by the turn rate (on four wheels: too little or too much) |
| `lean_ratio` | the machine's lean does not follow the turn (a bike's to balance; on four wheels a little roll out) |
| `rider_sway_rms_deg` | no secondary motion on the machine |

**Adding to it.** A new check needs its prefix in `OWNERS` (with the files and functions that pose
it); a new measure with a `BAD` or `LOW` line needs a rule. `node --test harness/anim`
(`anim/recs.test.mjs`) fails until they have one: it reads the checks from the baseline, the
catalogue (`checks.rs`), the gestures and the screen layer, and checks every owner's files and
functions are still there. A run that meets a check without an owner, or a finding without a rule,
names it at the top of the section. When reading code shows why an action fails, write it as a
note on its owner, so the next report says it.

### The first baseline (2026-12-13)

202 checks (196 pose, 6 screen), 5063 measures, all driven, no timeouts. The pose layer runs in
about 22 s on the Studio once built. Run twice, every pose measure came out the same to the
last digit: its noise is nil, and its tolerances are the floors and the 5%. The screen layer's 26
measures moved a little: at most 0.03 grey levels of change, 0.09 of a pop ratio, 0.8 px of
height; every captured frame was exactly 1/60 s of game time.

The worst of it then, for the author to judge in game (not fixed here):
- the mantle onto a wall and onto a car roof: the pelvis jumps 87 cm and 79 cm in one frame (a
  hand 103 cm), a snap rather than a climb;
- the bike's rear wheel 28 cm into the bank of Whinney Gill at about (-672, 35), and bike and
  rider jumping 21 cm in a frame over it (`moto.cruise`). No road is there: the ride goes north
  over open grass in Carr Lane Estate and crosses the gill's natural channel, a bank of about 1
  in 2.4 down to its bed. That is fair terrain, not a map fault, and the map is left as it is;
  every road that crosses a beck goes over on a small bridge;
- the jumps' and rolls' peaks of jerk (the hands and head at the take-off and the roll's end);
- the mount from in front: the right leg folded heel to hip, the ankle 10 cm from the hip, as it
  goes over (`knee_backward_deg` reads it as 179: the knee bent past its range);
- feet sliding while planted at a run, a sprint and on the turns (2 to 4 m/s), the same order as
  `anim-quality.mjs`'s reference (`slide_cm_per_s` 231 at a run);
- the scooter, the tractor and the quad lean nothing into their turns (`lean_ratio` 0), and the
  bike rider does not move on the bike (`rider_sway` under 0.01 degree);
- the punches' forearms turning 90 to 127 degrees a frame faster in one frame (`rot_pop_deg`).

A jump's `float_cm` is the jump itself (him off the ground for half a second), not a fault.

## Commands

None of its own: the pose layer drives the game headless with the commands in [game.md](game.md)
(`tp`, `look`, `goto`, `moto`, `scooter`, `box` ...), and the screen layer the page's pause.

## Snapshot fields

None of its own: the screen layer reads the probe's `aq` ([animq.md](animq.md)).

## Relation to the movement-quality harness

`node anim-quality.mjs` (docs/animq.md) plays a suite of on-foot and fight movements in the browser and scores them against human and game norms. Use it for the gait's realism, responsiveness and the shape of transitions.

This audit instead covers every action, vehicles and animals included. It runs headless in a couple of minutes, keeps a per-measure baseline with tolerances from measured noise, and reports better, worse or unchanged. The two share the probe's idea of reading the figures as drawn.

## Commands

none: the audit drives the game with the commands of the other pages (`checks.rs`).

## Snapshot fields

none: it reads the scene and the simulation directly (`rec.rs`), and waits on the fields of the other pages.
