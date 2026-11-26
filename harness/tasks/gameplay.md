# Gameplay (jobs and progression; `core/src/jobs.rs`)

What exists. Work is taken at boards: the wagon on the green (gold square on the map) and a
noticeboard on about one block in eight (blue squares); stand at one and press 1-4. A job is a list
of stages, each a set of targets done in any order (on foot, pulled up in a vehicle, driven through,
or "get in this vehicle"), with an optional clock, an optional condition bar (load, patience, stock,
bodywork) that knocks and police wear down, a stake, pay and reputation. Destinations come from the
generated map by rule, so it works anywhere. Eight kinds: chippy run (on foot, any order, paid per
door), scrap round (van, lots off pavements, weigh in), giving a lift (patience), hay for the cob
(farm gate, carry bales, feed the horse), hot load (tarmac against the clock), car boot run (your
own stake, sell elsewhere), over the tops (timed gates on the moor lanes), chore it back (find a
dumped motor in a search area and return it unmarked). Reputation has five tiers that unlock kinds
and raise pay; money buys a van (no hire cut), heavy springs, a 4x4, an engine tune, repairs and
having your motors brought back. Police heat stops hand-overs and hiring, drains a passenger's
patience and shakes scrap off the van; death or arrest loses the job and any stake. Progress is
saved in localStorage; the title screen has a reset.

- [x] **G1 Job framework, eight kinds, boards, progression, save.** Scenarios `job-chippy`,
  `job-scrap`, `job-lift`, `job-hay`, `job-tarmac` (driven by keys), `job-boot`, `job-moor` (driven
  by keys), `job-fetch`, `job-progress` (fail, yard, tiers, reload) all pass; 17 unit tests in `jobs.rs`.
- [x] **G2 Someone's chored the gry.** `JobKind::Gry`, built on Fetch: the cob is gone from its
  tether on the green (`Sim::gry_chored`), he and a trap are somewhere in a search area, and he has
  to be driven home to the kerb by the wagon with his nerves intact (knocks and police fray them).
  Offered at the wagon every third job in place of the moor run; `job start gry`. The trap also
  counts as a vehicle for every job that needs one, and a scrap round can be worked off the back
  of it (not tarmac). Scenario `job-gry` (`empty-tether`, `found-him`, `back-on-his-tether`).
  Still wanted: riding or leading the cob without the trap, the police taking an interest in a
  horse on a main road, returning a "borrowed" cob before the fair, a trap taxi fare, and keeping
  the trap as something you own (it is put away when the job ends).
- [x] **G3 Job things are real** Scrap lots are fridges,
  washers and cookers on the pavement and are roped on the van's roof rack as they are collected
  (or behind the seat of a trap), and the one that falls off in a chase is the last one loaded;
  hay bales lie on the verge, are carried in his arms and stacked on the motor's roof; the
  car-boot pitch is the stall; noticeboards are the board model with a small marker over the
  roof; the lift passenger is one of the townspeople who waits, walks round to the nearside front
  door, opens it, gets in and sits, and is stood on the kerb when the job ends (`jobs.rs`
  `Rider`, `rider_tick`). `job-scrap`, `job-hay`, `job-lift`, `job-boot`. Still wrong: loads go
  on the roof because the vans' rear doors do not open; the passenger walks a straight line to
  the car's corner and through anything in the way, and does not walk away afterwards (they
  appear on the kerb); nothing is shown for the stock of a car-boot run or for tarmac.
  - [x] Lots hung in the air beside a roof (a fridge on its back stuck out over the road from a
    4x4): they were placed by fixed numbers, not the vehicle. `render::sync_load` now packs them
    on each vehicle's own deck (the van's rack, the flat of a car's roof measured from its
    model, the bed behind a trap's seat): side by side, row behind row, then stacked, three
    layers at most; on a roof they lie on their backs, turned about their own middles; behind a
    trap the washers and cookers stand (test `loads_fit_their_vehicle`, scenario `roof-loads`).
  Original note: `job-scrap` (`first-lot`), `job-hay` (`bale`), `job-boot`
  (`at-the-pitch`): scrap is a white news box or a bin, bales are only a floating marker, the market
  pitch is one umbrella, boards are a blue news box with a diamond over it, nobody visibly gets in
  for a lift. Fixed when: fridges, washers, bales, a board/phone box and a stall are their own props,
  a load shows in the van, and the passenger is a person who walks to the car.
- [x] **G4 Destination beacon** Every target has the beacon
  model glowing amber and turning, a broken ring on the ground the size of the place to stop in
  (it follows the slope), a thin bright pole 16 m high and, on WebGPU, a soft additive column of
  light 46 m high (`render.rs` `build_marker`, `Mat::Beam`). `job-boot` (`at-the-pitch`),
  `job-hay` (`at-the-gate`). Still wrong: the WebGL client has no column (its materials do not
  blend), only the pole; the column is the same by day and night; no route on the minimap (G5).
  Original note: Every job shot: the target is a small glowing diamond
  (a reused pickup) plus a HUD marker. Fixed when: a tall soft light column or ground ring marks the
  target and can be seen down a street, and the stop zone is drawn on the road.
