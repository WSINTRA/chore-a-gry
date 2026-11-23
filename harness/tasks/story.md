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
  decide the narrator, the lieutenant's name and the music per scene (`story/music.txt`), record
  `voice/scripts/01-out.txt` .. `04-the-old-man.txt`. Fixed when: no scene of the slice says
  `draft` and status.md shows every take recorded.
- [ ] **S4 The Lav wordbook in `story/words.txt`.** Only the words `docs/STORY.md` names are
  there (source `docs`). Fixed when: every word is checked against the wordbook (`source lav`),
  with its variants, and the rest of the 279 are in.
- [ ] **S5 Places the slice stands in for.** The prison gate (`HMP North Sands`, only on the road
  network; the lattice uses Skelby Power Station) and later the docks warehouse and the hidden
  camp (also only on the network). Fixed when: `needed places` in status.md is empty for the
  town that is the default; then re-check `story-01-out` shots 01-04.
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
  dark cavity (S7e). STORY.md calls Mallone "Skin and Bone", gaunt: kept so, not heavy-set. Fixed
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
- [ ] **S10 Beat 7 "The approach"** (`07-the-approach.txt`, `story-07-the-approach`): the long
  drive over Skelby Moor and reading patrin. Needs: patrin props and their reading, the hidden
  camp (`Raven Gill` on the network only).
- [ ] **S11 Beat 8 "The ordeal"** (`08-the-ordeal.txt`, `story-08-the-ordeal`): the search, the
  phone box, Mallone as a voice. Needs: a phone box place, a cut scene shot through glass, night
  (`time 22`).
- [ ] **S12 Beat 9 "The exchange"** (`09-the-exchange.txt`, `story-09-the-exchange`): the walk
  into the warehouse. The place is built (G15: `place docks "Mallone's Warehouse"`, `place
  "The Staithe"`; scenarios `docks`, `warehouse`). Still needs: the scene file (waiting on the
  author: what Sophi leaves him), Mallone's model, a stage that fails only on turning back, the
  director's `item` effect wired to `stealth give` (the store room's door opens with whatever the
  scene gives him: `stealth::ITEMS`).
- [ ] **S13 Beat 10 "The warehouse"** (`10-the-warehouse.txt`, `story-10-the-warehouse`): the
  escape. The systems are built (G15, scenarios `stealth`, `escape`). Still needs: the scene file,
  a story stage verb for "get out" (done when `escape` is set; the captivity start as the
  stage's `start`), the alarm feeding beat 11's chase.
- [ ] **S14 Beat 11 "The road back"** (`11-the-road-back.txt`, `story-11-the-road-back`): the chase
  through the estates, neighbours' doors by standing, the viaduct fight, the epilogue over a
  Gazette front page. Needs: doors that open by standing, the fight, the viaduct as a stage.
- [ ] **S15 Beat 12 "Home"** (`12-home.txt`, `story-12-home`): the moor road at first light, the
  HUD all in Romanes, free roam from the camp. Needs: every HUD word with a Romanes entry.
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
