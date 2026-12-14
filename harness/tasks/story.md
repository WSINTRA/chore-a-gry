# Story (`docs/STORY.md`, built with the story pipeline: `docs/STORY_PIPELINE.md`)

Each beat is a scene file in `story/scenes/` and is played by the scenario the pipeline makes from
it (`harness/scenarios/story-<scene>.hw`); `node harness/story.mjs <scene>` checks, builds, voices
and plays it, and `harness/out/story/status.md` is the state of all of them. A scene is done when
its scenario passes on WebGPU, its contact sheet has been looked at and reads as scenes, and the
author has signed off its lines (no `draft`) and recorded them.

Done:

- [x] **S1 The pipeline.** Story files (`story/`), checker with file:line errors, compiled in,
  voice scripts with stable take ids, a scenario per scene, the run, the status table; the
  director in the core (stages on the jobs machinery, people on marks, cut scenes, dialogue and
  choices, narration, takes and music, words on the HUD and in the wordbook, saves).
- [x] **S2 The vertical slice, beats 1 to 4**: `01-out` (release cut scene with the narrator's
  opening, the bus, a stop-and-search with a choice), `02-the-green` (the varder, Maureen, the
  hearth and the mare, the cob found through the game's `gry` job), `03-graft` (a day's work, pay
  docked, the offer cut scene, a choice), `04-the-old-man` (the first lesson cut scene, words over
  things, water for the kettle). Twelve words learned. All lines are drafts.

To do, in the order of `docs/STORY.md` section 10:

- [ ] **S3 The author's pass on the slice.** Revise every `draft` line in `story/scenes/01-04`,
  record `voice/scripts/01-out.txt` .. `04-the-old-man.txt` (as `voice/takes/<take>.opus`: the
  pipeline takes `.wav .ogg .opus .mp3 .m4a .flac`). Decided 2026-11-23: the narrator is Abraham,
  old, years on (01 opens with him); the lieutenant is Garbo, Steve Garbit (`garbo`); music for
  01, 08, 10, 12 (`story/music.txt`). Fixed when: no scene of the slice says `draft` and
  status.md shows every take recorded.
- [ ] **S4 The Lav wordbook in `story/words.txt`.** Only the words `docs/STORY.md` names are
  there (source `docs`). Fixed when: every word is checked against the wordbook (`source lav`),
  with its variants, and the rest of the 279 are in.
- [ ] **S5 Places the story stands in for.** The prison gate (`HMP North Sands`, only on the road
  network; the lattice uses Skelby Power Station) and later the docks warehouse and the hidden
  camp (also only on the network). Beats 7-12 no longer stand in for anything: they play at the
  built `The Phone Box, Kiln Garth`, `Maureen's door`, `Number 14` / `Number 31 Garth Road`, `The
  Moor Lane`, `The Camp, Raven Gill` and on the deck of `Skelby Viaduct` (S10-S15). Fixed when: `needed
  places` in status.md is empty for the town that is the default; then re-check `story-01-out`
  shots 01-04 and the shots of those three scenes at those places.
- [ ] **S6 Props for scenes.** A kettle and brazier at Abraham's plot, a Gazette front page
  blowing over The Green (beat 2), a carrier bag for the release. Today the words float over
  empty marks (`story-04-the-old-man`). Fixed when: `prop` takes these kinds and the lesson's
  shots show them.
- [x] **S7 Performance.** Face rig (eyes, lids, brows, jaw, mouth corners) and finger bones in
  every skinned file; heads and eyes turn to the speaker, blinks, breath and weight shift,
  expressions (`face <e>`), speech from a take's loudness or the line's syllables, gestures and
  hand poses for everyone including Ladjo, seats on a step, a bale, a bench; the named cast on
  their own models (`core/src/face.rs`, `core/src/gesture.rs`, scenario `faces`). Still open:
  S7b-S7e.
- [x] **S7f Actions at the place** (docs/story/actions.md, scenario `story-actions`): a stage
  that gets him somewhere can have him do something there (`act examine|peer|kindle|lift|setdown
  <mark>`), the whole body knelt, squatting or up a step, Space to skip. 02-the-green has him look
  in at the wagon door, kneel at the cob's tether and take up its cut rope (prop `tether`), light
  the hearth (kept alight from then on), lift the bale, carry it and put it down by the mare, who
  eats. Still to come: the mare drinking (no water put out for her yet); feet slide a little as he
  turns on the spot into an action.
- [ ] **S7b Lean.** `pose lean` still stands upright (no wall or gate to lean on); `gesture gate`
  leans on nothing. Fixed when: a lean shot reads against a wall in `faces`.
