# Performance: deep (weeks)

Tasks of [the performance plan](README.md) (the lanes and how to measure are there).

- [ ] **PF14 Tiles in a worker.** Build tiles in a Web Worker running its own `chore_map` instance,
  sending `Cell` and `Parts` back as bytes; the main thread only absorbs them. Only worth it if
  PF4 + PF8 + PF9 leave hitches on the Air. Code: `map/src/world.rs` (a source that answers later),
  `webgpu/src/lib.rs`, `executor-wasm/main.js` (the worker), a serialiser for `Parts`. Fixed when:
  `world.ensure` is gone from the main thread's profile on `garth` and the tiles still arrive before
  they are within 200 m. Size 1–2 weeks. Trade-off: memory (a second wasm instance with the map),
  complexity, and arrival timing that is not deterministic: the harness and tests keep the
  synchronous path, so the worker path is only exercised by `drive.mjs`; a `SharedArrayBuffer`
  route needs cross-origin isolation from the host. Same family as GP15 (the simulation in a
  worker): do one design for both.
- [ ] **PF15 GP8 and GP16 as written in `gpu.md`** (fewer draws; GPU-driven culling when wgpu
  allows): the Studio's steady frame is ~2 µs a draw on the main thread. No change here.
