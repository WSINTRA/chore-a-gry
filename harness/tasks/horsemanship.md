# Horsemanship: trotting matches, dealing at the fair, keeping the cob

The author (2026-12-05, choosing from a proposal): "Build around the horse. The cob, the trap, the
horse fair and the coursing are what no other game in the genre has." Three strands: **trotting
matches** on the new country lanes, **dealing** at the fair (the dealer reads your bluff, a slap of
hands seals it), and **keeping the cob** so that riding him well is earned. Nothing is built yet:
the questions come first, as they did for fights (`fight.md`). Tasks continue the horse ids
(H1–H5 are in `horses.md`): H6–H18.

## Questions for the author

Each has a recommendation; nothing that depends on one starts until it is answered.

1. **Races: story or free play?** *Recommend free play only.* A match is offered at the fair, on
   The Green, or by a driver met on a lane, after scene 06 (he has his trap back). No scene
   needs one and none changes. If you later want a race in the story, it is a scene you write.
2. **Betting with money?** *Recommend a stake, not a book.* Two drivers put up the same sum, a
   third man holds it, the winner takes both (real practice: the debate below records spectators
   betting too). Stakes small and capped by his tier (never more than a day's work, £10–£60), no
   odds screen, no side-bets menu. Losing costs the stake and nothing else. Or no money at all:
   the match for the name of it, the reward standing on the estate.
3. **The police and road racing.** Whether it is even illegal is muddy (a trotting man calls it
   illegal; the MP leading a 2025 debate said racing horses on the highway is not, and police
   reach for catch-all powers instead). *Recommend: the satire is in that.* A panda that comes on a race does not
   chase horses at 20 mph: it sits behind them with its blue light going, and the constable
   books him for "furious driving" under an 1835 Act, the other driver (a gorjer farmer) waved on.
   Heat 1, through the prejudice weighing already there (half as much again for him), no chase,
   no arrest unless he drives into the car. Races start where no panda is in sight. Do you want
   the police in races at all, and is the farmer waved on too pointed?
4. **Haggling: a minigame, and how hard?** *Recommend a short minigame (a minute or so), easy to
   finish and hard to do well:* the player can always buy at the asking price by striking the
   first hand; a good price needs looking the horse over first and knowing when to walk away.
   The dealer reads only what the player did (how long he looked, whether he found the fault,
   how fast he raised his bid, whether he walked away before), never dice he cannot see.
5. **Can care be neglected, and what then?** *Recommend: it can slip, but he never suffers on
   screen.* Missed days take the cob from "kushti" to "dull" (coat flat, slower to get his wind
   back, a little less canter) and stop there: never thin, lame from neglect, ill or dead. After
   two missed days Maureen sees to him (hay and water, no line unless you write one) and the
   floor holds. The tethered horse left untended is the newspaper picture the story answers
   (`docs/STORY.md` rule 3; the RSPCA's tethering page is the trope), so the game never draws
   it, for his cob or anyone else's. Do you want even the "dull" state, or care to add only?
6. **Can the cob be lost or sold?** *Recommend never for good.* "Someone's chored the gry" (the
   Gry job) stays a fetch-him-back. His own cob cannot be sold or staked; other horses he buys
   (the second cob, stock off the fair) can be sold on. Losing him to a race or a deal would make
   the horse a chip, which is the opposite of the ask.
7. **A HUD for his condition?** *Recommend no new bar.* A small card when he stands at the tether
   or gets up on the trap: three words (fed, feet, fit; Romanes where known, `docs/STORY.md`
   section 5), gone in four seconds; the wind bar stays as it is. The cob's coat, head carriage
   and ears show the rest in the world.
8. **How much does this touch the story?** *Recommend as for fights: the story stays the same.*
   No new scene, no change to who wins the mare in 06 or why; no new dialogue unless you ask;
   barks (the dealer's "she's worth every penny", a farmer's "you're on") as DRAFT lines in a
   `barks` scene for you to rewrite and record, or none.
9. **The trap or a sulky for races?** Real trotting uses a light two-wheeled sulky. *Recommend
   the trap for now* (it is his, it is drawn and driven); a sulky (H18) only if you want races to
   look the part.
10. **Who deals and who races.** Most trotting men in Wales are farmers and tradesmen, a quarter
    Travellers (the interview below). *Recommend mixed fields of both,* and dealers at the fair
    likewise, with no trickery mechanic at all (no doctored teeth, no ginger, no sleight): a horse
    may have a fault the dealer does not mention, gorjer or Romani alike, and the player finds it
    or not. The "crafty gypsy horse-coper" is a stereotype the game must not play. Agreed?
11. **Words.** Dealing, shoeing, grooming and racing want Romanes words (the luck money, the
    farrier, a brush, to trot, to deal). *Recommend we take only what is in the Lav wordbook,
    then kratylos, and ask you for each before it is used* (rule 5).
12. **Does the cob have a name?** None of the scenes give one. *Recommend you name him, or leave
    him "the cob" / "the gry".*
13. **Fair days in free play.** The fair is Friday in the story's week. *Recommend the Fair Field
    holds a fair one day in seven of the game's calendar after the story's fair,* dealers and the
    flash lane busy that day, quiet otherwise (scenery as now).

## Rules for every task here

- **Respect first.** Horse culture is shown as a skill and a way of life: dealing is judgement
  and nerve, racing is horsemanship, care is knowledge handed down (the Puro's lessons, section 4
  beat 4). Never crime, never neglect, never trickery as a Romani trait (`docs/STORY.md` rules 1
  and 3). The whip is not a speed button; a pushed horse blows and is pulled up; a race on tarmac
  costs his legs a day's rest (true: hard roads strain joints and tendons). The horse is never
  hurt or killed by anything here.
- **Guardrails for feel** (after the "Mr Soft" run): a baseline first (`trap`, `moor-ride`,
  `ride-on`, `job-fair` and animq `vehicles`, numbers in the commit); one behaviour a task;
  each feel change behind a `compare.rs` rule (`rule <name> 0`, `?<name>=0`); at the middle of
  the care scale the trap drives exactly as today (`WIND`, the trot, the bolt: do no harm).
- **Where the code goes.** Each strand a feature of its own (`core/src/cob.rs` and `cob/`,
  `core/src/trotting.rs` and `trotting/`, `core/src/dealing.rs` and `dealing/`), state in
  `sim::Parts` read with `of`, saved by a `KEPT` line, wired by one line in each list. Nothing new
  on `Sim`. The trap reads how the cob is through a plain struct the simulation defines beside
  `cars.rs` (`TrapFeel`, default = today's numbers) that the cob feature fills each step: the
  simulation never names the feature. NPC traps are untouched.
- No new scene, line or character without the author (question 8). New snapshot fields name
  their channel (`app/tests/told.rs`); re-blesses explained in the commit.

## What exists now

- **The trap** (H1, `core/src/sim/cars.rs`): W trots 20 km/h, Shift canters while the wind lasts
  (rule `wind`: 11.2 m/s for 20 s, back in 10; fed 29 s, harness 6.25 s), Space a walk, bangs make
  him bolt (`bolt`). The HUD's breath bar is his wind. NPC traps on the lanes; cars queue behind
  and never overtake (H1's "still wrong").
- **Horses in the world** (H2, `core/src/animals.rs`): tethered cobs on greens and verges, loose
  ones in pastures, thirteen coats with markings (`map/src/coats.rs`); his own cob on the tether
  north of the camp; `settle_cob`, the mare (`HorseCue`).
- **Coursing** (H4): dog and hare on a quarter of the pastures; the hare always gets away.
- **The fair**: the Fair Field (`map/src/town/places/fair.rs`: bow-tops, a tether line of every
  coat, traps, stalls, a tea tent), scenery every day. Scene `06-the-horse-fair` wins back the
  mare by a fair fight; the week before it is "Till the fair" (`story/director/days.rs`).
- **Jobs** (`core/src/jobs/catalog.rs`): Hay (bales for the cob), Gry (find the chored cob and
  bring him home), Fair (drive a man's cob to the Fair Field and show him, "Cob's nerves" falling
  with rough driving), Moor (a timed run over the lanes). The yard (G7, `KIT_*`): feed £20 (wind
  lasts longer), harness £90 (wind back quicker), a wheel, varder paint, a second cob £900.
- **Care**: the morning chores errand (`story/scenes/days-chores.txt`: fire, water, hay to the
  tether), in the story's week only. No hunger, feet, grooming or fitness exist.
- **Money and the record**: `cash` (`sim::Known::him`), standing per place (`prejudice.rs`), the
  run record (`record.rs`) that the Gazette writes up. Heat counts half again for him.
- **Lanes**: the country lanes pass (`visual/country-lanes.md`): walled, hedged and open lanes,
  5.6 m of tarmac; the moor road and Raven Gill Lane (`moor-ride.md`).
- `trailer.rs` is the farm trailer (tractor-towed), not a horse thing; the horsebox (09) is.

## Research, in short

**Trotting.** Harness racing is old in Britain and Wales; the first recognised races (1700s) were
time trials over a mile; road racing grew in the 1800s (tradesmen racing home from chapel on
Sundays). Today it is on five cinder tracks and many grass fields, from Easter Monday at
Llangadog (since 1884) to September; stewards inspect horses before and after; Travellers are
about a quarter of those racing, farmers and tradesmen most of the rest (Travellers' Times,
Evans). The gait is the rule: a trotter that breaks into a canter or gallop must be pulled back
and loses ground or is put out (Britannica, harness racing). Unlicensed "flapping" meetings exist
beside the licensed ones. **On the road:** races on dual carriageways today (A46 2017, the A413
and A40 in Thames Valley: 639 incidents 2020–24), support vehicles side by side making a rolling
roadblock behind, spectators betting on the result; the MP leading the 2025 debate said racing
horses on the highway is not itself illegal and there is no licence, while the trotting man says road racing is illegal; police
use dispersal notices, and Buckinghamshire made a protection order (May 2026). The motor-racing
offence (Road Traffic Act 1988 s.12) is for motor vehicles only; the old catch-alls are "furious
driving" (Highway Act 1835, Offences Against the Person Act 1861 s.35, "wanton or furious driving
or racing", still in force in the 1990s). Not found: anything specific to the North East in the
1990s; how matches are made and stakes held (the third man holding the money is folk practice,
unverified for racing); races at first light (often said, not sourced).

**Fairs and dealing.** Appleby (Cumbria, June; the 18th century or older; never chartered) and
Stow (May and October) are the great ones. At Appleby horses are washed in the Eden and run up
and down the "flashing lane" (Long Marton Road), "the shop window and testing run for the horse
dealers": buyers watch for soundness (a bad knee, a short step) more than speed, cobs are judged
for looks and temperament, "that's when the dealing starts". Deals are struck in the street. The
seller asks more than he expects, the buyer bids less than the horse is worth and holds out his
hand; each bid is a slap of hands; a third man may hold both men's hands and "split the
difference"; the deal is sealed by striking hands, and the seller gives back **luck money** (a
pound for a horse in Irish records; a halter often goes with the animal). Reading a horse: the
teeth for age and wear, legs for heat and lumps, feet, the eye, breathing at work, the trot up on
a hard surface for lameness; a vet's look is the buyer's safeguard.

**Keeping a cob.** Clean water all the time (a bucket is kicked over, so a tethered horse is
checked often), grazing moved to fresh ground regularly, shelter from sun and weather, exercise
off the tether each day; hooves trimmed or shod every four to eight weeks; teeth and worming by
the vet; grooming checks the skin and feet. A study in South Wales found long-line tethered horses
had more hoof cracks and lameness than free-ranging ones where water and moves were missed: the
risk is in neglect, not in the tether itself (Defra's code allows tethering done well). A fit,
well-kept horse holds a pace longer and recovers sooner; one short of work or feed tires early
and is duller to the hand.

Sources: [Travellers' Times, "Appleby – The Flash"](https://www.travellerstimes.org.uk/features/appleby-flash);
[Travellers' Times, Richy-Boy Evans on competitive trotting](https://www.travellerstimes.org.uk/features/richy-boy-evans-competitive-trotting-interview-chris-smith);
[Appleby Horse Fair (Wikipedia)](https://en.wikipedia.org/wiki/Appleby_Horse_Fair);
[Britannica, harness racing](https://www.britannica.com/sports/harness-racing);
[Westminster Hall, "Pony and Trap Racing: Regulation", 2 Sept 2025](https://parallelparliament.co.uk/debate/2025-09-02/commons/westminster-hall/pony-and-trap-racing-regulation);
[Thames Valley PCC on pony and trap racing](https://www.thamesvalley-pcc.gov.uk/news/tackling-disruption-linked-to-pony-and-trap-racing/);
[Horse & Hound, suspected road race](https://www.horseandhound.co.uk/news/horrific-video-shows-horse-cartwheel-central-reservation-suspected-illegal-road-race-704490);
[Road Traffic Act 1988 s.12](https://www.legislation.gov.uk/ukpga/1988/52/section/12);
[Offences Against the Person Act 1861 s.35](https://www.legislation.gov.uk/ukpga/Vict/24-25/100/section/35);
[Highway Act 1835](https://en.wikipedia.org/wiki/Highway_Act_1835);
[Julian Andrews, Appleby Horse Fair (the third man and the slapped hands)](https://julianandrews.myportfolio.com/appleby-horse-fair);
[Dúchas schools' folklore (luck money, a halter with the horse)](https://www.duchas.ie/en/cbes/4921998/4916718);
[Peak District Online, luck money](https://www.peakdistrictonline.co.uk/luck-money/);
[Defra, code of practice for horses](https://assets.publishing.service.gov.uk/media/5ad4b5f5e5274a76c13dfb33/horses-welfare-codes-of-practice-april2018.pdf);
[RSPCA, tethering](https://www.rspca.org.uk/adviceandwelfare/pets/horses/health/tethering);
[Scottish code of practice for equidae](https://www.gov.scot/publications/code-practice-welfare-equidae/);
[Animal Welfare, tethered and free-ranging horses in South Wales](https://www.cambridge.org/core/journals/animal-welfare/article/welfare-of-longline-tethered-and-freeranging-horses-kept-on-public-grazing-land-in-south-wales/8620D2F0636A04564D8EFE42FE3D8AE1);
[UConn Extension, selecting a horse](https://extension.uconn.edu/publication/questions-selecting-a-horse).
To check with Romani readers before release (rule 6): the slap and the luck money as Romani
practice (the sources are Irish and English rural folklore and one photographer's note), and the
words.

## The tasks

Sizes are agent-hours. **(taste)** marks a task the author must choose by playing; its rule starts
off until he has. Blocked tasks name the question.

### Keeping the cob

- [x] **H6 The cob's keep: state, the daily round, a save.** Done 2026-12-05 (`harness/docs/cob.md`): saved as `cb=` to 0.0001; two missed days end fed and water at 0.3 exactly, the rest above; told goldens moved only by `feature_cob` and the save (which now carries `cb=`). `core/src/cob.rs` (feature), `cob/keep.rs`:
  `Keep { fed, water, grass, groomed, feet_days, fit, trust }` (0..1 each but days), stepped by
  the game's clock (`daytime.rs`), kept with the world (`sim::Parts`, `of`/`mine`), saved
  (`KEPT` `cob=`). Things to do at the tether, each a held F with a short pose (reuse
  `carrying.rs` and the chores' fetch/deliver): water from the butt, hay from behind the varder,
  move his peg to fresh grass, brush him over, pick out his feet. The morning chores (days-chores)
  fill fed and water as they do now. Falls slowly a day; with question 5's floor. No effect on
  driving yet. Harness command `cob <field> <v>`, snapshot `cob_*`. Scenario `cob-keep` (a day of
  each task, then two missed days). Done when: every action moves its field and is shown in the
  snapshot; a save and load keep it to the hundredth; two missed days end at the floor and not
  below; the told goldens move only by the new fields. Must not change: the chores scene's stages
  and words; the Gry and Hay jobs. Size 6. Blocked on 5.
- [x] **H7 What care earns. (taste)** Done 2026-12-05, rule `keep`: moor ride with Shift held, middle 364 s, floor 390 s, top 348 s (not 330-345: by then the bends, not his wind, hold him to a trot; the test holds 330-350); a trusting cob bolts 1.5 s against 3.0; NPC traps unchanged (a test). `cob/feel.rs` fills `TrapFeel` (a struct beside
  `cars.rs`: `lasts`, `back`, `trot`, `startle`) from the keep: the middle of the scale (fed,
  watered, shod, groomed, `fit` 0.5) gives today's `WIND` exactly; `fit` rises with regular work
  (a day's driving at a trot, a rest day after a race) to +25% canter time and +20% quicker back,
  and a well-trusted cob bolts for half as long at a bang; the floor gives at most −25% and −20%.
  The trot stays 20 km/h at every level. Folds in `KIT_FEED`/`KIT_HARNESS` as they are (they
  multiply). Rule `keep` (off: `TrapFeel::default()`, today's trap). Scenario `trap`
  (`trot-side*`, `canter-side*`), `moor-ride` (Shift held the whole way). Done when: at the
  middle, the moor ride with Shift held is 364 s ±3 (MR4's number); at the top 330–345 s; at the
  floor 380–400 s; `bolt` at full trust half the seconds; NPC traps' numbers unchanged (a test).
  Must not change: walk and trot speeds; the trap's turning, knocks and shed wheel. Size 4.
- [~] **H8 How he looks when kept.** Part done 2026-12-05, rule `kept`: head's line floor -4.1 deg, top 2.7 (6.8 deg); ears forward; a nicker once a day on walking up. Not done: the coat's gloss (`webgpu/` per-horse roughness) and the turn of the head (`animals.rs`, left to the lanes work). The cob's carriage and coat from the keep: head higher and
  ears forward when trusted (`beasts.rs` `animate_horse`, a pose input), a nicker and a turn of
  the head when Ladjo walks up after his morning (sound in `main.js`), a gloss on the coat by
  `groomed` (`webgpu/` `mats.rs`: roughness only, a per-horse value through the scene). Rule
  `kept` (off: as now). Scenario `cob-keep` (`tether-close*` at top and floor). Done when: the
  head's pitch differs by 6–12° between floor and top, the gloss reads at 5 m in the shots, and
  no other horse changes. Must not change: the gaits. Size 4. After H6.
- [ ] **H9 The farrier and the vet.** A farrier's van comes to The Green when called (the phone
  box or the board) and shoes him cold in about a minute of the game's time on the verge (a
  stand, a rasp, the hoof between his knees; `feet_days` back to 0; £35). Past six weeks of game
  days a shoe works loose: a clink in the hooves sound and `feet` lower in `TrapFeel` (never lame).
  The vet's visit (teeth and a once-over, £20) lifts `fit`'s cap for a season. New people (a
  farrier, a vet) are characters: their look and any lines are the author's (question 8). Files
  `cob/farrier.rs`, a pose in `render/people.rs`, one `Cue`-free bring via `sim::Mine`. Scenario
  `farrier`. Done when: the visit plays through in 50–80 s without the cob or the man passing
  through each other (`intersect_max_cm` ≤ 2), and the clink starts on the right day. Size 6.
  Blocked on 5 and 8.
- [x] **H10 Condition card.** Done 2026-12-05: the `cob` panel, `#cobcard`; once per approach (5 m in, 10 m out), never with a scene or job on; Romanes only by the HUD's swaps (gry, pani). Question 7's card: on reaching the tether or getting up, three
  words for 4 s (`app.rs` HUD, strings in the two-language table). Scenario `cob-keep`. Done when:
  shown once per approach, never while a job's or story's text is up, in Romanes for words he
  knows. Size 2. Blocked on 7.

### Trotting matches

- [x] **H11 The trot that can break. (taste)** Done 2026-12-05, rule `trot` (`harness/docs/trot.md`): flat out breaks at 13.2 s (top 15.9, floor 10.6); feathered 28.5 km/h for 60 s with no break. Until H12 a match is the harness's `trot practice on`. For a match only: Shift lengthens the trot (up to
  30 km/h, from 20) instead of cantering; held past what his wind and fitness allow, his stride
  shortens (a drawn tell: head up, hooves out of time; a sound), and after a second's warning he
  breaks into a canter: a fault, and he must be pulled back to a trot with Space before he counts
  again (the real rule). Outside a match the trap is as now. `trotting/gait.rs` (a function of
  the cob's `TrapFeel`, the push and dt), read by `cars.rs` through `TrapFeel`. Rule `trot`.
  Scenario `trotting` (`lengthen-hold`, `lengthen-feather`). Done when: held flat out, a cob at
  the middle breaks at 8–15 s; feathered (Shift on and off on the tell), a player holds 26–30 km/h
  for 60 s without a break; the trot's legs keep their timing at 30 km/h (animq `vehicles` foot
  slide no worse than now). Must not change: the trap out of a match. Size 6.
- [x] **H12 A match on a lane.** Done 2026-12-05, rule `match` (`harness/docs/trot.md`,
  `trotting/game.rs`, `course.rs`, `rival.rs`; tests `trotting::match_tests`; scenario
  `trot-match`). Courses `raven-gill` (809 m) and `keld-lane` (963 m). A feathered match takes
  125 s a km on an empty road (both courses), 121 s for Keld Lane in the scenario; over 40 seeds
  with the town's traffic the feathering bot beats a steady man 24 times (60%), the flat-out bot
  1 (2%); no vehicle into a trap of the match in any of the 80. `Event::Matched` to the record
  (`tm`, `tw`; `bk` for bookings). NPC traps out of a match are as they were (`clear_of_match`
  only answers while a match holds traps). Not done: a match "out to a mark and back"
  (courses are point to point), and a match offered by a named driver at the fair (a man on the
  Fair Field or The Green says where he will wait). Offered by a driver at the fair,
  on The Green or pulled up on a lane (question 1). A course of 0.8–2 km on the country lanes,
  out to a mark (a milestone, a gate, a wayside thing from MR6) and back, or point to point;
  a man drops a cap to start; the first trap home trotting wins; a break that gains ground puts
  him out. Rivals in `trotting/rival.rs`: a cob from the coat table, a style (steady, a
  front-runner who breaks late, a finisher), driven by the same gait rules as his; three kinds of
  men (question 10). Traffic: cars caught behind wait (as now), any oncoming slows to the verge;
  never a collision (a test). Scenario `trotting` (`match-raven-gill`, `match-keld-lane`). Done
  when: a 1 km match lasts 120–170 s; a bot that feathers well beats a middling rival in 55–75%
  of 40 seeds and a flat-out bot in under 20%; 0 car-trap collisions in 40 runs; the record
  counts matches (`record.rs` hears an `Event`, no Gazette page without the author). Must not
  change: NPC trap traffic outside a match. Size 10. After H11; blocked on 1 and 10.
- [x] **H13 The stake.** Done 2026-12-05 (`core/src/trotting/stake.rs`): £10/20/30/40/60 a side
  by his standing (`jobs::TIERS`), never more than he has (under £10: for the name of it); taken
  when the cap drops, twice back to the winner, both back if called off; no odds screen. Tests:
  1000 matches balance to the penny (the held stakes always paid out); in the whole match the
  stake moves as the end says in 80 matches with traffic (`trotting::match_tests`). A third man holds both stakes (cash moves on the drop of the cap and at
  the line); sums by tier (question 2). Files `trotting/stake.rs`. Done when: cash in and out
  always balance in a test of 1000 matches; a match abandoned (police, a crash) gives both stakes
  back. Size 2. Blocked on 2.
- [x] **H14 The police and a match.** Done 2026-12-05 (`core/src/trotting/panda.rs`, the verb
  `Sim::booked` in `sim/verbs.rs`): a panda car going about its business within 70 m, in sight,
  calls the match off (stakes back) and the other man is waved on; it sits 11 m behind him, blue
  light going, until he pulls up; the constable walks up and books him for "furious driving"
  (Highway Act 1835): 1 point weighed by `prejudice.rs` (1.5 on his name), no heat level, no
  chase, no arrest; never pulled up, a summons in the post after 45 s. `Event::Booked` to the
  record. Test `a_panda_car_books_him_and_waves_the_other_man_on` (booked 16.8 s after it
  came); scenario `trot-match` (`match-panda-behind`, `-out`, `-booked`). Question 3's answer, built with `prejudice.rs`'s weighing,
  never a new chase; `police.rs` only through a verb in `sim/verbs.rs`. Scenario `trotting`
  (`match-panda`). Size 3. Blocked on 3.

### Dealing at the fair

- [ ] **H15 A horse to be read.** `core/src/dealing/horse.rs`: each horse at the Fair Field's
  tether line has an age, a temper, wind, soundness, and a price; some have one fault (an old
  splint, a short step behind, a touch of wind, nappy in traffic), none a faked one (question 10).
  Looking him over is things the player does stood by the horse, each a few seconds with a pose
  and a line of text: his mouth (age within two years), run a hand down his legs (heat or a lump),
  pick up a foot, stand back and look, and ask for him to be run up the lane (a lad trots him on
  the flash; a short step shows to the camera). Scenario `fair-deal` (`look-*`, `run-up*`).
  Done when: each fault is found by its own check in at least 9 runs in 10 and by no other; the
  run-up's lameness is visible in the shot (a nod of the head, 3–6 cm); no check costs anything.
  Size 6. After H6's tether-side actions (shared poses).
- [ ] **H16 The haggle. (taste)** `dealing/haggle.rs`: the dealer asks high (130–160% of his
  floor), the player answers by holding out his hand with a bid (two buttons up and down by £5,
  F to strike), each bid a slap; walking away is the strongest move and the riskiest. The
  dealer reads only what the player did (question 4): long looks and a raised bid read as keen
  (he holds firm), a fault found and named lowers his floor, a quick walk-off after little
  looking reads as a bluff (he lets you go), a walk-off after finding a fault brings him after
  you; a third man steps in to split the difference when they are within 10%. The deal sealed
  by striking hands; the seller gives back luck money (a coin, shown). Selling is the same from
  the other side. Rule `haggle` (off: buy at the asking price). Scenario `fair-deal`
  (`haggle-*`). Done when: a bot that accepts the first price pays 30–50% over the floor; one
  that looks, names the fault and walks away once pays 0–12% over; a pure bluffer pays 20–35%
  over or loses the horse; a haggle lasts 30–90 s. Must not change: scene 06. Size 8. Blocked on
  4 and 10.
- [ ] **H17 Stock, and the fair day.** Horses bought go on Cob Close or Lonnen Field (`horses`
  places) and can be sold on at the fair; their price rises with his keep of them (H6's fields
  per horse, his own cob never for sale: question 6). The Fair field busy one day in seven
  (question 13): more dealers, the flash lane run. Replaces the second cob's £900 purchase with a
  deal at the fair (the yard row points there). Files `dealing/stock.rs`, `dealing/fairday.rs`.
  Done when: a horse bought dull and kept a fortnight sells for 15–40% more; the stock is in the
  save. Size 6. Blocked on 6 and 13.
- [ ] **H18 A sulky.** Only if question 9 says so: `assets/sulky.py` (light frame, two wire
  wheels, the driver's feet on the shafts), `CarKind::Sulky` on the trap's mechanics with less
  mass. Scenario `trap` (`sulky-*`). Size 6.

## Order

| Batch | Tasks | Together? |
| --- | --- | --- |
| 1 | H6; H11 | in parallel (`cob/`; `trotting/gait.rs`), after the answers to 5 |
| 2 | H7; H15 | in parallel; H7 waits for the author to drive it |
| 3 | H12 → H13 → H14 | one agent |
| 4 | H16; H8 | in parallel |
| 5 | H9; H10; H17 | as answered |
| later | H18 | if wanted |

About 69 agent-hours with all of them; the three strands' cores (H6, H7, H11, H12, H15, H16)
are about 40.

## The author's answers (2026-12-05)

The author answered "start as recommended" to all thirteen questions. Each answer is the
recommendation above:

1. **Races:** free play only, offered at the fair, on The Green or by a driver on a lane, after
   scene 06. No scene needs one and none changes.
2. **Betting:** a stake, not a book. Two drivers put up the same sum, a third man holds it, the
   winner takes both. Capped by his tier, £10–£60; no odds screen, no side-bets menu; losing costs
   the stake and nothing else.
3. **The police:** as recommended. A panda that comes on a race sits behind with its blue light
   going and books him for "furious driving" (Highway Act 1835); the other driver is waved on.
   Heat 1, through the prejudice weighing already there; no chase, no arrest unless he drives
   into the car. Races start where no panda is in sight.
4. **Haggling:** a short minigame, easy to finish and hard to do well; the dealer reads only what
   the player did.
5. **Neglect:** care can slip from "kushti" to "dull" and stops there; he never suffers on screen.
   After two missed days Maureen sees to him (hay and water, no line).
6. **Losing the cob:** never for good. His own cob cannot be sold or staked; other horses he buys
   can be sold on.
7. **A HUD for his condition:** no new bar; a small card of three words (fed, feet, fit) for four
   seconds at the tether or getting up on the trap.
8. **The story:** stays the same. No new scene; barks only as DRAFT lines in a `barks` scene for
   the author, or none.
9. **The trap or a sulky:** the trap. No sulky (H18 is not built).
10. **Who deals and who races:** mixed fields of Romani and non-Romani men; no trickery mechanic.
11. **Words:** only from the Lav wordbook, then kratylos, each asked of the author before use.
12. **The cob's name:** none. He stays "the cob" / "the gry".
13. **Fair days in free play:** the Fair Field holds a fair one day in seven of the game's
    calendar after the story's fair.

- 2026-12-05, the author: H7's top at 348 s (the bends hold him) is fine; the band stays 330–350.
- 2026-12-05, the author, on H12–H14:
  - Shift pulsed on and off (the gait's loophole) stays as it is.
  - Rivals' cobs at 1.3–1.5 against his 1.0 is fine.
  - The HUD calls every rival "A CHALLENGER": never his kind.
