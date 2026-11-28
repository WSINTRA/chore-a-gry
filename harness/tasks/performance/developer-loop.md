# Performance: developer loop

Tasks of [the performance plan](README.md) (the lanes and how to measure are there).

- [ ] **PF17 Shard the three longest core tests.** `the_ground_drawn_is_the_ground_stood_on_over_the_whole_map`
  (66 s), `a_cell_generated_twice_is_identical` (65 s), `targets_are_clear_of_buildings` (64 s) are
  the critical path of a 77 s test run. Split each over its list of tiles or targets into four
  tests (`…_part_1_of_4`), keeping what each checks. Run `CAG_SLOT=<yours> harness/remote.sh test`
  before and after on a quiet machine. Code: `map/src/roads/tests_height.rs`,
  `core/src/render.rs` (its tests), `core/src/jobs.rs` (its tests). Fixed when: `hw.mjs test` takes under 50 s at load under 5 with the
  same number of assertions. Lane D. Size 2–3 h. Trade-off: none in coverage.
- [ ] **PF18 Where the release build's time goes.** Run `cargo build --timings --release --target
  wasm32-unknown-unknown` in `webgpu/` and time wasm-bindgen and wasm-opt separately; write the
  split here, then try `codegen-units = 4` for `chore_map` and `chore_core` alone and wasm-opt
  `-O1`, each with `gpuprobe --spots centre-street,fair-crowd` and `load.mjs`. Code:
  `webgpu/Cargo.toml`. Fixed when: the table is here and a change is kept only if it costs under
  2% of frame time and 0.2 s of start-up. Lane D (after PF13, same file). Size 3 h.
