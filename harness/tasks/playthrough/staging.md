# Playthrough: Cut scenes and conversations badly staged

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P11 The game's first shots are of a wall.** `gpu-1/01-out` release cut shots #0 (0:00-0:09,
  `ev/e000015.jpg`) and #4 "Nobody came" (0:33-0:38, `ev/e000341.jpg`): the camera
  (`angle 160`) is in the prison yard and Ladjo is behind the wall; same on WebGL. Shot #1 puts the
  camera flat on the wall end with Ladjo small, back turned, under the title (`ev/e000105.jpg`).
  No fade-in at 0 although the cut says `fade in 3`. Likely `story/scenes/01-out.txt` cut
  `release`, and `core/src/story/director.rs` (no check that the subject is visible). Fixed when:
  Ladjo is in every release shot on the lines sheet.
  Done: the release cut is re-staged from the road side (STORY.md section 8): he starts at the
  wicket of HMP North Sands' new gatehouse (`map/src/town/gatehouse.rs`, `assets/prison_gate.py`)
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
  open|shut` and effect `board <vehicle>` (docs/story/cuts.md). The prison has a stop now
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
- [x] **P62 At the bus station his feet and everyone's go into the platform.** From the author,
  after P12. The concourse's paving is laid 0.2 above the ground; people are drawn at
  `world::surface_y`, which knew only the site's paving (0.1), so feet were 0.1 m in it.
  Done: a site's raised levels are data (`roads::sites::Site::raised`: the concourse, a pub's
  bowling green), laid by the builders from it and stood on by `surface_y`; the test
  `every_raised_surface_a_site_lays_is_stood_on` fails for any surface a site's builder lays
  more than 5 cm over the paving that is not stood on. Shown by `do "tp -690 -504.3 1.571; ped
  4; orbit 50 4.5 0.3 0.4; shot"` and 01-out's arrive stage from a low camera.
