# Scooter mini-games: four ideas, weighed

A design note, nothing built. The ask was "some kart or arcade-style scooter racing game, or chase
the collectables, whatever". That is taken as a hint about the genre only: no borrowed items,
power-ups, names, tracks or art (CLAUDE.md: parody the genre, never a specific game).

## What the scooter gives us (main, `37280240`)

- **Handling** (`core/src/sim/scooter.rs`, `harness/docs/scooters.md`):
  - flat out at 8 mph (3.6 m/s), with 60% of that on grass;
  - a 1.5 m turning circle at any speed, and a tiller that follows the keys at 3.5 of full lock a second;
  - backwards at 1.2 m/s, 40 health, and an electric whine.
  - It brakes off the throttle at once, with no slide. That stop is the most distinctive thing about it, and it is a feel to build around, not to fight.
- **The old lads**: riders are passers-by on the pavement at about 4 mph (`look::SCOOTER_PACE`), and flee at no more than 5 mph. They are not cars driven by AI.
- **How Ladjo gets one**: today, only by tipping an old lad off, at the heat of a car taken from its driver (`HEAT: (10.0, 1)`). The ideas below **never start from that**. The memory note `scope-to-the-ask` says no crime or police reaction to Ladjo unless the author asks. In every idea the old lad lends Ladjo his scooter, or the game provides one.

## What is cheap to build here

The derby (`core/src/derby.rs`, with `tally.rs`, `round.rs` and `arena.rs`) shows the pattern:

- **One `Feature`, in its own file.** It gets `command` (harness verbs), `snapshot_keys` and `snapshot`, `input`, `after_story` (the tick), `hud` (a card over the picture) and `pose` (a `Show` handed to the renderer). It is one line at the end of `app::features::all`.
- **No `STEPS` entry when it can tick in `after_story`.** The eggs do without one (`core/src/eggs.rs`).
- **A bot for the harness.** `derby auto on` drives his van, so a scenario can play a whole round.
- **The town is asked through cues.** `TownCue::Hold` stands the police down, `PeopleGone` clears passers-by, `KeepClear` keeps an area clear, and `PropCue::Put` places a prop (`core/src/sim/cue.rs`).
- **Cones already exist.** `PropKind::Cone` is used by the tarmac job (`jobs/catalog.rs:781`). Props are knocked flying by a vehicle hitting them at over 2.5 m/s (`sim/hazards.rs`, `update_props`), and a scooter flat out does 3.6.
- **The trotting matches already have race parts.** There is a point-to-point course measured as metres along a line (`trotting/course.rs`), rivals with styles drawn from a seed (`rival.rs`), a stake (`stake.rs`), and HUD moments.
- **The chippy job exists.** It is "three suppers to three doors against the clock" (`harness/scenarios/job-chippy.hw`).
- **Stray dogs already run alongside a passing trap, barking, until they tire** (`core/src/strays.rs`). They never touch anybody.

---

## 1. The Pension Day Handicap (a race)

**Pitch:** on pension day, three old lads race from the post office to the pier gates on the Front, along the pavements, with a handicap of head starts and Ladjo off scratch.

- **How it starts:** on a Thursday morning, three old lads sit on their scooters by the post office's pillar box (`town/places/postoffice.rs`). One calls him over: his knees are bad today, so would the lad ride for him? He is lent the scooter. This is offered the way a trotting match is: a man waiting at the start.
- **The loop:**
  - It is a point-to-point run of 600–900 m on pavements, with no laps.
  - Lines matter: the inside of a corner, a dropped kerb instead of the long way round, threading pram mums and bus queues. The instant stop and the tight circle are what let him get through.
  - The rivals have styles: one cautious, one who cuts across the Market Place, one who never gives way.
  - There are no items and no pickups. The only "boost" is the existing tune upgrade (`c.boost`, `sim/progress.rs`), if he has it.