- [ ] **G5 Driving to a job is flat.** `job-tarmac` (`on-the-way`): the scripted van that keeps its
  foot down rams traffic, gets heat and is arrested, which is right, but there is no route line on
  the map, traffic does not react to you, and nothing is said on the way. Fixed when: the minimap
  draws a road route to the target and there is light chatter (passenger lines, the load cooling).
- [ ] **G6 Balance by play.** Pay, clocks and prices were set by arithmetic and one driven run each
  (`jobs_overview` prints them). The moor clock (about 50 s for 640 m with three corners) and chippy
  clock on foot have not been played by a person. Fixed when: someone plays each kind twice and the
  numbers are adjusted; add a par/gold time on the moor run and keep the best in the save.
- [ ] **G7 More to spend on and a reason to go home.** Only four purchases. Ideas that fit: paint and
  brass for the wagon, a second cob, a trap, a pitch at the horse fair, feeding the cob as a daily
  need that boosts pay. Fixed when: there is always something to save for past the 4x4.
  Done in part (2026-11-25, "Till the fair"): the wagon's yard sells no motors now, only Ladjo's
  dream (`jobs.rs` `KIT_*`, `kit` in the save and snapshot): feed £20 (the cob's wind lasts
  longer), harness £90 (it comes back quicker), a better trap wheel £60 (mends the trap; knocked,
  it does not go lame), paint and brass for the varder £240 (a flag only: the wagon is baked into
  the town), a second cob £900 (last, on a tether beside his own, put there out of sight). Still
  to do: the varder's paint seen, a pitch at the horse fair, feeding as a daily need.
- [ ] **G8 Givers are names only.** Each board invents a neighbour's name per job. Fixed when: a few
  recurring people stand at their boards, remember jobs done for them and offer follow-ons.
  Done in part (2026-11-25): four regulars (`jobs.rs` `REGULARS`): Maureen at the wagon's board,
  Auld Tommy, Mrs Akhtar and Geordie Bill sharing the town's; the board's title and its jobs carry
  their name, and each greets him once a day with a DRAFT line (`story/scenes/days-neighbours.txt`,
  a `barks` scene, voiced through the pipeline). Still to do: stood at their boards, remembering
  jobs done, follow-ons.
- [ ] **G9 The first minute.** A toast points at the wagon after six seconds; the starter car is a
  block south of the green. Fixed when: a new game starts at the wagon with the list open and the
  first job explained in one line.
- [x] **G10 Board placement is by hash.** In the planned town work is posted at named places:
  the Post Office, the four pubs, the chippy, the market place, the estate shops, Hartwell's
  yard, the bus station, the amusements and the fair field (eleven boards and the wagon;
  `jobs::board_at`, `plan::Kind::has_board`). Jobs name places too: scrap is weighed in at
  Hartwell's Yard, car-boot stock goes to Skelby Market Place or Fair Field, two lifts in three
  go to a landmark, hay comes from a named farm. Outside the plan boards are still hashed.
  Still thin: Langrigg Estate, Howe Bank and the works have one board or none within 300 m.
