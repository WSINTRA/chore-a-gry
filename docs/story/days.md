# The days before the fair

Part of the story pipeline's guide, `docs/STORY_PIPELINE.md` (the scene files' syntax is there).

Garbo gives him "till the fair" (03); the player lives the days between, one at a time
(`core/src/story/director/days.rs`). A calendar on the HUD under the money ("Tuesday, three days
till the fair"): Monday is the day of the offer and of the old man (03, 04), the fair is on
Friday. The next day comes when he sleeps: F at the back of the varder (the chores' `bed`
mark), a dip to black, seven in the morning at the varder. Turning in early just moves on. Each
day offers, in any order or not at all, the `errand` scenes `story/scenes/days-*.txt`: the
morning's chores at the hearth (`days-chores`: fire, water, hay for the cob, as in 02; a point
of standing and "kushti"), a day's graft from the boards (the game's own jobs, no scene), and the
evening with Abraham on its day (`days-tue`, `days-wed`, `days-thu`: one word each). The boards'
regulars greet him once a day (`days-neighbours`, a `barks` scene; `jobs.rs` `REGULARS`).

The hour also runs on by itself (`core/src/daytime.rs`: 2 real minutes to the game hour in play,
`CLOCK_MINUTES` in `executor-wasm/config.js`), so the day moves on without him: at 17:00 the
evening comes (`evening.<day>`, as going to bed brings it: 05 follows Wednesday's on its own); the
HUD's watch under the day ("17:40") has a line under it in the evening (Abraham expecting him at
the allotments, or time to turn in) and from 02:00 ("Get some sleep at the varder"). Still up at
05:00 (`DOZE` in `days.rs`), he nods off where he is, as long as he is not on a job, wanted or
down: a dip to black and he wakes at the varder at seven the next morning, nothing lost; the
narrator's line `days-night` `dozed` is said in passing once the picture is back (a `barks`
scene: rewrite it there). The clock stands still for the story: through a cut scene, a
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

Harness commands (`story ...`): `days <mon|tue|wed|thu>` (the calendar on that morning, 01 to
04 done), `errand <id>` and `sleep` (as F at their places does, where he stands), `want
<errand|bed|board>` (where `goto` goes with no scene on). Scenario `days` plays the week by
going to bed; `days-clock` lets the clock run it (`clock 60`) through to the fair. Under the
harness the clock starts stopped (`clock run` starts it: harness/docs/game.md).

Snapshot fields: `story_day story_daytext story_offer story_offers story_want story_want_x
story_want_z story_bark`.