- **Win/lose and reward:** first to the pier gates wins the old lads' kitty (the trotting `stake.rs` pattern) and a nod. Anyone else first means he loses. Nothing else is at stake.
- **What's funny:** the whole street-racing apparatus at 8 mph. There is the handicap board, the trash talk, someone "tuned" with the governor off, and a photo finish decided by a pigeon. The old lads are sharp, competitive and fast, and they are the champions, not the joke.
- **Reuses:** the scooter drive, trotting's course, rival styles and stake, and the HUD moments.
- **New:**
  - a course line along the *pavement* (trotting runs on the nearside lane);
  - three scooter *cars* driven by the feature (the scramblers do this with `Car::ai` set to none);
  - rivals that avoid pedestrians;
  - start and finish cards.
- **Risks:**
  - Racing among pedestrians: any knock goes into `Event::Harmed`, the run record and the Gazette, unless the route is cleared with `PeopleGone`, and then it is a dead street.
  - Pavement AI at racing pace is new and fragile, and random passers-by make scenarios flaky (`no-test-dodging`).
  - 8 mph may feel slow over 800 m.
- **Cost:** 7–10 days.

## 2. Front Page News (a collect-a-thon)

**Pitch:** a bundle of the *Skelby Gazette* bursts off the delivery van on the Front, the sea wind takes the pages down the promenade, and the newsagent pays for every page caught before it goes into the sea.

- **How it starts:** walking the Front, he sees the newsagent shouting after the van while pages scatter. An old lad nearby offers his scooter: "you'll not catch them on foot".
- **The loop:**
  - There are 30–40 pages and a 90-second gust.
  - Pages lie still, lift, skitter downwind and settle, so he has to read the wind and cut them off. The tight circle and instant stop make chasing a skittering page feel good. The hare in coursing is a close cousin.
  - Each page he catches flashes its headline: "VERGE LEFT UNTIDY", "TOWN'S BINS: WHO IS TO BLAME?"
- **Win/lose and reward:** pages caught times pennies. A target count earns a bonus, and anything lost to the sea is lost. Best counts go on the shop's window.
- **What's funny:** the collect-a-thon's arbitrary glowing token is a newspaper, and the man the paper slanders is the one tidying it up. That joke is on the paper (`record.rs`: "satire on the paper, never on Ladjo's people").
- **Reuses:** the scooter, the Front (`town/places/pier.rs`), the HUD counter, and the Gazette's headline text.
- **New:** a cheap drifting-page simulation (2D wind plus noise, settling), flat page quads in the renderer, a pickup radius, and the headline flashes.
- **Risks:**
  - Any line touching the Gazette or Traveller-themed headlines is story territory. The narrator rule means abuse is never left unanswered, so this needs the author, and Abraham, to sign it off (`scope-to-the-ask`).
  - Drifting things must be deterministic for the harness.
- **Cost:** 3–5 days.

## 3. The Pavement Proficiency (a stunt and time-trial score attack)

**Pitch:** the council's road-safety officer runs a mobility-scooter proficiency test in the supermarket car park: cones, a figure of eight, a reverse into a bay and an emergency stop on the whistle. It is timed and penalised, the old lads' best times are pinned to her clipboard, and the reward is a laminated certificate.

- **How it starts:** on a weekday morning, cones are out in the supermarket car park (`map/src/town/superstore.rs`: the car park between the road and the shop). A council officer stands there with a clipboard and a whistle, and two or three old lads wait their turn. One says "have a go on mine, son, I've passed", and the scooter is lent. It is found by seeing the cones from the road; no board or waypoint is needed.
- **The loop:** one run takes 40–60 seconds:
  1. Through the start gate.
  2. A slalom through 8 cones.
  3. A figure of eight round the trolley shelter and a cone, where the 1.5 m circle earns its keep.
  4. Reverse 6 m into a bay marked by cones (backwards is 1.2 m/s, so this is slow, careful and tense).
  5. Out and flat along the straight. The officer's whistle goes at a random-but-seeded point, and he must stop inside a painted box. The instant stop is the feature here; reaction time is the skill.
  6. Through the finish.
