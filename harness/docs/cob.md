# Keeping the cob

His own cob on the tether by the varder, kept day to day (`core/src/cob.rs`, `core/src/cob/`;
`harness/tasks/horsemanship.md`, H6–H10). The keep is saved (`cb=`). Scenario `cob-keep`.

- **The keep** (`cob/keep.rs`): fed, water, grass (how fresh round his peg), groomed, picked (his
  feet picked out), each 0 to 1, falling a little each game hour as the clock runs (or a night's
  sleep, a ride on: any move of the clock under 12 hours; a harness `time` that goes back or
  further is not counted), never below 0.3 ("dull"). `feet_days` counts the days since he was
  shod. `fit` and `trust` are 0.2 to 1, a half in a fresh game: `fit` moves only at the turn of a
  day, up by a day's work at the reins of his trap (600 s at a trot or faster) when he has seen
  to the cob that day, back to the middle without work, down only when the cob is left. After two
  days with nothing from him Maureen sees to the cob (hay and water up to the floor; no line), and
  each day after while he still does nothing.
- **At the tether**: on foot within 2.8 m of his cob, no scene under way, F does the first thing
  the cob wants of water (from the butt), hay (from behind the varder), his peg moved to fresh
  grass, a brush over and his feet picked out: a few seconds with a pose, which X leaves. The
  morning chores' hay and water fill fed and water. With the rule `tend` (`core/src/gesture/tend.rs`,
  `core/src/render/tack.rs`) water, the peg, the brush and the feet are done with their own tools
  from a stand by the cob he walks to first: the bucket carried up and set down by its head (2.3
  s; it stays there until he is 20 m off), the tether pin pulled, a step on and knocked in with
  the mallet (6.4 s), the body brush along the neck, shoulder and back (4.4 s), the near forefoot
  taken up and picked out (5.0 s); off, the stand-in gestures where he stood (2.0, 4.8, 3.0, 4.8 s).
- **The cob while tended** (the rule `tended`, `core/src/beasts/tended.rs`): within 6 m of him on
  foot his cob turns its head to him, rests the near hind and swishes its tail now and then; it
  gives him the near forefoot for the feet, and drinks from the bucket he leaves for 7 s.
- **What care earns** (`cob/feel.rs`, the rule `keep`): his trap goes as he is kept
  (`sim::TrapFeel`, read by the trap's paces in `sim/cars.rs`). The middle of the scale (a fresh
  game: kept, `fit` and `trust` a half) is the trap as it always was. Where he stands on the scale
  (`feel::level`, -1 to 1) is his fitness less what his keep is short of (nothing while
  `Keep::care` is 0.7 or more): at the top his canter lasts a quarter longer and his wind comes
  back in four fifths of the time; at the floor a quarter shorter and in six fifths. A cob that
  trusts him wholly bolts at a bang for half as long (a little longer than now, at most 1.25
  times, trusting him least). The trot is 20 km/h at every level; the yard's feed and harness
  multiply with it. Nobody else's trap reads it.
- **How he looks** (the rule `kept`): his cob on the tether carries his neck higher and his ears
  forward the better he is kept and the more he trusts him, a little lower when dull
  (`cob::carriage`, `beasts::HorseAnim::kept`: about 7 degrees between the floor and the top);
  walking up to him the first time in a game day, the cob nickers (the sound `nicker`).
- **The condition card** (`cob/card.rs`; the `cob` panel, `#cobcard` in the page): coming within
  5 m of his cob on foot (again only after being 10 m off), or getting up on his trap, three
  words for 4 s: fed (or wants hay, wants water), feet clean (or feet want picking), fit (fit
  enough, soft, or dull). Never while a scene or a job is on. In English, with the Romanes he
  knows swapped in by the HUD's own table ("cob" is "gry", "water" "pani").

## Commands

| Command | What it does |
| --- | --- |
| `cob <field> <v>` | sets one of `fed water grass groomed picked fit trust` (0 to 1), `feet_days` or `worked` (seconds of work today). `cob hours <h>`, `cob day [n]`: so many hours, or days (1), pass for the keep. `cob do <water\|hay\|peg\|brush\|feet>`: that thing at the tether done at once. `cob near [d]`: stand `d` m (1.8) from his cob at its shoulder, facing it (it must be about). `cob reset`: the keep as a fresh game has it |

## Snapshot fields

`cob_fed`, `cob_water`, `cob_grass`, `cob_groomed`, `cob_picked`, `cob_fit`, `cob_trust` (the
keep, 0 to 1), `cob_feet_days` (days since he was shod), `cob_days` (days turned for the keep),
`cob_maureen` (times Maureen has seen to the cob for him), `cob_act` (what he is doing at the
tether: `water hay peg brush feet`, or empty), `cob_offer` (what F would do there now, or empty),
`cob_done` (things done at the tether this game), `cob_dist` (metres to his cob, -1 when it is not
about), `cob_carriage` (how his cob carries himself, -1 to 1; 0 with the rule `kept` off),
`cob_card` (the condition card's words while it is up, else empty), `cob_cards` (times it has
come up this game), `cob_t` (seconds into what he is doing at the tether, 0 while he walks to
its stand or does nothing).
