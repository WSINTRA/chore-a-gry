# Playthrough: The story's things missing

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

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
  Likely `core/src/sim/crowd.rs` (police at story set pieces), `story/scenes/05-crossing-over.txt` (the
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
- [ ] **P69 Placeholder props at the camp: a plain white chair, red and blue cubes.** Batch
  `gpu-2026-11-27`: `07-the-approach` 16:02-16:24 (`ev/e009626.jpg`) a flat white untextured
  chair stands by the fire; `09-the-horsebox` 14:10-14:26 (`ev/e008505.jpg`, `ev/e008653.jpg`) a
  stack of plain red and blue cubes beside Abraham, one filling the right edge of his close-up at
  14:25; the same cubes in the dev menu's jump to 12 (`out/webgpu/devmenu` 09-12-start). Likely a
  camp's props without their meshes (the camp place, `map/src/town/places/camp.rs`, or a scene's
  `prop` lines). Fixed when: they are modelled things (a stool, crates) or gone.
- [ ] **P70 The picture says otherwise than the line.** Batch `gpu-2026-11-27`, low:
  `03-graft` 3:26 (`ev/e002067.jpg`) a cheerful "KUSHTI +£52" toast under the narration that
  "they paid him short"; `05-crossing-over` 0:25 and 1:01-1:23 Maureen's "I've got him! He's with
  my mare" with only her mare in shot, never the cob; 0:07 (`frames/t00007.jpg`) the "Get to the
  wagon" marker 15 m out in the field from the wagon and the burning trap; 2:32-2:46
  (`frames/t00158.jpg`) Mallone's lads followed him "and then they didn't", but their white van
  sits nose to tail with his car at the gate through the line; `10-the-warehouse` 0:00-0:22
  (`sheets/lines-001.jpg`) "Ladjo sat in the dark among Mallone's product" over him standing in a
  lit store room. Fixed when: each picture agrees with its line (no pay toast under a staged
  line, the cob by the mare, the van gone, him sat in the dark).
