# The eggs

Three secrets in the soft clocks' vein (`core/src/eggs.rs`, `harness/docs/eggs.md`); scenario
`eggs`. The author judges them in the game.

- [x] E1 The mushroom: grows here and there in the woods (`map/src/town/mushrooms.rs`); picked,
  every tree is a clock tree for three hours of the game's clock (`eggs/mushroom.rs`,
  `LASTS_HOURS`). Shots `clock-trees-*`, `trees-again`.
- [x] E2 The bag of dust by the Market Place and the Genie (`eggs/genie.rs`, `person_genie`):
  ended by a flogging, an arrest, or a cut scene or conversation. Shots `genie-*`.
- [x] E3 The man by Hartwell's Yard (`eggs/yardman.rs`, `person_yardman`,
  `story/scenes/eggs.txt`): the author's line, word for word. Shots `the-man-*`, `his-line`.

Open, for the author or a later pass:

- [ ] E4 Lines said in passing (`Sim::bark_ask`) are only said while no story scene is under way
  (`story/director/stage.rs`: `days_tick` runs with no scene playing), so the man by the yard is
  silent in the middle of a scene, as the lads on the recs and the trap drivers are. Fixed when:
  walked up to during a scene's free-roaming stage, he speaks.
- [ ] E5 The Genie's arms still swing as a walker's and his steps are still heard: the floating
  is a pose over the figure's (`render/eggs.rs` `funnel`), which leaves the walk alone. Fixed
  when: his arms hang or drift as he floats, and nothing treads.
- [ ] E6 Nobody in the town takes any notice of the Genie. Fixed when: passers-by near him look
  round at him.
- [ ] E7 The skyline's woods (the far tiles drawn from anywhere, `Far::skyline`) keep their
  greens in the soft hour.
