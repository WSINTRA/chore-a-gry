# The building site: last: the story round it, the frame and the patrol

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [x] **NB12 The story round it (about 2 h, last).** Done 11-28. `story-05-crossing-over`
  passes with the whole site built (29 of 29 checks, on the tree merged with main), the chase
  ending at the allotments' gate; `story-04-the-old-man`, `story-09-the-exchange` and
  `story-09-the-horsebox` pass (run before the merge with main, on NB8's tree), and scene 04's
  and 05's contact sheets show nothing of the site in the way of a cut camera. No mark is
  covered by a collider of the site's, so none was moved. Scene 05's unit test of the chase
  put him on rails straight from Meadow Way's junction to the allotments' gate, off the curve
  of Garth Road and through the corner of the site, and Mallone's motors after him into the
  hoarding: its rails now follow the road and its bound is 40 m as it was (they keep within
  9 m). The council's sign is in, by the old gateway; no words about the stopping ground.
  - Re-run `story-05-crossing-over`: the chase up Garth Road to the allotment gate is not blocked
    and no prop stands on the road.
  - Re-run the 04 and 09 contact sheets: what the cut cameras now see over the allotments'
    hedge.
  - Fix any mark that the site's colliders now cover.
  - The council sign is in (the author, 11-27; NB5): "NO CAMPING · NO HORSES · BY ORDER", older
    than the hoarding, by the old field gateway on Garth Road. No boulders (the author's
    decision); any words about the stopping ground are the author's to write.

  Fixed when the story scenarios pass and their contact sheets show nothing new in the way.

- [ ] **NB13 The frame and the patrol (about 2 h, last).** Run the GPU frame budget
  (`harness/gpu/`) standing at the gate and over the site. The scaffold and Heras counts are the
  risk. Merge geometry or draw the scaffold's far half as cards if it costs more than a farm.
  Then run the visual patrol over the tile.

  Fixed when the frame at `newbuild-over-the-site` is within the budget of a farm's tile, and the
  patrol finds no new visual bugs there.