- [ ] **S7c Props in hands.** The mug, the cigarette (`gesture tab`), the reins in a scene are hand
  shapes round nothing. Fixed when: `faces` shots `gesture-tab`, `hand-mug` hold the thing.
- [ ] **S7d Faces close up** (`faces` shots 01-112; before and after sheets, not
  committed, in `harness/out/before-faces/` and `harness/out/after-faces/`: `neutrals.png` in
  each, `after-faces/before_after_neutrals.png` side by side). Done: one
  head sculpt for everyone, Ladjo included (`person_kit.head_mass` / `head_detail` / `head_post`,
  `HEADS`; `assets/PEOPLE.md`): the big forms are now a smooth union of ellipsoids (`Implicit`)
  instead of a Laplace-smoothed voxel blob, which had worn every jaw, chin and cheek away and left
  all faces long, narrow, hollow-cheeked and alike. Faces are now a believable width at the
  cheekbones, cheeks and jaw angles, with a floor under the jaw, shallower sockets, a shorter-
  projecting nose (tip lift, bridge, hump per face), lips with volume, slightly wider-opening lids;
  every character has their own proportions (Abraham long-faced and weathered with loose jowls,
  Sophi young with her father's cheekbones, Maureen round and soft, the lieutenant square with a
  broken nose, Mallone the only gaunt face, the constable round and ruddy, Ladjo lean, strong-jawed,
  a knock in the nose). Skin tones spread from fair-pink to sallow, ruddy, weathered, olive, brown
  and dark, all darker than the one pink that burnt out white in the sun, with blotchy colour and
  `weather=` on the outdoor faces. Abraham's chin no longer tears on a wide mouth. Still wrong:
  the WebGPU sun still lifts the fair faces very light in full sun and in the story's backlit close-ups
  (`story-04-the-old-man` 07): an exposure / skin shading question for the client, as skin has no
  subsurface; the change in shape is smaller in game than in the Blender previews, and the faces
  still read a little long at the camera's 0.6 m `close` distance; hair is still painted or a cap-like shell (Mallone's and the
  lieutenant's hair, Sophi's helmet of hair, Abraham's white brows as flat paint); necks are still
  longish below the jaw on the slimmer people; ears are plain shapes; the mouth is a slit with a
  dark cavity (S7e). Mallone was kept gaunt for "Skin and Bone"; the author has since made him heavy-set (S18). Fixed
  when: each reads as the person `docs/STORY.md` describes at `close` framing.
- [ ] **S7e Lip shapes.** The mouth follows a take's loudness only, not its sounds (no visemes).
- [x] **S8 Beat 5 "Crossing over"** (`story/scenes/05-crossing-over.txt`, scenario
  `story-05-crossing-over`): the trap set alight on The Green (`burn`), the cut scene by it, a
  real street fight with two of Mallone's lads (`fight lad-one:brawler lad-two:coward`), Maureen,
  the first chase by his motors (`chase 2 safe`) up to Pigeon Bank. Words koramengro, pogger,
  trash. Draft lines. Still wanted: a burnt trap that looks burnt (today it sheds a wheel under the
  flames), the cob on the main road as the other way it can go.
- [ ] **S9 Beat 6 "Tests, allies, enemies"**: two of five done, draft lines: `06-market-day`
  (Sophi drives him in her van, `passenger`, lines over the ride; the `stall` job; words bickin,
  kin, dadus) and `06-the-horse-fair` (his mare in a dealer's shafts, a fair fight for her,
  `bout dealer big ring`, driven home; word grasni). Still to write: the coursing meet, the wagon
  past the police line, the Gazette reporter. (`06-*.txt`, one file per mission: the market with
  Sophi, the horse fair, the coursing meet, the wagon past the police line, the Gazette
  reporter; scenarios `story-06-*`). Needs: Sophi driving (an NPC driver for the player's
  vehicle), standing that changes what the estate does, the Puro's second story (section 9: the
  author and Romani reviewers on the words). Uses the `stall`, `fair`, coursing and `lift` jobs.
