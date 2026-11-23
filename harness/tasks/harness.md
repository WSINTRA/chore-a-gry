# Harness

- [ ] **H1 Compare runs.** Keep the previous run's shots and write a before/after sheet so a
  reviewer can see what a change did.

- [x] **S1 The first frame is complete.** Reported from play: the surroundings change during the
  first look round. What the code does: `Sim::new` already makes all 81 cells (9 x 9, `LOAD_R` 4)
  before the first frame, and `smoke` now checks `cells == 81` on its first snapshot; shots taken
  the moment the game is ready and six seconds later are the same (`do` run `firstlook`). Two real
  gaps were closed: a `?tp=` start moved the player after the cells were made, so that start did
  stream them in a few a frame (`App::new` now makes them all), and the WebGL client told the page
  it was ready before its first frame had put the meshes in the scene (now after). What still
  changes by design: walking over a block boundary (the start is 9.6 m from one) loads the next
  row 320 m away at two cells a frame and swaps bare far terrain for blocks (T1, L1); the mist
  hides most of it on WebGPU. If that is what was seen, the fix is G15 (low-detail stand-ins
  beyond the loaded radius) or loading one ring further than is drawn.
  `a_cell_generated_twice_is_identical` (`render.rs`) checks 361 cells come out the same twice.
  Start-up in the harness (local server, nothing cached) went from 2.7 s to 4.5 s on WebGPU and
  from 4.3 s to 5.6 s on WebGL; that is the 28 MB of new models and atlases, not the cells.