- [x] **G11 Work that belongs to a place.** Three kinds tied to landmarks (`jobs.rs`; unit test
  `the_jobs_at_places_are_at_their_places`, and all three in `the_other_kinds_play_through`):
  **Market day** (`stall`, first offer at the market's board): a pitch by the market cross to
  get behind, three to five sales against one clock (stand to the stall for three seconds; each
  pays on the spot, more the more clock is left), a box fetched from the van between sales;
  `job-stall`. **Match day** (`match`, first offer at every pub, second at the bus station): the
  Lift job with a kick-off to make at Beck Lane; `job-match`. **To the fair** (`fair`, at the
  Fair Field's board, from tier 1): a cob and trap got up on at Cob Close and driven to the
  Fair Field with his nerves intact, where the dealer takes him; `job-fair`. Still thin: nobody
  walks up to the stall to be served (the browsers of `crowd.rs` are not customers), the match
  fare is one man not a carload, the fair has no haggling, and the moor run (`job-moor`) now
  takes whatever lanes are left on the moor, a gate every second junction, so its gates can be
  round a corner from each other: the clock has not been re-tuned by play (G6).

- [x] **G12 Bare-knuckle boxing** (`core/src/boxing.rs`, `fight.rs`; `docs/STORY.md` 6.7). Fists
  are the default (a gun only once found: an ammo pickup, or `weapon`); left button jab, Shift+left
  hook, right button cross, Shift+right body shot, Space a guard, C a slip (with A/D) or a duck, V
  a shove, Q squares up (the fight camera holds both men; anyone coming for him squares him up by
  himself). Stamina, a guard that wears down and breaks, daze that puts a man down into the
  ragdoll and has him get up (a fair-fight man as often as his style allows, a street brawler
  stays down), hits shown by side and to the body, counters. Styles: brawler, boxer, big lad,
  coward (runs when hit or when a mate goes down); they read a held guard and slips and tire.
  Several take turns and circle; onlookers come; after a while somebody rings the police and the
  lads walk off. Fair fights at the Fair Field and behind every pub (F at the ring): a bill of
  four, referee, count of ten, purse and name. Fists never kill (unit test). Scenarios `boxing`,
  `fair-fight`. Still wanted: a real hit-reaction animation set (today a lean of the chest and
  the head), feet that step with the punches, men in the bill with faces of their own, the purse
  scaled by standing, sound beyond the thud.
- [x] **G13 Mallone's organisation** (`core/src/gang.rs`; 6.6). Turf from the network (Beckfoot
  Works, the Staithe and Fish Quay, Howe Bank Estate, Carr Lane Estate), shown red on the map once
  a lookout has rung ahead; a threat of five of its own (red marks under the heat) that wears off
  quickly off his ground and slowly on it unseen; lads on foot, a lieutenant at level 3 (names are
  placeholders: open question 3), motors that follow on the road graph and box a car in without
  ramming and let the lads out; they back off off his ground and when the police come. His fronts,
  the skip hire and the boxing club, have boards. `gang threat`. Scenario `gang`. Still wanted:
  the lieutenants as people in the story, the boxing club as a venue with its own bill, the
  lookouts' phone as a prop, the threat spilling into what the estate's doors do (S14).
- [x] **G15 The docks, Mallone's warehouse and stealth** (`core/src/docks.rs`, `stealth.rs`,
  `town/docks.rs`, `render/stealthgfx.rs`; `docs/STORY.md` 6.8, beats 9-10). The staithe redrawn
  in `network.txt` (Dock Road moved north, a `Staithe Road` lane down to the quay through the
  dock gate, the basin's edge a straight quay), `place docks "Mallone's Warehouse"` and `place
  "The Staithe"`. The warehouse with a walkable interior: brick-and-sheet shell with roof-lights,
  two bays, side and fire doors, pallet racking with the product, low pallets for cover, a
  block-built store room and office, strip lights (`gfx::LightKind::Strip`), the camera kept
  under the roof (`docks::ceiling`), the sky's fill and the sun taken down indoors on both clients
  (`gfx::Scene::indoor`). Outside: quay coping with bollards and ladders, two cranes,
  containers, drums, the kennel, a watchman's cabin, sodium lamps, chain-link fence and gate.
  Stealth: sight cones by light, crouch and running; a meter per guard (patrol, suspicious,
  investigating, alert, searching); noises with radii, less through walls; C crouches (when his
  hands are down), T throws a bolt; F lets the dogs out, sets the heap alight (lighter from the
  office), pulls a pallet off a rack, puts the lights out at the fuse; caught unarmed it is a
  fight (beaten, he is put back); two on him at once raise the alarm (Mallone's threat to 5,
  his motors once he is off the docks); the captivity start with a pluggable way out
  (`stealth give key|knife|word`), out by the van or by swimming (deep water: `moves.swim`,
  ladders up the quay). HUD marks per guard, a light gauge. Scenarios `docks`, `warehouse`,
  `stealth`, `escape`; unit tests in `docks.rs` and `stealth.rs`.
- [ ] **G16 Stealth, what the first version leaves out** (scenarios `stealth`, `escape`,
  `warehouse`): guards have no animation of their own for looking round, searching or calling
  out (they stand and turn), no barks or radio chatter, and no look of their own (Mallone's lads'
  townspeople models); the dogs are the coursing hound and only chase and bark (no bite, no
  holding him); the thrown bolt is not drawn in the air; the heap burns forever the same and puts
  nothing out; a swimmer is the walk cycle low in the water (no stroke) and only the quay's three
  ladders and the shelving banks let him out; no boat; the van at the bays is the only vehicle
  set up for the way out; the WebGL client lights the inside by its one morning (no strip lights,
  no night); the outside sodium lamps are damped indoors rather than shadowed, so a lamp near a
  wall still glows a little through it on WebGPU (`escape` shot 01); the guards' hearing through
  walls is a single ray at head height. Fixed when each has its own shot in those scenarios.
- [x] **G14 Prejudice, first version** (`core/src/prejudice.rs`; 6.5): a stop and search by the
  next panda in sight of him every few minutes (stand for it: twenty minutes gone, a gun found and
  taken with fifty pounds; walk off: failing to stop); the shopkeepers of the estates' shops and
  the supermarket come to the door and refuse him, watch him to the door, or serve him like
  anybody by his standing (honest work and the estate up, hurting people down); everything he
  does counts half as much again with the police (said on the HUD); the Gazette's billboards
  carry a headline that follows the story and gets it wrong. Unit tests in `prejudice.rs`. Still
  wanted: a scenario of its own (`prej search`, `prej shop`, `prej board`), docked pay and boards
  that will not hire him (S16), being moved on from a verge, the phone-in radio.
