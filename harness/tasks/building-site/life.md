# The building site: the core lane: people and the time of day, the job

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [x] **NB9 People and the time of day (about 5 h).** Done 11-28: `core/src/site.rs`
  (`harness/docs/site.md`, scenario `newbuild-night`), the dog in `core/src/render/sitegfx.rs`,
  the places in `map/src/town/newbuild/spots.rs` (`town::site_spots`). Twelve workmen 8 to 5
  (one in front of each house going up, four in the compound), the negotiator at the sales
  cabin 10 to 5, the watchman and his dog 6 in the evening to 7 in the morning on a round of
  the gate, the compound and Meadow Way, two lads on the stripped ground by the heaps from 5
  until 21:30 (`scramblers::recs`, the fourth). ~~The watchman's eyes, meter and police call.~~
  **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.** He walks his round with his dog and minds nobody. The week: no weekday was
  added. The story's days are all working days, so the works are open every day and the
  cabin is shut on the story's Tuesday and Wednesday only (Saturday and Sunday never come).
  Left out: the gates do not close (they are scenery); the workmen do not walk off at five,
  they go when nobody is looking.
  - **Workmen** (`person_workman`, already baked) on the plots and in the compound by day,
    Monday to Friday 8 to 5 and Saturday morning. The game has no weekday outside the story's
    days (`story/director/days.rs`): add one, or tie the site's week to the days when they are
    on, and otherwise treat every day as a weekday (an open question).
  - **A sales negotiator** at the cabin, open Thursday to Monday, 10 to 5.
  - **The night watchman.** On a round of the compound and the gate from 6 in the evening to 7
    in the morning, with a dog (a hound coat).
  - **The scramblers.** Add the Phase 2 ground to `scramblers::RECS` for the hours the site is
    shut.
  - ~~**Heat.** Being seen on the site at night calls the police.~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**

  Fixed when shots at 11, 19 and 23 show the workmen, the empty site and the watchman, and the
  `newbuild-night` scenario shows him walking his round and the heat never rising.

- [ ] ~~**NB10** (taking things off the site).~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.** Built 11-28 unasked
  and removed 11-30. The copper cylinders and the cable drum stay as props, scenery only
  (`town::site_spots::fittings`, `core/src/site.rs`); F does nothing by them.

- [x] **NB11 A job on the board (about 5 h).** Done 11-28: `core/src/jobs/labour.rs`
  (`harness/docs/jobs.md`, scenario `job-labour`). A board on the site office's wall
  (`town::site_spots::board`, the last of `jobs::boards`, nobody's name on it) with the one
  job, `JobKind::Labour`: up on a site dumper (the one he is on, the nearest free, or one stood
  on the road), loaded on Meadow Way by the compound, three plots in any order against the
  clock; knocks shake the `Load`, the skip tipped with the load aboard loses it, and with the
  dumper wrecked the plots left are reached on foot. Paid by the state of the load. Left out:
  nothing is docked from the pay (see below); the tarmac load to the show home's
  drive; no blocks are drawn in the skip; the board is up at any hour.
  - A work board at the site office (add the kind to the boards' list, `jobs::boards`) with a new
    `JobKind::Labour`: "A day's labouring, cash in hand". Shift blocks by dumper from the
    compound to three plots against the clock without tipping the load. On foot after a crash.
  - ~~Docking the pay.~~ **Dropped by the author on 2026-11-30: the site is scenery and ambient life only; no theft, no suspicion, no story.**
  - The existing `Tarmac` job can also send a load to the show home's drive.

  Fixed when `job-labour` runs it start to finish and the `feature_job.told` golden moves only
  by the new kind and board.
