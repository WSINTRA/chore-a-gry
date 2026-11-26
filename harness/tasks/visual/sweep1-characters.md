# Visual, sweep 1: Characters and animals

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

- [ ] **V49 The stray dog reads as an anteater.** Close up the dog is a capsule body on peg legs
  with pale feet and a long thin tube of a snout. Repro: scenario `strays` `04-close-sniffing`.
  `assets/hound.py` (a shorter, deeper muzzle, ears off the head, a chest deeper than the waist,
  paws), re-bake. Fixed when: it reads as a lurcher or mongrel in that shot. Size M. Priority Med.
  Half done without a re-bake (`beasts::animate_stray`, `render/strays.rs`): near by, a stray's neck is
  scaled 0.78 evenly and its head 0.62 along the muzzle, 1.3 deeper and broader (the neck evenly,
  so the head is not sheared as it turns); the mongrels 8% shorter in the back and 8% broader.
  Beyond 55 m the one-mesh dog is as it was. After: `strays/04-close-sniffing.png`: sat, it
  reads as a dog; nose down sniffing the change is small and the capsule body and peg legs are
  the mesh's. Left open: `assets/hound.py` re-baked as a mongrel (shorter, deeper muzzle, ears
  off the head, a deeper chest, paws), a headless Blender bake (size M).
- [x] **V50 A leather jacket reads as wet black rubber.** In 09's exchange Mallone's lad's jacket
  is mirror-glossy under the warehouse lights. Repro: scenario `story-09-the-exchange`
  `17-04-exchange-exchange-12-mclose-ladjo-sophi`. Likely `webgpu/src/mats.rs` (people's
  roughness for leather, about 0.55) or the people atlas's roughness. Fixed when: a soft sheen,
  no mirror highlight. Size S. Priority Low.
  Done: `webgpu/src/sky.rs` `leather_rough` 0.9 -> 1.6 (the jacket's baked 0.35 now 0.56),
  `leather_coat` 0.1 -> 0.06; `character.wesl` leather floor 0.4 and coat roughness 0.55. (Not
  re-shot: the story scenario was not run in this pass.)
- [x] **V55 Match-day fans walk in identical kit.** By Beck Lane Ground a row of fans wear the
  same striped shirt and the same shorts. Repro: `--repro sweep1 place-beck-lane-ground eye-b`
  (`035`). Likely the crowd's kit choice (`core/src/sim/people.rs`): vary shorts, jeans, a jacket
  over the shirt, scarves. Fixed when: no two neighbouring fans dressed alike. Size S. Priority Low.
  Done: `crowd.rs` picks a fan's shirt by where they stand (hash of the spot), one in six home,
  one in twelve away; the rest keep their own clothes and never a shirt or the hi-vis.
  (Integration F: that by-position pick was replaced by the decals branch's `Sim::fan_look`, the
  one implementation now: about one in four home, one in ten away, nobody dressed as a fan
  within 4.5 m of another; see V43.)
