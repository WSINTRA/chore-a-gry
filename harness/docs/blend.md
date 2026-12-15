# Pose blending and the snap measure

`core/src/render/blend.rs`: how one pose becomes the next without jumping (easing, tweens,
springs, masks of joints, crossfades, and inertialization: whatever jumps in one frame after
all the posing goes on from where it was and the difference dies away over 0.12 to 0.42 s), and
the measure of what is left. While a blend is under way a joint not moving fast on purpose turns
at most 22 degrees in a frame. Part of the harness's reference: `harness/README.md`. Scenarios
`transitions` and `feel`.

A blend is an event with a start and an end: crouching and standing, sitting and getting up, a
gun drawn and put away (tweens), and whatever jumps getting into and out of a car or a trap, on
and off a bike, up from a knock-down, into and out of a fight, a gesture, a jump or a roll
(inertialization). Plain standing, walking and running are never blended: the gait is drawn as it
is posed, however fast it moves a joint; on foot he is drawn where the simulation has him and
facing as it does (a sharp turn is the simulation's own, made at a body's pace, with his head
and shoulders ahead of his hips on a spring that is at rest whenever he is not turning: `rule
turn`; his travel is not something to blend: the root's place is blended only as
far as the pose moves it, his hips going down to sit); and outside a blend's time nothing is
changed at all. The tests in `core/src/app/tests/feel.rs` hold that, at the harness's fixed step
and with frames as ragged as a browser's (which is where blending his travel left him metres
behind the camera's aim), with the walk's and the run's swing pinned to what they were before
there was any blending; scenario `feel` checks it in the browser, stepping by the wall clock
(`#@ query step=real`).

Up from a knock-down the blend begins with the figure's root where the body lay and brings it
upright over three quarters of a second, each limb keeping its turn against the trunk (not each
part on its own about a root already stood up, which took the hips up before the legs were
under them); out of a ragdoll and out of a roll his soles are kept on the ground until that
blend is over (`people::feet_up`).

`?blend=0` in the page's address (or the dev menu's "Pose blending" switch, or the command
`blend 0`) turns all of it off, to compare in play: every pose is then drawn as it is posed, as
before there was any blending.

