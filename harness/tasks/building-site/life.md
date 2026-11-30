# The building site: the core lane: people and the time of day, things to nick, the job

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [x] **NB9 People and the time of day (about 5 h).** Done 11-28: `core/src/site.rs`
  (`harness/docs/site.md`, scenario `newbuild-guard`), the dog in `core/src/render/sitegfx.rs`,
  the places in `map/src/town/newbuild/spots.rs` (`town::site_spots`). Twelve workmen 8 to 5
  (one in front of each house going up, four in the compound), the negotiator at the sales
  cabin 10 to 5, the watchman and his dog 6 in the evening to 7 in the morning on a round of
  the gate, the compound and Meadow Way, two lads on the stripped ground by the heaps from 5
  until 21:30 (`scramblers::recs`, the fourth). The watchman has a warehouse guard's eyes and
  meter (`stealth::sight_rate`), by the floodlights' light; sure of a man on the site he comes
  up to him and the police are called (`Sim::crime`), no more. The week: no weekday was
  added. The story's days are all working days, so the works are open every day and the
  cabin is shut on the story's Tuesday and Wednesday only (Saturday and Sunday never come).
  Left out: the gates do not close (they are scenery; the site is shut by the clock); no
  toast or line when the watchman sees him (the heat and its sound say it: any words are the
  author's); the workmen do not walk off at five, they go when nobody is looking.
  - **Workmen** (`person_workman`, already baked) on the plots and in the compound by day,
    Monday to Friday 8 to 5 and Saturday morning. The game has no weekday outside the story's
    days (`story/director/days.rs`): add one, or tie the site's week to the days when they are
    on, and otherwise treat every day as a weekday (an open question).
  - **A sales negotiator** at the cabin, open Thursday to Monday, 10 to 5.
  - **The night watchman.** A `stealth::Guard` on a round of the compound and the gate from 6
    in the evening to 7 in the morning, with a dog (a hound coat).
  - **The scramblers.** Add the Phase 2 ground to `scramblers::RECS` for the hours the site is
    shut.
  - **Heat.** Being seen on the site at night by the watchman calls the police
    (`prejudice.rs` or `gang.rs`, as the supermarket guard does).

  Fixed when shots at 11, 19 and 23 show the workmen, the empty site and the watchman, and a
  `newbuild-guard` scenario shows him seeing the player and the heat rising.

- [x] **NB10 Things to nick (about 4 h).** Done 11-28: `core/src/site/loot.rs` (held by the
  site's feature; `harness/docs/site.md`, scenario `newbuild-nick`). A copper cylinder in front
  of each house being roofed and one drum of cable, real props (`PropKind::Cylinder`,
  `CableDrum`, built in code): F picks one up (in his arms, at a walk), F puts it down or into a
  motor, and at Hartwell's gate (`jobs::weigh_in`, the scrap round's stop) it is weighed in for
  £12 or £9. Lifted by day a workman sees it and the police are called; at night it clanks and
  the watchman hears it. The theft is a fact of the run record (`nk`). A pallet says "Too heavy
  to lift". Left out: diesel from the bowser (the game has no can to carry); any Gazette page
  or line about the theft (the author's); nothing is drawn on the vehicle it is put in; the
  excavator is not tried (the dumper is taken as NB8 left it).
  - Copper cylinders and a cable drum by the plots being plumbed. They are carried and weighed
    in at Hartwell's Yard (the scrap job's weigh-in), for less than they are worth.
  - Diesel from the bowser, if a can exists to carry.
  - The dumper (NB8).
  - Pallets and plant are too heavy: let the player find that out.
  - The world answers in character (`STORY.md` "Mayhem"): the theft is in `record.rs`, and the
    Gazette can blame the wrong people whether he did it or not. That page is the author's to
    write.

  Fixed when a scenario picks up a cylinder at night, the snapshot shows it carried and the heat
  up, and the weigh-in pays.

- [x] **NB11 A job on the board (about 5 h).** Done 11-28: `core/src/jobs/labour.rs`
  (`harness/docs/jobs.md`, scenario `job-labour`). A board on the site office's wall
  (`town::site_spots::board`, the last of `jobs::boards`, nobody's name on it) with the one
  job, `JobKind::Labour`: up on a site dumper (the one he is on, the nearest free, or one stood
  on the road), loaded on Meadow Way by the compound, three plots in any order against the
  clock; knocks shake the `Load`, the skip tipped with the load aboard loses it, and with the
  dumper wrecked the plots left are reached on foot. Paid by the state of the load. Left out:
  nothing is docked "for the risk" (no job's pay goes through the prejudice system as it
  stands, and none was invented: the author's to decide); the tarmac load to the show home's
  drive; no blocks are drawn in the skip; the board is up at any hour.
  - A work board at the site office (add the kind to the boards' list, `jobs::boards`) with a new
    `JobKind::Labour`: "A day's labouring, cash in hand". Shift blocks by dumper from the
    compound to three plots against the clock without tipping the load. On foot after a crash.
  - Pay is docked "for the risk" where the prejudice system says (STORY beat 3).
  - The existing `Tarmac` job can also send a load to the show home's drive.

  Fixed when `job-labour` runs it start to finish and the `feature_job.told` golden moves only
  by the new kind and board.
