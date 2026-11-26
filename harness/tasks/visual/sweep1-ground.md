# Visual, sweep 1: Ground

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

- [x] **V46 Moor and crop textures tile in a visible grid.** From the aerial view the heather moor
  is a regular chequer of the same blotches (Howe Bank's edge, -845, -1550; Ings Lane, -848,
  1547) and the crop fields are hard corduroy stripes at eye level (Langrigg's edge, -1290, -265).
  The pasture had the same fault (V18). Repro: `--repro sweep1 edge-howe-bank-estate-19-4 aerial`
  (`042`), `road-ings-lane-43-848-1547 aerial` (`162`), `edge-langrigg-estate-16-4 eye-b` (`246`).
  Likely `core/src/tex.rs` (moor and crop tiles: a second, larger noise to break the repeat, softer
  rows) and `town/graph.rs` `ground_cover`. Fixed when: no repeat visible from the 30 m aerial.
  Size M. Priority Med.
  Done the way V18 was (nothing in the repeat to stand out), and more: `tex.rs` `moor_tile`
  mottled finely (the 1-2 m blotches were the chequer) and `crop_tile` with soft rows under a
  closing canopy (no hard green/brown stripes); and on WebGPU the moor, crop and meadow take the
  ground material's new `country` path (`ground.wesl`; `surfaces::country_mode`): the texture
  sampled twice, each copy drifted by its own slow warp of the map (the second turned 53 deg on
  moor and meadow; on a crop both drift only along the rows), blended by a 30 m noise, so the
  repeat never sits on a lattice and no seam shows; then variation over tens of metres
  (heather/grass/peat on the moor, ripening on crops, greener hollows on meadow). Ground texture
  only, nothing of The Quarry's rock touched. After: `map-aerial`, `terrain`.
