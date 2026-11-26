# Visual, sweep 1: Polish

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

- [ ] **V51 Blocky leaves and an untextured bin in the allotment cut.** In 04's road talk the wide
  shot past the brazier has runner-bean leaves in the foreground with stair-stepped alpha edges,
  and a plain black cylinder (a water butt) by the shed. Repro: scenario `story-04-the-old-man`
  `18-08-road-road-01-wide-brazier`. Likely the allotment plants' leaf texture and alpha
  (`webgpu/src/mats.rs`) and the butt in `town/places.rs` allotments. Fixed when: soft leaf
  edges and a ribbed plastic butt. Size S. Priority Low.
  Half done: the shed's water butt (`places/allot.rs`) is now a moulded butt, tapered, ribbed
  every 15 cm, lid and tap. Left open: the bean leaves' stair-stepped edges are the alpha mask on
  128 px cells magnified close up; `tex/allot.rs` paints in pixel units, so a finer atlas means
  rescaling every painter (or alpha-to-coverage in `mats.rs`, which TAA without MSAA does not
  give): size M, not done in this pass.
- [x] **V54 Cairns are smooth stacked grey discs.** The walkers' cairns at The Quarry and Howe Top
  are five smooth turned discs, untextured, like a toy. Repro: `--repro sweep1 place-the-quarry
  eye-b` (`151`), `place-howe-top front` (`224`). `core/src/town/places.rs` (the walkers' cairn).
  Fixed when: a rough heap of stones. Size S. Priority Low.
  Done: `places::cairn`: about forty rough stones of every size in rings narrowing to one on
  end at the top, a few fallen into the grass. (The Quarry's cairn is the same trig builder.)
