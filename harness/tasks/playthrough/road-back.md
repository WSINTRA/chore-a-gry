# Playthrough: The road back, the viaduct and home (11, 12)

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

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
  (10:36, `t00636.jpg`). Likely `story/scenes/11-the-road-back.txt` marks, `map/src/town` back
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
  **Done.** Cause: the sun was midsummer's at 54.6 N on solar time (`map/src/sun.rs`), which never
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
  until he goes down. The road graph (`map/data/network.txt` School Lane `-898,-240 -1000,-335
  -1120,-380`) runs straight through there, but the game's own `way -1004 -336 -1040 -350 1.2`
  goes round it by (-1022, -335), and a hatch put in the lane there (`cartp lane -1005 -337
  -1.93`, W for 4 s) ends against it at (-1018.4, -350) with 27 damage, on a pavement by a
  hedged green (scenario steps below, shots `sl-aerial`, `sl-drove`). From the air the bend is
  laid as the pub's car park (bays and lamp posts on the road's line), with a hedge and a
  green beyond it where the lane should carry on. Likely `map/src/town/graph.rs` /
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
- [ ] **P80 11 opens with him 3 m under the road at Beckfoot Bridge: the narration over black.**
  Batch `gpu-2026-11-27`, `11-the-road-back` 0:00-0:17 (`ev/e000007.jpg`): "Mallone rang the
  police himself ..." and "So now it was the lot of them ..." play over a near-black frame, a
  blurred moon and shapes, with the HUD and crosshair up; the log has him at y -1.24 at Beckfoot
  Bridge, and the car he gets into at 0:19 at y 1.8. Likely the scene's start mark under the
  bridge deck (`story/scenes/11-the-road-back.txt` `start`, or the floor under a bridge,
  `world::floor_y`). Fixed when: the opening narration shows him, the bridge and the van, with
  his y on the road. (Only when 11 is started on its own, as the dev menu's jump does: in
  `continuous` 2:21:09 he follows on from 10 sat in the van on the road, `frames/t08470.jpg`.)