Changes to how something moves that are not blends have a switch each, by name
(`core/src/compare.rs`: `plant`, `turn`, `camera`, `wind`, and the fights' `buffer`, `aim` and `react`: `harness/docs/fight.md`): `?plant=0` in the page's address, the dev menu's switch
of that name or the command `rule plant 0` turns that one off, and it moves as it did before the change; the
snapshot's `rules_off` lists the ones off.

To compare two builds frame by frame (the player's joints, his root as drawn and as simulated,
his feet and head, the camera, and the people near him, over standing, walking, running,
circles, sharp turns, steps to the side, a jump, crouching), at the fixed step and with ragged
frames: `FEEL_OUT=<folder> [FEEL_BLEND=0] cargo test -p chore_core --release --lib feel_record
-- --ignored` writes `fixed.csv`, `real.csv` and `slow.csv` there.

The measure: each major joint of a figure (the root, pelvis, back, thighs, shins, upper arms,
forearms, head; not the feet, toes, collarbones or hands) compared with the frame before, as the
angle it turned in that frame scaled to 60 frames a second (so `speed` does not change it). A
turn of 25 degrees or more in one frame is a snap. Punches, slips and blows taken (the arms,
trunk and head) and the rolls (the whole figure) are fast on purpose and not counted; frames
drawn as a ragdoll are not counted, and the first frame stood up again is measured against the
ragdoll's pose.

## Commands

| Command | Meaning |
| --- | --- |
| `snap reset` | start the snap measure again (the `snap_*` fields, and `drawn_off`, `drawn_turn`, `screen_edge`) |
| `blend 0\|1` | the pose blending off (every pose drawn as it is posed) or on again |
| `rule <name> 0\|1` | a change to how something moves off (it moves as it did before the change) or on again: `plant` (a hoof that is down stays where it came down, `core/src/beasts/hooves.rs`), `turn` (a sharp turn on foot is made at a body's pace, at most 520 degrees a second, his head and shoulders ahead of his hips; let go of part way, it is finished: `core/src/sim/moves.rs`, `turn_to`), `camera` (the follow camera frames him by rule: it looks ahead of him the way he goes, comes down and in for a crouch, does not go up with a hop, and sits closer behind a motor that stands: `core/src/sim/camera.rs`), `wind` (the player's cob canters at 11.2 m/s for 20 s and gets his wind back in 10 s, and the HUD's breath bar is the horse's while he drives one; off, 9.7 m/s for 9 s, 16 s to come back and no bar, as before: `core/src/sim/cars.rs`, `WIND`; `harness/tasks/moor-ride.md`), `keep` (his own cob goes as he is kept: the top of the scale holds the canter a quarter longer and gets his wind back a fifth quicker, the floor as much less, full trust halves a bolt; the middle of the scale, a fresh game, is the trap as before: `core/src/cob/feel.rs`, `harness/docs/cob.md`), `kept` (his cob on the tether carries his neck higher and his ears forward the better kept, lower when dull, and nickers when he first walks up in a day; off, as every other horse: `core/src/cob.rs` `carriage`, `core/src/beasts.rs`), `trot` (in a trotting match his cob trots: Shift lengthens the trot to 30 km/h and, held past his wind, it shortens and breaks into a canter until Space pulls him back; off, the trap as out of a match: `core/src/trotting/gait.rs`, `harness/docs/trot.md`), `scootlife` (a scooter's rider sits to what it does: leans into a turn, braced by the pull, thrown forward by the brake, jogged by the flags, his head and hands with it; off, sat still on it: `core/src/render/scooters.rs`, `harness/docs/scooters.md`), `arms` (the police armed by the heat: truncheons from one star to four, swung through the fight's blows, nobody shooting; armed response with carbines and pistols at five, the only ones who fire; stingers in a car chase from three; off, as before: pistols from two, shots from the cars and the chopper, no stingers: `core/src/truncheons.rs`, `core/src/stinger.rs`, `harness/docs/police.md`), `motowheels` (a bike stands on both its tyres, pitched by the line between what each stands on; off, stood on the slope under its middle, a tyre into the bank of a dip and a jolt where that slope turns to a step: `core/src/render/motos.rs` `on_wheels`), `jumparms` (a jump's arms swing up from the crouch at take-off and come down at the landing over 0.22 s, from where they were and as fast as they went; off, flung there in a frame: `core/src/render/moves.rs`, `Swing`), `punchroll` (a fighter's arms, the player's, the men's and an officer's with his truncheon, are rolled about their length by the elbow's bend, so the forearm turns smoothly as a punch goes out and comes back; off, rolled towards a fixed front, and the forearm flips round in a frame as it passes that front's line: `core/src/render/people.rs` `reach_bent`), `turnroll` (the tractor, the quad and the mobility scooter roll a little out of a turn on their springs, by its speed times its turn, and the rider leans into it, the quad's the most; off, upright on their wheels and the rider leaned as before: `core/src/render/turnroll.rs`, the scooter's rider's `LEAN_IN` in `core/src/render/scooters.rs`), `mantle` (getting up onto a wall or a car's roof is a climb of 0.5 s: carried up and over onto it, the keys not moving him, dropped if he is hurt or knocked or the top goes; hands planted on the edge, pressed up, a foot onto the top, stood up; the snapshot's `move` is `climb` meanwhile and `on` changes at its end; off, on top in one step as before: `core/src/sim/mantle.rs`, `core/src/render/mantle.rs`), `motolife` (a bike's rider sits to what it does: a touch further into a turn than the bike, tucked in, head into it and nearer level, braced by the pull, thrown forward by the brake, jogged by the road, a look about cruising, shoulders with the bars; the lads gentler; off, sat still on it: `core/src/render/motolife.rs`, `harness/docs/moto.md`), `motosteer` (his bike answers the bars sooner and turns tighter up to about 49 mph; off, as before: `core/src/sim/moto.rs`, `harness/docs/moto.md`), `rollrise` (the end of a roll, and of the roll out of a hard landing, opens out of the ball through a rising crouch into the run over 0.36 s, eased at both ends, the head coming up last, and the roll out of a hard landing goes down into the ball from the shape he landed in over 0.16 s; off, he springs from the ball to his full height in the roll's last five frames, and drops into it from a landing in two: `core/src/render/moves.rs`, `opening`), `truncheon` (an officer's truncheon held as a stick, across his fist out of the thumb side: carried down, forward and out from his leg; squared up, raised by his shoulder angled out and back, clear of his head and helmet, his free hand an open guard in front; swung from there round and down at him, across both hands for a block or a push; off, along his forearm as a gun's barrel in the boxer's guard, up through his face: `core/src/truncheons.rs`, `core/src/render/people.rs`), `crowdcam` (the camera in a crowd: the follow camera goes up and over the people behind him instead of coming in to his head, and looks down on him knocked down; the fight camera, with no heading round the fight clear of people, goes up over their heads instead of coming in to his; off, a person in the way pulled either in to within 0.6 m of what it looks at: `core/src/sim/camera.rs`, `core/src/fight.rs` `box_camera`; scenario `crowd-camera`), `cordon` (the police about him kept to a few: no more cars sent than the heat's number counting those stood by him, nor past the heat's number of officers near him, the extras out of sight taken away; a car coming up stops clear of other vehicles and of people, its officers get out where there is room, nobody stands inside a vehicle; four at the most square up to him and the rest keep a moving ring 6 to 8 m off; no use key's prompt for a vehicle in a fight with the police (elsewhere it is what F does, as before); off, as before: `core/src/sim/response.rs`, `harness/docs/police.md`), `planted` (a fight's body shot staggers him a little and his guard comes back, his hands and head are kept out of the other man, and a knock is walked off a step each 0.32 m and a knockdown's carry eased in; off, as before: `harness/docs/fight.md`), `learnt` (the use key's generic "Enter vehicle" prompt is shown only until he has got into a vehicle with F three times (`firsts::LEARNT`, saved as `fi=`), and not at all with the Hints switch off; F works as ever, the snapshot's `prompt` is still what F would do, and every other prompt, a job's or the story's among them, is shown as before; off, always shown: `core/src/firsts.rs`, `harness/docs/firsts.md`), `frontmount` (over a bike's bars from in front his legs and arms are drawn as posed, not blended: a foot out of reach eased into it, the hands kept within reach and off his shoulders, the elbows back as he pushes on the number board and flings his hands out; off, as before, each frame of it restarting the blend, which folded his right knee heel to hip: `core/src/render/motos.rs` `mount_gait`), `motohead` (a bike as drawn eases its lean, its front's pitch, a foot put down and the ground's creases under it after the simulation's on springs, so the rider's head is carried, not kicked, into a turn, a wheelie, a stop or over a crease; the handling is the simulation's as ever; off, drawn exactly as the simulation has it: `core/src/render/motos.rs` `Drawn`, `harness/docs/moto.md`), `drivelife` (the player at the wheel of a car sits to what it does: pushed back into the seat pulling away, thrown forward by the brake or a knock and coming back, swayed out of a turn, his head a little after his chest, his hands on the wheel; off, fixed in the car as before: `core/src/render/drivelife.rs`), `kerbspring` (a car goes up and down a kerb on its springs: the lift, pitch and roll the kerbs under its tyres give it followed over some 0.13 s, so one driven along a kerb's line no longer jumps up and back in two frames, and a strip of kerb crossed in a frame is a small bump; off, taken in the frame it changes: `core/src/render/kerbspring.rs`), `boardease` (getting into and out of a car by its door is eased: the run round to the door gets going over 0.2 s and pulls up over 0.3 s, at the same 6 m/s between (so the way round takes 0.25 s longer), goes round the way's corners rather than turning on them, and is drawn as any other run; he turns on a spring, to the handle as he pulls up and square to the seat as he goes across; his hands go from the handle to the wheel as he settles and come off it as he gets up; his duck is taken up and let go without a snap, and he is drawn where the seat is in the tipped car as he sits; off, as before: from standing to the run and back in a frame, turned on the corners, the hands onto the wheel in a frame: `core/src/sim/people.rs` `update_board`, `core/src/render/people.rs` `board_pose`) |

## Snapshot fields

`snap_max` (the worst turn of one of the player's major joints in a frame since `snap reset`,
degrees at 60 frames a second), `snap_joint` (which: `root pelvis spine spine2 chest chest2
thigh_l shin_l upper_l fore_l ... head`), `snap_over` (frames with a turn over 25 degrees),
`snap_frames` (frames measured), `snap_now` (this frame's worst); `snap_npc`, `snap_npc_joint`,
`snap_npc_over` (the same over everyone on foot within 30 m of the camera); `blends` (inertial
blends the player's figure has started since the game began) and `blend_cause` (the joint that
started the last: a joint's name, or `root_at` for where the root is), `blend_held` (joint-frames
of the player's held to 22 degrees in a frame while a blend was under way), `blend_on` (false
after `blend 0`), `rules_off` (the names of the rules turned off by `rule`, with a space between:
"" when none is); `drawn_off` (the furthest the player on foot has been drawn from where the
simulation has him since `snap reset`, metres over the ground: 0 but for the hips going back
in a crouch and a roll's turn), `drawn_turn` (the most his drawn heading has been off the
simulation's, degrees), `screen_edge` (the furthest his head has been from the middle of the
screen, as a share of the way to its edge across or up: 1 at the edge, 9 behind the camera).
