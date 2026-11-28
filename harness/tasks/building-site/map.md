# The building site: the map lane: textures, the houses, the site furniture, far off and after dark

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [x] **NB3 Textures (about 3–4 h; parallel with NB4 once NB2 is in).** Done 11-28, in
  `map/src/tex/newbuild.rs`: `binder` (laid on the unadopted roads, their junctions and heads, near
  and far), `subsoil` (the area's ground), `topsoil`, `aircrete`, `brick_new`, `interlock`, `osb`,
  `board`, `heras` and the atlas `hoarding` (`panel_uv`, `sign_uv`). `block` serves as the dense
  block. Harker's livery, drafted here: petrol blue and tangerine on cream, the mark a roofline
  across an H. No slogan is printed (none is written yet: open question 8). The copy is the
  plan's own: the name, "Duck Pond Meadow, Whinney Ings, Skelby", "2, 3 & 4 Bedroom Homes from
  £39,950", "Show Home Open", "Part Exchange Available", "Phase 2 Coming Soon", "Now Selling",
  the site's safety signs and the council's "NO CAMPING · NO HORSES · BY ORDER". The name check:
  no "Harker Properties" was found trading, but a small West Midlands builder, Harker Homes
  Limited, exists; the name is kept (the author's choice) and the livery is its own. In
  `tex.rs`, each with a golden entry:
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

- [x] **NB4 The houses at every stage (about 8 h; split into a and b for two agents).**
  Done 11-28, in `map/src/town/newbuild.rs` (the plan of the site, built tile by tile from
  `graph::areas`, not from the kind's builder: no tile builds more than what stands in it) and
  `town/newbuild/house.rs`. Fifteen plots: two show homes on the road front south of the gate,
  eight down the south side of Meadow Way from lived in to footings, one glazed and one pegged
  on its north side, three on Lapwing Close (blockwork and a slab). A close's plots are laid
  before the road it leaves, so the corner plots face the close. A house going up is hollow
  and walked into; its scaffold is climbed by its ladders, and its slab and lifts are
  `footing`'s provider `WORKS`. Procedural, as planned:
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

- [x] **NB5 The site furniture (about 5 h).** Done 11-28, in `town/newbuild/yard.rs`. As built:
  the hoarding runs north of the gate along the compound and at the south-west corner; along
  the sales cabin and the show homes' lawns the road front is a low white rail, so they are
  seen from Garth Road. The gate stands 2 m inside the mouth of the junction, its leaves open
  (they are scenery: closing them at night is not built, see NB9). The old field gateway is
  12 m short of the north corner, the council's sign beside it in front of the hoarding. The
  compound is north of the gate: plant pen with the bowser, welfare cabins two high (the stair
  up their end is climbed), site office, two portaloos, the store, three bays, pipes, kerbs
  and truss packs. The heaps are three `rise` lines on the second phase, so they are walked
  and ridden over; houses are set out in pegs round them and the board faces the Coast Road.
  Not built: mud on Garth Road, a skip (open question 4), cones. The chase of scene 05 runs
  past the hoarding: its unit test's bound on how far the nearest motor falls behind went
  from 40 m to 45 m (it measured 42). Procedural, as planned:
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

- [x] **NB6 Far off and after dark (about 2 h).** Done 11-28 (`newbuild::far`, per tile from `far::far_tile`; the floodlights, the hut and the lit blinds in `yard.rs` and `house.rs`).
  - The far stand-in (`PlaceKind::far`): the houses as boxes at their stage's height (roofs only
    where tiled or felted), the cabins, the heaps, and the hoarding as a strip, each inside the
    real thing, so nothing pops in at 320 m.
  - After dark (`FarCell::lit`): floodlights on the compound and the sales area on two poles, the
    security hut's window, and nothing on Meadow Way (no lamp heads).
  - Lit windows only in the sold houses.

  Fixed when `newbuild-from-the-fair` shows no pop-in walking towards it, and `newbuild-night`
  shows the pools of floodlight and a dark road.