- [ ] **S10 Beat 7 "The approach"** (`07-the-approach.txt`, `story-07-the-approach`): written,
  draft lines. Abraham at the wagon step, the trap over the moor to Raven Howe, two patrin read
  (labels over marks), the trap down into Raven Gill, Abraham already at the fire, why the place
  is kept quiet (the stopping places, 1994). Words grigatem, patrin, tem, atch (chikni heard).
  Played at the built places: the trap pulls up at `The Moor Lane` gateposts below the mast, the
  first patrin on the north post, the second where the lane bends down off Raven Howe, then the
  lane to `The Camp, Raven Gill`, Abraham on a bale by its fire spot (scenario `moor-camp`). Still
  needs: patrin props and their reading (S6), a road tune for the drive (the author's), a bale or
  a log seat that `pose sit-bale` sits on at the camp's own logs (today a `prop bale` beside them).
- [ ] **S11 Beat 8 "The ordeal"** (`08-the-ordeal.txt`, `story-08-the-ordeal`): written, draft
  lines. Brenda at Sophi's pitch, the search (bus station, the Ship Launch), the phone box at
  night, the call as one shot through the glass (`Gigatronic Message`), Abraham with nothing to
  say, old Abraham's narration over it. Word rarti. Played at the built `The Phone Box, Kiln
  Garth` (scenario `phone-box`), across from the market. Still needs: a kiosk he can stand in (its
  collider is solid, 0.96 m square, so `teleport` puts him in its doorway, and the call is shot
  past its lit north panes at him there rather than through them), clear glass in the model
  (`assets/props.py`; painted today) so the shot can be truly through the glass, Mallone heard and
  not seen (S25). On `--client webgl` the night is drawn as day (`story-08-the-ordeal` shots
  08-21 at 21:30, the kiosk's panes unlit; `story-11-the-viaduct` at 03:00 likewise): the WebGL
  client's sky and lights do not follow the clock under the harness, where WebGPU's do. Fixed
  when those shots are night on both clients.
- [ ] **S12 Beat 9 "The exchange"** (`09-the-exchange.txt`, `story-09-the-exchange`): written,
  draft lines: the walk down to the staithe and in at bay B, Garbo, Mallone in person, "kek", Sophi
  let go, the lads grab him and one drops the store room's key, Sophi gets it into his coat
  (decided: a key), the door. Word kek. Still needs: Mallone's model heavy-set (S18), a walk that
  fails only on turning back (S19), the key as `stealth give key` (S20).
- [ ] **S12b The horsebox, played as Sophi** (`09-the-horsebox.txt`, `story-09-the-horsebox`;
  the creative review's recommendation 12): written, draft lines, between 09 and 10 while he is in
  the store room. `play sophi` (her own model on the shared rig, his controls; Ladjo kept and given
  back under 10's dip), the farmer's horsebox from Gill Head to The Green, Maureen with a torch, the
  cob and the mare led up into the box (`lead`), the constable on Garth Road (a choice; he lets
  her by either way, "Do I look like I'd know?"), the moor road to Raven Gill and her father at the
  fire. Still needs: a horsebox of its own (it is the panel van: no model, no ramp; the horses
  are shut in as the shot changes), the author's lines and a music cue if any, the cob and mare out
  in the intake (they are only off The Green; the intake's own cobs stand in).
- [ ] **S13 Beat 10 "The warehouse"** (`10-the-warehouse.txt`, `story-10-the-warehouse`): written,
  draft lines: the store room in the dark, the key, across the floor in `go` stages, a fight with
  the lad at the bay, Mallone's van out over Beckfoot Bridge (`Darkest Night`). Words wooder,
  praster. Still needs: the real stealth set piece in a scene (S20).
- [ ] **S14 Beat 11 "The road back"** (`11-the-road-back.txt`, `11-the-viaduct.txt`; scenarios
  `story-11-*`): written, draft lines: Mallone's tip-off, his motors to the Garth, Maureen's door
  (Sophi has the horses), past the police on Garth Road through the ginnels, a car to the viaduct;
  Garbo walks off, the fight with Mallone (`fight mallone:big`), "kek", he walks away. Word jal
  avree. Still needs: police and gang after him together (S21), doors by standing (S22), the
  viaduct set piece (S23). Played at the built places: the doors on Garth Road (`Number 31` puts
  its light off, `Number 14` keeps its chain on, `Maureen's door` opens: scripted `go` stages and
  toasts until S22), and the confrontation on the deck of `Skelby Viaduct` at night (Mallone's
  car across the road, the town lit below to the east, the moor dark to the west and north; Garbo
  walks back towards the town, Ladjo walks north off the deck; on WebGL it is still daylight, see
  S11). Mallone's epilogue went to
  `12-the-papers` (after the credits begin).
