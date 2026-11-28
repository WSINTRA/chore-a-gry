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
- [x] E8 The Genie at the wheel has the most heat there is (the author's rule: "anytime Ladjo
  gets behind the wheel in genie he gets a 5 star wanted"): steering anything himself, heat 5
  at once, and it is not lost while he steers (`eggs/genie.rs` `at_the_wheel`, `TOP_HEAT`; the
  game's own heat, `Sim::crime`). A passenger's seat does not count. Tests
  `the_genie_at_the_wheel_*`, `ladjo_at_the_wheel_*`, `the_genie_riding_as_a_passenger_*`.

Open, for the author or a later pass:

- [ ] E9 Which vehicles the Genie can take is not one rule: F at a car, a bike or a trap is
  refused ("NOTHING TO SIT DOWN WITH", `Genie::refuses`, by the prompt's words), but the farms'
  tractor and quad came later with prompts of their own and he gets up on those, and a job's
  "Get in the motor" seats him too. E8 holds for whatever he steers; in play today that is the
  tractor and the quad. For the author to say: he drives everything (drop `refuses`) or
  nothing (add the two prompts, and E8 can then never be seen).

- [ ] E4 Lines said in passing (`Sim::bark_ask`) are only said while no story scene is under way
  (`story/director/stage.rs`: `days_tick` runs with no scene playing), so the man by the yard is
  silent in the middle of a scene, as the lads on the recs and the trap drivers are. Fixed when:
  walked up to during a scene's free-roaming stage, he speaks.
- [x] E5 The Genie's arms still swing as a walker's and his steps are still heard: the floating
  is a pose over the figure's (`render/eggs.rs` `funnel`), which leaves the walk alone. Fixed
  when: his arms hang or drift as he floats, and nothing treads.
  Done: his arms hang a little out from his trunk, drift, and trail at a run, posed over the
  figure's as the float is (`render/eggs.rs` `arms`: upper arm 29.5 to 2.1 degrees of swing
  walking, 98.3 to 3.0 at a run); his fists up, a gun aimed, a gesture, a bale, a climb, a jump
  or a roll keep his hands as they were. The walk's steps are taken out of the frame's sounds
  while he is the Genie (`eggs/genie.rs` `tick`). Ladjo's walk, run and steps are untouched
  (the code runs only for the Genie; `feel_record` the same to the byte before and after). Tests
  `the_genies_arms_hang_where_ladjos_swing`, `nothing_treads_under_the_genie_*`. Still: the
  thud of a landing from a jump is heard, and the warehouse guards hear him as they hear a
  walker (`stealth.rs`).
- [ ] E6 Nobody in the town takes any notice of the Genie. Fixed when: passers-by near him look
  round at him.
- [ ] E7 The skyline's woods (the far tiles drawn from anywhere, `Far::skyline`) keep their
  greens in the soft hour.
