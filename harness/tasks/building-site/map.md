# The building site: the map lane: textures, the houses, the site furniture, far off and after dark

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [ ] **NB3 Textures (about 3–4 h; parallel with NB4 once NB2 is in).** In `tex.rs`, each with a
  golden entry:
  - `binder`: open-textured dark base course, no lines;
  - `subsoil`: brown-grey clay with tyre ruts and puddle sheen, for the ground and the tracks;
  - `topsoil`: dark heaps;
  - `aircrete`: pale grey 440 by 215 blocks. `block` (`concrete_blocks`) may already serve as
    the dense block; check it at 3 m;
  - `brick_new`: bright orange-red multi, clean joints, 215 by 65;
  - `interlock`: brown concrete interlocking tiles;
  - `osb` for the boarded windows and the site office, `board` for the scaffold boards;
  - `heras`: a galvanised mesh card with alpha;
  - `hoarding`: an atlas of the printed panels drawn with `signfont`: the developer's name and
    mark, the slogan, the price, "Phase 2", and the safety signs.

  Fixed when `every_texture_slot` is re-blessed with only the new lines, and the textures read
  right in `newbuild-plots` and `newbuild-gate` once NB4 and NB5 use them.

- [ ] **NB4 The houses at every stage (about 8 h; split into a and b for two agents).**
  Procedural, in `map/src/town/newbuild.rs` (the kind's file calls it, as `farm` and `camp` do).
  - **a. The shells.**
    - A 90s private house builder for the four types (a semi pair, the 3-bed and 4-bed
      detached, the integral garage).
    - Each takes a `Stage`: pegs, footings, slab, blockwork to some lift, brick skin a lift
      behind with lintels, scaffold, trusses, felt and battens, tiled, glazed, done.
    - The scaffold is tubes as thin boxes, boards, toe boards, ladders, a loading bay and
      rakers. Merge them per house to keep draws down; it can be the costliest part (NB13).
    - Plots are laid along the two roads on 12 by 30 m (detached) and 7 m (semi half) frontages.
      The stage and type come from `hash(plot key)` and the distance from the gate, never the
      plot's number (`MAP.md` "Do the same in anything new").
    - Colliders: footprints and the scaffold's standards.
  - **b. The finished plots.**
    - Turf, a block-paved drive, white uPVC with stuck-on glazing bars, a neo-Georgian door, a
      token gable, and mock-Tudor boards on The Curlew.
    - The show homes get a "SHOW HOME" plaque, flags on poles, a V-board and a visitor bay.
    - Sold plots get a "SOLD" board, curtains and now and then a car on the drive.

  Fixed when `newbuild-plots` shows the sequence along the road, from footings to done, with no
  two neighbours alike, and `newbuild-show-homes` reads as a show home from the road.

- [ ] **NB5 The site furniture (about 5 h).** Procedural, in the same file:
  - the printed hoarding along Garth Road, 2.4 m, on posts, with its panels;
  - Heras round the rest of the boundary, each panel in its feet;
  - the vehicle and pedestrian gates (open by day, chained at night);
  - the wheel wash and hose bay;
  - the signs on the gate;
  - the sales cabin (the pitched-roof sort, its porch, a shutter, an opening-hours board);
  - the compound: welfare cabins two high with a stair, the site office, two portaloos, a
    container, the plant pen and a diesel bowser;
  - pallets of bricks and blocks by the plots being built, banded truss packs, sand and
    aggregate bays, drainage pipes, and kerbs on pallets;
  - topsoil and spoil heaps as mounds, or as `rise` lines if they must be walked on, with the
    ground eased;
  - pegs and string lines on Phase 2, and the "PHASE 2 COMING SOON" board to the Coast Road;
  - the silt fence along the gill;
  - the old field gateway on Garth Road (no boulders) with the council "NO CAMPING · NO HORSES ·
    BY ORDER" sign beside it, older and more weathered than the hoarding.
  Use the existing props where they fit (`Skip`, `Cone`, `Beacon`, `Board`, `Pole`).

  Fixed when `newbuild-gate`, `newbuild-from-garth-road` and `newbuild-over-the-site` read as a
  building site at a glance, and `town::graph::tests` (nothing on a road or pavement, no paving
  under the builder's own surfaces) pass.

- [ ] **NB6 Far off and after dark (about 2 h).**
  - The far stand-in (`PlaceKind::far`): the houses as boxes at their stage's height (roofs only
    where tiled or felted), the cabins, the heaps, and the hoarding as a strip, each inside the
    real thing, so nothing pops in at 320 m.
  - After dark (`FarCell::lit`): floodlights on the compound and the sales area on two poles, the
    security hut's window, and nothing on Meadow Way (no lamp heads).
  - Lit windows only in the sold houses.

  Fixed when `newbuild-from-the-fair` shows no pop-in walking towards it, and `newbuild-night`
  shows the pools of floodlight and a dark road.