- [ ] **S15 Beat 12 "Home"** (`12-home.txt`, `12-the-papers.txt`; scenarios `story-12-*`):
  written, draft lines: Sophi waiting at the lane end with the trap, the drive in past the patrin
  on the gatepost (`Only Your Self To Blame`), Abraham's greeting in Romanes and Ladjo's answer,
  old Abraham's close; then the epilogue over the Gazette's front pages (S24). Words stiggerus,
  chavo, divvus, av-akai, misto, atchava, rashai, luller. Still needs: every HUD word with a
  Romanes entry and a switch that puts the whole HUD in Romanes for the last drive (today only the
  stage's own objective is written in known words), free roam from the camp after the end.
  Played at the built places: Sophi and the trap wait at `The Moor Lane` gateposts, the patrin on
  the north post, the drive is Raven Gill Lane down to `The Camp, Raven Gill` (its fire spot and
  the cobs in Raven Gill Intake); the epilogue at the same fire.
- [ ] **S16 Prejudice as mechanics** (`docs/STORY.md` 6.5): a shop that will not serve him, the
  guard who follows him, boards that will not hire him. The slice has the docked pay (narrated,
  `03-graft`) and the stop-and-search (`01-out`) as scripted moments only.
- [ ] **S17 Staging notes from the slice's contact sheets** (`harness/out/story/*.png`). The
  offer's two-shot (`story-03-graft` shot 08) looks past the van's roof at a small man; the
  burning trap of `story-05-crossing-over` (04-05) has boxy orange flames and keeps its paint, and
  its chase shot (15) shows no motor (they set off 45 m or more away); in
  `story-06-the-horse-fair` the after cut's dealer shots (15, 16) have an onlooker's back in
  front of them and the drive home (20) is shot over the stall tent's roof; the
  release's first shot (`story-01-out` shot 01) has a fence, not a prison wall, because the
  lattice town has no gate (S5); the lesson's wide (`story-04-the-old-man` shot 04) has a pale
  shed filling its right edge; shots never cut while a line plays, so a long line holds one
  framing. Fixed when: each reads as a scene on its own sheet.

Beats 7-12 are staged with what the story system has today; what they need from it (each scene
file says which of these it stands in for):

- [x] **S18 Mallone heavy-set** (decided 2026-11-23; `docs/STORY.md` section 3, `story/cast.txt`).
  The `mallone` model is the gaunt one (S7d); "Skin and Bone" is now ironic. For the character
  models' rework, not the story. Fixed when: `faces` and the `story-09-the-exchange` shots on
  Mallone show a big, heavy, soft-handed man, and `story-11-the-viaduct` his fight.
  (Done 2026-11-25: `people.mallone` rebuilt big and soft all through, a fleshier `mallone` head,
  short greying hair, the suit jacket open over the belly, a gold watch and signet ring; same 65
  bones, 23070 triangles. The named cast who wore townspeople's models, the two lads, the dealer
  and Brenda, have their own now: `meshgen::cast_person`.)
- [ ] **S19 A walk with no fail state but turning back** (beat 9). Today two `go` stages; nothing
  happens if he turns round, and he can walk in armed. Fixed when: a stage (say `walk <mark>
  unarmed`) holds his hands empty (no gun drawn, no weapon in hand), and walking more than ~40 m
  back the way he came ends the scene and restarts it at its first stage;
  `story-09-the-exchange` passes with a step that turns back and checks the restart.
- [ ] **S20 Captivity, the key and getting out as story stages** (beats 9-10). Today `09` ends with
  `item key 1` and `10` teleports him into an unlocked store room with the lads stood as actors.
  Wanted: a scene `start` that is `stealth captive` (door locked, the guards walking `ROUNDS` from
  the scene's cast or the gang's own lads); the `item <name> +1` effect calling `stealth give
  <name>` when the name is one of `stealth::ITEMS`; a verb `getout [vehicle|water]` done when
  `stealth.escape` is set (and back to the store room when caught and beaten). Fixed when:
  `story-10-the-warehouse` plays with guards on their rounds and its `getout` stage is done only
  by the van or the water, and the `escape` scenario still passes.
- [ ] **S21 The police and the gang after him together** (beat 11). `chase` brings Mallone's
  motors only; there is no effect that gives him heat, so `escape` means nothing in a scene that
  starts at none, and the police in `11-the-road-back` are a parked car and a constable. Fixed
  when: an effect `heat <n>` (the tip-off) and a `chase <cars> <mark> police` that keeps both
  after him (the gang cars backing off when the police are close, as `gang.rs` already does)
  make the chase shot of `story-11-the-road-back` show a panda and a gang motor.
- [ ] **S22 Neighbours' doors by standing** (beat 11, `docs/STORY.md` 4 and 6.5). Maureen opens
  whatever he did in act two. Fixed when: a stage can be passed over or changed by standing
  (`if standing estate >= <n>`, as `if <flag>` is now), there are two or three doors on the
  estates that open or stay shut by it, and a scenario plays both ways.
- [ ] **S23 The viaduct as a set piece** (`11-the-viaduct`). Today `fight mallone:big`, the
  street fight: anywhere on the road, Mallone taken out of the scene's hands when it starts (the
  `after` cut cannot put him back on a mark or frame him; it frames Ladjo stood over him), and
  over when he stays down. Wanted: a one-on-one on the viaduct's deck with the town below and the
  moor behind (the staging note in `docs/STORY.md` 8), Mallone's own way of fighting (heavy,
  slow, dangerous up close), no onlookers, a `fight` that hands its men back to the scene when it
  is done, and an ending where he is down and Ladjo chooses to walk (no knock-out count). Fixed
  when: the fight shots of `story-11-the-viaduct` show it on the deck and the `after` cut frames
  Mallone sat on the road on his own.
  Done so far (2026-11-25, fight readability): the fight's camera is a set piece (`backdrop town`:
  low, close, looking east past the nearer man so the town's lights are behind the far one), no
  map and only the two wind bars in a story fight, the deck kept clear from 11-the-road-back on;
  scenario `viaduct-fight`. Still wanted: the one-on-one rules, no onlookers, the men handed back,
  the "he chooses to walk" ending.
