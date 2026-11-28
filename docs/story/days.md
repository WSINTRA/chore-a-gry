# The days before the fair

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

Garbo gives him "till the fair" (03); the player lives the days between, one at a time
(`core/src/story/director/days.rs`). A calendar on the HUD under the money ("Tuesday, three days
till the fair"): Monday is the day of the offer and of the old man (03, 04), the fair is on
Friday. The next day comes when he sleeps: F at the foot of the varder's steps (the chores'
`bed` mark), he goes up and in (below), a dip to black, seven in the morning and he comes out.
Turning in early just moves on. Still up, it comes at five in the morning all the same (below). Each
day offers, in any order or not at all, the `errand` scenes `story/scenes/days-*.txt`: the
morning's chores at the hearth (`days-chores`: fire, water, hay for the cob, as in 02; a point
of standing and "kushti"), a day's graft from the boards (the game's own jobs, no scene), and the
evening with Abraham on its day (`days-tue`, `days-wed`, `days-thu`: one word each). The boards'
regulars greet him once a day (`days-neighbours`, a `barks` scene; `jobs.rs` `REGULARS`).

The hour also runs on by itself (`core/src/daytime.rs`: 2 real minutes to the game hour in play,
`CLOCK_MINUTES` in `executor-wasm/config.js`), so the day moves on without him: at 17:00 the
evening comes (`evening.<day>`, as going to bed brings it: 05 follows Wednesday's on its own); the
HUD's watch under the day ("17:40") has a line under it in the evening (Abraham expecting him at
the allotments, or time to turn in) and from 02:00 ("Get some sleep at the varder").

**The day turns at 05:00, whatever he is doing** (`DOZE` in `days.rs`, `Director::calendar`,
which runs every frame, scene or no scene). The rule, so that a day's errands can never be lost
and a job is never cut short:

- When the clock comes to 05:00 it is the next day at once: `today.<day>` moves on (or
  `days.out` after Thursday), the day that is over gets its `evening.<day>` if it never had
  it, the errands are offered again, the regulars greet him again. Nothing else is touched:
  where he is, the hour, a job in hand, a scene being played.
- If he is on his own time at that moment (no scene, no job, not wanted, not down; on foot or
  in a vehicle) he also nods off where he is: a dip to black and he wakes on his feet at the
  varder at seven, the narrator's line `days-night` `dozed` said in passing once the picture is
  back (a `barks` scene: rewrite it there).
- If he is not, nothing is done to him. He nods off the same way as soon as he is free, if that
  is before seven; after seven he has simply been up all night and the new day carries on from
  where he stands. Going to bed himself between five and seven is the rest of that night (he
  gets up at seven the same day), not another day on.
- A scene the calendar has made ready (05 on Wednesday's evening, 06 when the days run out, a
  telling after a lesson) begins once a job in hand is done or given up, never across it.
- Only the clock's own running turns the day: an hour set by a scene, a dip or the harness's
  `time` is not the night passing, and the night he sleeps through at the varder turns the day
  itself, as before. A conversation, a cut scene or an `act` holds the clock, so five cannot
  come in the middle of one; it comes, and the day turns, as soon as it lets go.

(Before, the day turned only under the doze's or the bed's dip, and the doze passed him by if
he was on a job at five: the calendar stayed on Monday all the next day and Tuesday's errands
were never offered: P64.) The clock stands still for the story: through a cut scene, a
conversation, an `act`, a dip, and the whole of a scene with a `time` (it is played at its hour,
however long its stages take); a scene with no `time` (the chores) lets the day run on.

The calendar is flags, so scenes wait on it with `needs`: `days.on` (04 sets it as it ends),
`today.<mon|tue|wed|thu>` (one at a time), `evening.<day>` (the hour has reached 17 that day, or
he went to bed: the evening comes before the night), `days.out` (he has slept the last day). 05
`needs ... flag:evening.wed` (Mallone stops waiting after Wednesday's lesson, or when he turns in
without it); 06 `needs ... flag:days.out`. With no scene playing, a scene the calendar or an
errand has made ready begins at once (or under the night's dip). Hooks: each evening with Abraham
sets `hook.evening-<day>` as it ends, so a scene of its own (a telling) slots in after that
evening with `needs flag:hook.evening-tue`; an errand added for a day is a new `days-*` file
with `errand` and `needs flag:today.<day>`.

Going to bed and getting up (`core/src/story/director/bed.rs`, the actions `bed` and `rise`:
[actions.md](actions.md)). F at the bed: he walks the last step to the foot of the steps, goes up
them, draws the doors open from the top tread, steps in over the sill, and the doors close behind
him, the camera drawn back onto the front of the varder from the hearth's side. A beat of the
night (2.25 s): the lamp is lit behind the glass of the doors and in the back window (from late
afternoon the light goes on towards half past ten meanwhile), then goes out, and the dip; about
6 s from F to black. In the morning the doors open as the picture comes up from black, he comes
out over the sill, pushes the doors to behind him from the top tread, goes down the steps, stops
a pace on and stretches (arms up, a roll of the shoulders, a look at the sky), and play is his
(about 4 s from the picture coming up). Space skips either: going to bed, to the dip at once;
getting up, to play at once. When a scene follows on from the night (05 on Wednesday's evening)
it begins at black with him at the foot of the steps, as before. Nodding off at `DOZE` is the
dip alone, where he is (no going up into the varder); the night under it wakes him the same way,
coming out of the varder, and the narrator's `dozed` line comes once he is out and down.
Anything else that puts him to bed under a dip of its own wakes him with
`Director::wake_at_varder`, called at black (the getting up alone). Once the evening has come (17:00) in the days, the lamp is lit in the varder's
windows (and spills onto the grass after dark) and a small amber marker turns over the foot of its
steps, within 140 m and until he is close enough for F; not before 04 has begun the days, nor by
day.

Harness commands (`story ...`): `days <mon|tue|wed|thu>` (the calendar on that morning, 01 to
04 done), `errand <id>` and `sleep` (as F at their places does, where he stands), `want
<errand|bed|board>` (where `goto` goes with no scene on). Scenario `days` plays the week by
going to bed; `days-clock` lets the clock run it (`clock 60`) through to the fair;
`days-job-night` has him on a job at five in the morning (the day turns, the job goes on). Under the
harness the clock starts stopped (`clock run` starts it: harness/docs/game.md).

Snapshot fields: `story_day story_daytext story_offer story_offers story_want story_want_x
story_want_z story_bark`, and the varder's `story_bed story_door story_inside story_lamp
story_bed_marker`. Scenario `sleep` turns in on a Monday evening and gets up on Tuesday morning.