- [x] **P63 Wheels and Ladjo still slightly in the kerb.** From the author, after P62: on Garth
  Road by Pigeon Bank Allotments his shoes and a pram's wheels were a few cm into the pavement.
  The roads lay a pavement 0.14 over the road's line (a 4 cm skin and a 10 cm kerb), and round
  a junction's corner on heights of their own; `world::surface_y` stood people 0.1 over the land
  there, and on the carriageway on the land, not its skin. Measured over every tile, people
  stood a median 4 cm in pavements (5% of points 16 cm), 12-15 cm in corners' paving, 4 cm in the
  carriageway. Done: `surface_y` stands them on the roads at `town::road_top`, the height the
  road builders lay there: along a road its strips' own (`band_top`, `band_span`, the sections
  `stretch` finds, `ribbon_y`; footpaths' treads and worn scars), at a junction, turning head,
  road end or roundabout the triangles of its own `node_surface` (`junction_tops`, built once a
  junction); the pram and trolley stand on what is under their wheels (off a kerb ahead of her
  the pram's front goes down), dogs, a floored man and the busker's case on `surface_y`. The test
  `feet_stand_on_the_roads_as_they_are_drawn` samples 600,000 points of the roads' surfaces over
  the town and fails if any is stood 2 cm off what is drawn (or more than 1 in 10,000 by 1 cm).
  Shown by `do "time 12; hud off; place pigeon; ped folk mum; wait 1.5; orbit 150 2.2 0.2 0.15;
  shot; tp -445.6 -442.7 0; wait 1.5; orbit 90 3 0.3 0.25; shot"` (a corner's paving).
- [x] **P13 Silent cut in 08 has no Abraham; strangers loiter at the phone box.** `gpu-1/08-the-ordeal`
  6:44-7:30 (`ev/e004097.jpg`, `e004160.jpg`, `e004280.jpg`) and `gl-1/08-the-ordeal` 6:44
  (`ev/e004037.jpg`): "full on ladjo+abraham" has Ladjo's back to camera and no Abraham; both
  "close on abraham" shots frame Ladjo; "Say something, old man" is said to nobody. Two men (WebGL: a
  constable and a workman) stand by the kiosk through the call and the silent cut, one inside
  Ladjo (`ev/e003441.jpg`, `e004344.jpg`). Likely `core/src/story/director.rs` (`put abraham`
  walking in from out of sight too late for a cut), `core/src/sim/crowd.rs` (clear a cut's set).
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
  **Done.** While a cut or talk holds the camera (`Asked::shield`) the job markers, the boards'
  markers and the pickups are not drawn and `jobs_json` sends no `mk` (the page draws no marker);
  a job marker within 3.5 m of the camera is not drawn. Proof: no marker in the cut frames of
  `fix-stage` (the pickup token in 06 at 1:37 is hidden by the last fix, story-06 on WebGPU).
- [ ] **P65 The speaker off screen, cut off or shot from behind in talks and cuts.** Batch
  `gpu-2026-11-27` (2026-11-27, main `0cf9068`); the worst first:
  `09-the-exchange` 7:55-8:03 (shot exchange#11, `ev/e004755.jpg`): both of Sophi's lines ("dadus
  says kushti bak", "That lad's dropped his keys") over an empty wall, a bollard and the quay,
  only a sliver of a shoulder at the right edge; 8:04 (exchange#12, `ev/e004845.jpg`) Garbo's
  "Out you go, pet" with only a hand at the left edge. `03-graft` 6:27-6:32 (`sheets/lines-001.jpg`)
  Garbo's first two lines over a profile of Ladjo at the newspaper board; 6:37-6:56
  (`frames/t00412.jpg`) Garbo from behind and the side; 7:06-7:14 Ladjo's answers from low behind
  him. `06-the-horse-fair` 0:25-0:28 (`ev/e000260.jpg`) Abraham's "We'll settle it the old way"
  from behind him, the dealer facing us. `06-market-day` 4:12 (`ev/e002521.jpg`) Sophi in profile
  facing away for "Well? Did he pay you?", 4:14 (`ev/e002548.jpg`) Ladjo's reverse from high
  above, paving behind. `12-home` 0:17 (`ev/e000179.jpg`) Sophi's "I know. Don't." with only her
  head at the bottom edge under the subtitle. `11-the-viaduct` 2:05 (`frames/t00126.jpg`, and
  `12-home` 0:00) Sophi's "You look terrible." over an empty dark moor. `02-the-green` 7:49
  (`frames/t00470.jpg`) the back talk opens on Maureen side-on at the knees, looking out of frame.
  `01-out` 5:54-6:15 (`frames/t00372.jpg`) the constable's close-ups cut off his helmet. P18 and
  P19 (done) are back in these. Likely `talk_camera` and the cut shots' subject checks
  (`core/src/story/director/camera.rs`, `sight.rs`). Fixed when: on the lines sheets of these runs
  every speaker is in frame, at least three-quarter on, clear of the subtitle.
- [ ] **P66 People inside each other or in the wrong place across cuts.** Batch `gpu-2026-11-27`:
  `09-the-exchange` 7:51 (exchange#10, "Got him. Come here, you.", `ev/e004717.jpg`) the lad
  stands inside Ladjo, his chest through Ladjo's raised hands; `06-the-horse-fair` 0:18 and 0:34
  (`ev/e000190.jpg`, `ev/e000345.jpg`) Ladjo's close-up mark is in the horse line, a horse's
  body and tail against his back and through his arm; `04-the-old-man` 1:32 (`frames/t00092.jpg`)
  he stands right against the seated Abraham, his back over most of the frame; `days-wed`
  0:19-0:21 (`frames/t00020.jpg`) the wide from behind Abraham has Ladjo 4-5 m off by the gate,
  the closes either side have him beside Abraham; `11-the-road-back` 3:49 (`ev/e002297.jpg`)
  Maureen's "Get in. Get in" against the wall between two front doors, not in her doorway. Fixed
  when: nobody overlaps anybody (or a horse) in these shots, and places hold across a cut.
- [ ] **P67 07's war cut: the fire as tall as he is, Abraham stood in it, sat and stood by turns.**
  Batch `gpu-2026-11-27`, `07-the-approach` 13:52-16:46: in Ladjo's close shots the flames are as
  tall as he is and cut through his arm, and a loose flame floats behind his head
  (`ev/e008891.jpg`, `ev/e008825.jpg`); Abraham's shots (war#5, #10, #17: 14:42, 15:38, 16:44)
  put the flames and the pot crane in front of him, as if he stood in the fire; in the wides he
  sits on a bale ("Sit down.", `ev/e009626.jpg`) but in war#8 and #15 (15:08, 16:34) he stands;
  in the wide (16:02-16:24) Ladjo sits on thin air in front of the log bench (P17, done, back).
  The flames are small in the wide. Likely the fire's flame billboards (their size by distance
  to the camera), the cut's camera marks in `story/scenes/07-the-approach.txt`, and the sit pose's
  seat (`render/people.rs`). Fixed when: the flames are the wide's size in every shot, none
  floats loose, Abraham is not filmed through the fire and sits in every shot, Ladjo on the bench.
- [x] **P68 The follow camera left pitched straight down, or jammed against him, after an act
  and against walls.** Batch `gpu-2026-11-27`: `02-the-green` 0:08-0:11 the `door` act's camera
  is inside his head (half his face cut away, `frames/t00009.jpg`); after it, 0:14-0:56, the
  follow camera stays jammed against his shoulder (`frames/t00030.jpg`), and after the `tether`
  act, 1:04-1:48, it looks straight down on him from overhead for 44 s (`frames/t00080.jpg`;
  again a moment at 4:30). (The tool stood idle there, 40 s a stage, as no player would: fixed in
  the tool, see tool-limits; but the camera should not be left like that.) `09-the-exchange`
  6:56 (`frames/t00416.jpg`) through the open bay the camera snaps to an overhead view against
  the wall; `08-the-ordeal` 6:53-7:00 (`ev/e004138.jpg`) during the "found" narration the camera
  is on his head looking down at the double yellow lines, no phone box and no Abraham, and
  7:36-7:57 (`ev/e004567.jpg`) the box's red frame fills a third of the screen; `04-the-old-man`
  1:43 (`ev/e001033.jpg`) the road cut's first shot is inside a bean row; `06-market-day`
  3:42-3:54 (`frames/t00222.jpg`, `t00234.jpg`) the stall's awning fills half the screen and hides
  him. Likely the act's camera hand-back and the follow camera's pull-in
  (`core/src/story/director/camera.rs`, the follow camera's collision in `core/src/app.rs`).
  Fixed when: after an act the follow camera is back at its height and pitch, and none of these
  frames shows a wall, leaf, awning or the road filling the shot.
  **Done, 2026-11-28 (02, 08; 04's shot; 06 and 09 left, below).** Three causes. (1) Nothing
  put play's camera right when an action ended: the action walks and turns him, the follow
  camera kept the yaw he arrived with, and at the wagon's door that was into the wagon (0.86 m
  off his shoulder for as long as he stood). (2) His cob's box in the town stayed when the cob
  was gone: knelt at the cut tether he was beside a horse that was not there, the camera found
  no room behind him at any height but overhead, and looked straight down on him (lift 1.2).
  (3) After a cut scene the camera's side was chosen by a ray, not by the camera's own rules (a
  ball, the fingerposts' arms, the ground, the lift), so by the phone box a side with "room" put
  it 0.9 m from his head. Now one hand-back (`Director::hand_back`, `Sim::camera_hand_back`;
  `docs/story/actions.md`, "Handing the picture back"): the follow camera is put to its own
  framing at once, turned the least to where it has three metres and no lift, by its own rules;
  after an action the picture is eased over to it in 0.6 s, after a cut scene it cuts. The
  action's camera stands on a side of him where there is room for it (not in his head at the
  door). A tethered horse that is away takes its box with it (`animals.rs` `tether_boxes`).
  The follow camera walking, running and driving is the same to the last digit as before
  (`app::tests::feel::camera_record`, 22,654 frames against the build before). Tests:
  `app::tests::handback`, `sim::camera::tests::handed_the_picture_back_the_follow_camera_has_room`,
  `story::director::tests::after_a_cut_the_games_camera_has_room_behind_him`,
  `animals::tests::a_tethered_horse_takes_its_box_with_it`.
  04's road cut opened from inside a bean row's leaves (the row's box stops short of its
  ends): its first shot is now taken from the gate (`story/scenes/04-the-old-man.txt`;
  story-04 shot `08-road-road-01-wide-brazier`; the scene's sheet needs looking at again).
  **Not done:** `09-the-exchange` 6:56 (walking in through the bay the follow camera goes
  overhead between the door jambs) and `06-market-day` 3:42 (a stall's awning between the
  camera and him as he walks the market) are the follow camera's own rules while walking, with
  no hand-back in them: changing those changes how the camera feels everywhere near walls, which
  is the author's to judge in play.
