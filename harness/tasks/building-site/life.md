# The building site: the core lane: people and the time of day, things to nick, the job

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [ ] **NB9 People and the time of day (about 5 h).**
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

- [ ] **NB10 Things to nick (about 4 h).**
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

- [ ] **NB11 A job on the board (about 5 h).**
  - A work board at the site office (add the kind to the boards' list, `jobs::boards`) with a new
    `JobKind::Labour`: "A day's labouring, cash in hand". Shift blocks by dumper from the
    compound to three plots against the clock without tipping the load. On foot after a crash.
  - Pay is docked "for the risk" where the prejudice system says (STORY beat 3).
  - The existing `Tarmac` job can also send a load to the show home's drive.

  Fixed when `job-labour` runs it start to finish and the `feature_job.told` golden moves only
  by the new kind and board.