- **Win/lose and reward:**
  - Time, plus 3 s for each cone knocked (the prop's state goes to 1), plus 2 s for each line touched in the bay, plus a penalty for overshooting the stop.
  - There is no fail, only grades: Pass, Pass with Merit and Distinction, with the old lads' times as the bar. Distinction means beating the best of them.
  - The certificate is the reward, plus a mention among the old lads (barks). Best times are kept, perhaps saved later through `KEPT`.
- **What's funny:**
  - The genre's licence tests and stunt challenges, with medals, ranks and gold stars, done as a late-90s council scheme. There is the clipboard, the hi-vis tabard and the whistle, "Mirror, signal, manoeuvre" on a pavement scooter, and the officer marking him down for not looking over his shoulder.
  - The old lads are the experts: their times are hard to beat and their heckling is dry.
  - The joke lands on bureaucracy and on the genre's medal-chasing, never on age or disability.
- **Reuses:**
  - the scooter as it is;
  - `PropKind::Cone` and its knock physics;
  - `PropCue::Put` to lay the course;
  - the derby's card and HUD pattern;
  - a harness bot like `derby auto`;
  - the barks scene system for the officer and the old lads;
  - an existing old lad's model for the officer, re-dressed.
- **New:**
  - a course layout (a table of cone positions relative to a car-park origin);
  - gate, box and bay checks (point-in-polygon on his position);
  - the whistle cue and stop judging;
  - the HUD: the clock, penalties and a results card;
  - art: painted lines on the tarmac (a decal or thin quads), a hi-vis tabard and clipboard for the officer;
  - sound: a whistle, a stopwatch click, the officer's lines.
- **Risks:**
  - It may feel like a chore rather than a game. The toy below exists to find out.
  - Parked cars in the car park get in the way. Lay the course on clear tarmac and use `KeepClear`.
  - The scooter handling stays untouched, so there is no feel risk to the rest of the game.
- **Cost:** 3–4 days in full; the toy takes 1–2.

## 4. Fish Supper Flyer (a chase and escape)

**Pitch:** the chippy's delivery run on a lent scooter. There are four fish suppers for four old lads' doors before they go cold, and every stray dog on the estate is after the smell.

- **How it starts:** at the chippy (`town/places/chippy.rs`) at teatime. The chippy job already sends him out on foot (`job-chippy.hw`). On a Friday the owner hands him the old lad's scooter from outside: "Our Norman's doing nowt with it while he's eating".
- **The loop:**
  - He picks a route through the terraces and estates (Staithe Bank, Kiln Garth, Langrigg Rows: the strays' ground).
  - The dogs pick up the smell and run alongside, barking. Their trap-chasing behaviour, extended to a scooter, does that.
  - Every few seconds a dog stays alongside, a chip goes, and the HUD shows the warmth draining.
  - He loses them by cutting through gaps they won't take, doubling back in the tight circle, or crossing a busy road (the dogs only cross when nothing is coming).
  - Then a door, a hand-over, and the next.
- **Win/lose and reward:** delivered hot and whole pays full, with an old lad's tip. Cold or picked at pays less, with a grumble. There is no hard fail.
- **What's funny:** the genre's police chase and wanted level, with the "heat" being the actual heat of a fish supper and the pursuit a pack of mongrels. The dogs never bite; they just want a chip.
- **Reuses:** the jobs framework (stages, targets, timer, the `st.timer` pattern of the tarmac job), the strays, the scooter and the existing chippy job.
- **New:** dogs pestering a scooter, a "warmth" meter, and the drop-off barks.
- **Risks:**
  - It changes the strays, an ambient system everyone sees. Under `feel-changes-guardrails` that needs a toggle and a do-no-harm test.
  - The dogs are random in where they are (their own dice), so scenarios need fixed spawns.
  - A delivery job is the nearest of the four to existing content.
- **Cost:** 4–6 days.

---

## Scoring

Scores run from 1 to 5, and higher is better on every row: cost, performance risk and gameplay risk are inverted, so cheap or safe scores high. The weighted total is the sum of score times weight, over 5, out of 100.

| Metric (weight) | 1 Handicap (race) | 2 Front Page (collect) | 3 Proficiency (score attack) | 4 Fish Supper (chase) |
| --- | --- | --- | --- | --- |
| Fun and replayability (25) | 4 | 3 | 4 | 3 |
| Fit with tone and setting (15) | 4 | 4 | 5 | 4 |
| Originality, clear of IP (10) | 3 | 4 | 5 | 4 |
| Build cost, inverted (15) | 2 (7–10 d) | 4 (3–5 d) | 4 (3–4 d) | 3 (4–6 d) |
| Reuse of systems (10) | 4 | 3 | 3 | 5 |
| Performance on the Air (5) | 3 | 4 | 5 | 4 |
| Pad and Xbox friendliness (5) | 4 | 4 | 5 | 4 |
| Testability in the harness (5) | 3 | 4 | 5 | 3 |
| Risk to existing gameplay (10) | 2 | 4 | 5 | 3 |
| **Weighted total /100** | **66** | **73** | **88** | **71** |

Notes on the scores:

- **Fun:** the race and the proficiency score highest. A race is the obvious fun, but 8 mph over a long course may drag. A tight 50-second course with penalties turns the same low speed into precision, and a score attack is replayable by nature.
- **Originality:** racing is closest to the kart genre the author named, so its risk of reading as a copy is highest. A council proficiency test belongs to no game.
- **Performance:**
  - The proficiency course is about 20 cone props in a car park, with no extra AI and no extra vehicles.
  - The race adds three driven vehicles and pavement-dodging logic on the busiest streets, the centre and the Front, where the Air already works hardest (`perf-decisions`: no hitch over 50 ms).
  - The pages are dozens of quads, which is fine.
- **Pad and Xbox:** all four are stick-and-trigger games. The proficiency test is single-player in a small, fixed space, with a short loop and an instant retry, which suits a pad and a console session best.
- **Testability:** the proficiency course is fixed, its bot can drive it the same way every time (the `derby auto` pattern), and nothing random is in it. The race and the chase both depend on passers-by or dogs.
- **Risk:** only the proficiency test leaves every shared system as it is.
  - The race needs racing AI on pavements, with harm events among pedestrians.
  - The chase changes the strays.
  - The pages touch the Gazette and story.

## Recommendation: build The Pavement Proficiency

**Why:**

- It scores highest on every row that carries risk, and it ties first on fun.
- It is built on what makes this scooter different from every other vehicle in the game: the 1.5 m circle, the slow reverse and the instant electric stop.
- It needs no new AI, touches no ambient system, adds no crime, and sits in a car park the town already has.
- It still answers the author's "racing" ask: a time trial against the old lads' times on a clipboard is racing against a clock, and it grows into head-to-head heats without being redesigned (see "After" below).
- The satire is on the genre's medals and licence tests and on 90s council paperwork. The old lads come out of it as the people to beat.

### The smallest playable toy (a day or two)

The goal is one verb, instant feedback, and a run in under a minute (`find-the-fun-first`):

1. **A new feature file, `core/src/proficiency.rs`.** It is one line at the end of `app::features::all`, with no `STEPS`: it ticks in `after_story` like the eggs.
2. **It is off unless asked for.** The harness command `prof set` lays the course where he stands (on open ground first, with `goto open`, so the car park's parked cars and layout are not yet a question), and a page switch such as `?prof=1` puts a set on the open ground by the camp for the author to try. Nothing else in the game changes.
3. **The course is a const table:** 8 slalom cones, a 4-cone figure of eight, and the stop box marked by 4 cones (no painted lines yet). The cones are placed with `PropCue::Put`, with gate lines and the box held as plain rectangles.
4. **The rules:**
   - The clock starts at the start gate.
   - A knocked cone adds 3 s, read from the prop's state.
   - The stop: the "whistle" is a HUD flash and a sound already in the game, at a seeded distance down the straight, and he must be stopped inside the box within 1.2 s. Each 0.5 m over costs 1 s.
   - The finish gate stops the clock.
5. **The HUD:** the running time, the penalties as they land, and a card at the end with the time, the best, and the three made-up old lads' times to beat.
6. **Instant retry:** F at the finish puts the cones back and him at the start (`scooter ride` behaviour).
7. **No officer, no barks, no art, no save, and leave out the reverse bay** if the first day runs short.

The scooter's handling is not touched. The do-no-harm check is that `scooter.hw` passes unchanged and the scooter's unit tests are untouched. The author plays it and says whether going round cones at 8 mph against the clock is fun. If it is not, stop: two days were spent, not ten.

### After, if it's fun

1. **The full test in the supermarket car park:**
   - the reverse bay, painted lines and `KeepClear` on the course;
   - the officer, in a tabard with a clipboard and whistle;
   - the old lads waiting with dry barks (a `barks` scene; the author records the voice-overs, with scripts left per character as `voice-scripts` says);
   - the old lad's lent scooter as the way in;
   - the Pass, Merit and Distinction card.
2. **Best times saved** through `KEPT`. (The pass itself is saved: `pp=1`, which opens the scooter race routes, `core/src/races.rs`, with a toast the first time.)
3. **Heats:** two old lads run the same course alongside him as scooter cars on a fixed line. That is a dual slalom, with rival styles borrowed from `trotting/rival.rs`. It makes the time trial a race on a closed course, which is far safer than idea 1's pavements.
4. **Variants:** a dusk course with the scooters' lamps, a wet course in the rain (`weather.rs`), and a "Grand Final" course on The Green on fair day.
5. **Only then, if the author wants a full race:** the Pension Day Handicap, reusing the heats' rival driving. Questions for the author first:
   - Should a result reach the Gazette or the run record? That is story territory (`scope-to-the-ask`).
   - Should arriving on a scooter he tipped someone off change anything? The recommendation is that it changes nothing.

### The harness scenario that proves it

`harness/scenarios/proficiency.hw`, with snapshot fields `prof` (`idle`, `run`, `stop`, `done`), `prof_time`, `prof_cones`, `prof_stop_err`, `prof_best` and `prof_grade`. Each new field names its channel in `app/tests/told.rs`, as the told-golden rule requires.

```
# The Pavement Proficiency (core/src/proficiency.rs): a clean run, a sloppy run, and the
# scooter itself unchanged
hud on
time 11
goto open 10
prof set
scooter ride
wait 0.5
state set
expect prof == idle
expect scoot_on == true
shot course
# --- a clean run by the bot (the derby's `auto` pattern): no cone down, stopped in the box
prof bot clean
until prof == done 90
state clean
expect prof_cones == 0
expect prof_stop_err < 0.5
expect prof_time > 30
expect prof_time < 70
shot card-clean
# --- again, cutting the slalom: cones go down and are charged
prof reset
prof bot sloppy
until prof == done 90
state sloppy
expect prof_cones >= 2
expect prof_grade != distinction
shot card-sloppy
# --- do no harm: off the course the scooter is the scooter
prof off
key w down
wait 3
expect scoot_mph > 7.3
expect scoot_mph < 8.6
key w up
wait 1.2
expect scoot_mph < 0.5
```

The bot drives the course's own line, so both runs give the same result every time: nothing is pinned and no traffic is cleared to make it pass (`no-test-dodging`). A unit test in `proficiency.rs` pins the scoring itself: the penalties, the stop judgement and the grades.