- [ ] **S24 Gazette front pages in cut scenes** (`12-the-papers`, and beat 2's page on the wind).
  Today the headlines are `title` cards over the camp. Fixed when: a timeline event (say `paper
  "<headline>" "<standfirst>" <secs>`) shows a Gazette front page in the paper's own masthead and
  type, full frame or turning in, and each of the four headline shots of `story-12-the-papers`
  shows one.
  **12-the-papers done (P50):** the cut event `paper "<headline>" "<standfirst>" <secs>` puts up
  the Gazette's front page (`executor-wasm` `#spaper`: masthead, ears, headline, standfirst,
  halftone picture and columns on newsprint, turning in) beside the shot; each of the four
  headlines shows one. Still to do: beat 2's page on the wind (a prop in the world).
- [x] **S24b The two narrators** (the creative review's bold idea, recommendation 21;
  `12-the-papers`, `core/src/record.rs`). The Gazette writes up the player's own run and Abraham
  answers it before Mallone's epilogue. Done: a run record kept in the core and saved with the
  game (people hurt and killed and by what, police chases, arrests, wrecks, jobs and horse jobs,
  searches; the Green, the fair, the van, the viaduct from the story's flags); four to six front
  pages from templates (`RunRecord::pages`), slanted and often wrong, right where the player did
  harm; an answer for each chosen by what happened (`gazette <n>`, `answer <n>`, twenty DRAFT
  narrator lines). Scenarios `gazette-peaceful` and `gazette-chaotic` shoot every page and answer.
  Still to do: the author records the answers (`voice/scripts/12-the-papers.txt`); Romani readers
  review the pages and answers with the rest of the script (STORY.md rule 6); the Gazette's
  billboards in the world could follow the record too (they follow the story's flags and
  `mayhem` only, `prejudice.rs`).
- [ ] **S25 Heard and not seen** (`08-the-ordeal`). Mallone is only a voice on the phone, but a
  cast member has to stand somewhere, so he is put in his own office at the warehouse. Fixed
  when: `cast <id> voice` (in the scene, no model, no mark) is allowed and `08-the-ordeal` uses
  it; the take still plays (phone-filtered would be better still).
- [ ] **S26 The tent tale, after the story** (`tent-tale.txt`, `story-tent-tale`; DRAFT lines for
  the author, from the old `docs/story/tent-tale-draft.md`). Old Abraham (`narrator`, voice
  `abraham-old`) tells "The Woman and the Devil" by the fire at Raven Gill at dusk, Ladjo sat on
  the ground answering him (L1-L7); it follows on by itself after `12-the-papers`, like a scene
  after the credits. Still to do: the author records the 23 takes (`voice/scripts/tent-tale.txt`)
  and the cut is re-timed to them; decide whether the voice is old Abraham's over the picture
  (his mouth does not move: S25) or the old man's at the fire (`abraham`: the take ids stay);
  make it optional and repeatable, a prompt at the fire once the story is over (errands are
  offered only in the days before the fair today, `director/days.rs`); look at its contact sheet.
