# Country lanes: the moor roads and the lanes outside the town

The author: "Research british country side roads, specifically the look and feel, the old walls
and the narrow passage ways, then implement them into the game. Create visually beautiful
english countryside roads for the moor roads and surrounding lanes outside the town."

The research is `docs/lanes/report.html` (sources linked; what was not verified is marked).
Scenery only: no story, no change to how anything drives, nothing in the town. The roads keep
their widths (a lane 5.6 m of tarmac, a track 3.4 m): the traffic and the trap need them.

Scenario `country-lanes`: thirteen fixed cameras, each standing in the road at head height and
then from the air (Raven Howe Road low and on the climb, Viaduct Road on the moor, Raven Gill
Lane at the top and low down, Keld Lane twice, Chapel Lane, Ings Lane, Mine Road, Howe Lane,
Quarry Lane, the cattle grid on Raven Howe Road). The ride itself: `moor-ride`. Frame cost: `node gpu/gpuprobe.mjs --spots
moor-road,moor-lane`. Before and after shots kept for the author: `docs/lanes/shots/`.

Before (main `d90f51d6`): a lane was a ribbon of the town's tarmac with a mown verge through
open fields; field walls and hedges crossed it at whatever angle the fields lay and stopped at
its verge; nothing ran along it.

## To do in this pass

- [x] CL1 The roadside, by the land. Each side of every lane and track outside the town is one
  of open (the moor), walled (the intakes and rough ground) or hedged (the lowland), from what
  the land beside it is, never from the order of building (`map/src/town/graph/roadside.rs`). Not
  across a junction, a farm track's mouth, a bridge, the railway, a named place's ground, the
  camp, the car park, or a tethered cob. Shows in every `country-lanes` shot; done when the
  enclosed lanes are walled or hedged on both sides without a break but at gateways and
  junctions, the moor is open, and a test finds no wall or hedge within any road's corridor.
- [x] CL2 The roadside wall. The dry-stone wall there is (`town/drystone.rs`), a little higher,
  its cope stone by stone near by and a ridge further off, in styles by the length of wall
  (stones on edge, leaning, slabs on a coverband, buck-and-doe rarely); tumbled lengths that
  spill into the field; squared ends; solid. `country-lanes` `raven-howe-low`, `keld-lane-*`,
  `chapel-lane`. Done when no two lengths in a shot look alike, nobody walks or drives through
  one (`nobody_walks_through_a_roadside_wall`), and the moor ride's steered test has no knock.
- [x] CL3 Gateways. A field gate in the roadside wall or hedge about once a field: stone stoops
  in a wall, timber posts in a hedge, a five-bar gate, shut. `country-lanes` close shots. Done
  when each long enclosed run has one and none is at a junction.
- [x] CL4 Hedge banks in the lowland lanes: a roadside hedgerow (the field hedges' own builder)
  on a grass bank, so that the lane lies between them. `ings-lane`, `mine-road`, `howe-lane`.
- [x] CL5 The lane's own surface: the tarmac's edge frayed into the verge and, on a track, a
  grass crown between two ruts, as cut-out strips laid over what is there (the carriageway,
  its height and what stands on it unchanged). `raven-gill-*`, `quarry-lane`, every lane shot.
- [x] CL6 Verge planting by the land: bracken, foxglove, rosebay, cow parsley's brown skeletons,
  rushes, bleached grass at the foot of the wall and along the open moor's edge. Three levels of
  detail like the hedges.
- [x] CL7 From afar: walls and roadside hedges as a low dark line on the far map, so that a
  lane shows on the hillside before its tile is built and nothing pops in.
- [x] CL8 A cattle grid with a bridle gate beside it where Raven Howe Road leaves enclosed land
  for the moor (a new kind of place, `grid`).
- [x] CL9 Passing places with the white diamond on Raven Gill Lane.
- [ ] CL10 The cost: frames and step time on the moor before and after, within a few percent,
  at every quality level; triangles a tile.

Done 2026-12-03 (CL1 to CL9), with what was found on the way:

- Walled: 47 km of roadside; hedged on a bank: 201 km; 2,400 field gateways (`roadside_census`).
  The walls stand behind the verge, so no road is narrower than it was.
- Raven Howe Road is hedged from the Viaduct Road end, walled through the intakes to the cattle
  grid (Howe Bank Grid, -1715,-989), open above it; Raven Gill Lane is open moor to the pines and
  walled both sides from there to the camp (-2348,-1463 on); two passing places on it
  (-2142,-1375 and -2252,-1416). Keld Lane is hedged, then walled south of -2196,-79.
- Viaduct Road is not a lane (a B road with pavements) and is as it was.
- CL7: the far ridge is two quads a piece; the plan of every lane is made as the far map is
  built (2.9 s over the whole map in a native test, spread over the far tiles).
- [ ] CL10 measured once only with the build machine busy (see the hand-back); to be measured
  again on a quiet machine and on the laptop.

## Not good enough yet

- [ ] CL19 The plants are flat cards lit from above: fine at a trot, stickers when stood beside
  (the bracken on the open moor most of all). They want the hedges' leaf material (wind, light
  through the leaf) and a third card.
- [x] CL20 The roadside wall keeps the fields' rubble texture, which is dark and small-stoned
  for a wall seen this close; a gritstone course texture of its own would lift it. Done
  2026-12-05: `T_WALLING` (`tex/works.rs`), 2.8 by 1.4 m a repeat, courses of 11 to 22 cm,
  stones 20 to 66 cm, paler buff and grey; the body, the cope, the throughs, the tumbled
  stones and the gateways' stoops all use it (the moor's own walls keep `T_RUBBLE`).
- [ ] CL21 A field wall or hedge that meets the road still stops at the verge and does not
  join the roadside wall: a short gap shows at some corners.
- [ ] CL22 The grid is drawn level on the road; where the road has a crossfall the bars sit a
  centimetre or two proud on one side.
- [x] CL23 Forks. Where a lane or track leaves a road at a shallow angle the two carriageways lie
  over each other for tens of metres past the junction (Leazes Gate off Moor Road at Langrigg
  Fields, 8 degrees, story 09's drive down to The Green: "road looks janked"). Scenario
  `country-forks` (`leazes-gate-*`, by day and at night, from the van's camera and from the air);
  `cargo test -p chore_map --release fork_census -- --ignored --nocapture` lists every such
  junction with the tarmac ground left bare round it. Done when the junction's corners follow the
  road's own edges, no tarmac ground shows beside it (`country_forks_leave_no_bare_tarmac`), the
  lane's worn verge stays off the road it leaves, the road's centre line and outer edge line run
  on through the junction, its edge line is broken across the lane's mouth, and no give-way line
  lies out in the road.

## Left for later

- [ ] CL11 A real single-track lane: a road class of its own 3.2 m wide, with passing places
  the traffic uses (it gives way at them). Changes how the traffic drives, so not in this pass.
- [ ] CL12 A sunken lane: the ground itself cut 2 to 3 m down where a lane drops off the moor
  (a `rise` line with a negative height along the road would do it, but it moves the road's
  profile and every golden near it). A candidate: Raven Howe Road's bank, with MR8.
- [ ] CL13 Wall furniture: a step stile and a squeeze stile where a footpath meets a lane, a
  cripple hole here and there, a strand of wire on short posts along a bad length, a gap
  stopped with a hurdle.
- [ ] CL14 Signs of the 1990s on the lanes: a "1:4" triangle at the foot of Raven Howe Road's
  bank and a "25%" at its head, "Unsuitable for motors" at Raven Gill Lane, a cattle-grid
  triangle (generic shapes, no real lettering beyond the words).
- [ ] CL15 A guide stoop and a wayside cross on the moor road (more `wayside` words), a
  cast-iron milepost in the lowland lanes.
- [ ] CL16 A ford with its depth board on a track that crosses a beck; a clapper bridge on a
  footpath.
- [ ] CL17 Surface dressing on the lanes: a texture of their own (chippings drifted to the
  edges, bleeding tar in the wheel tracks, patches, overbanding) in place of the town's tarmac.
  The road tests compare what is drawn by texture, so it wants care.
- [ ] CL18 MR8, the 1-in-4 of Raven Howe Road, is as it was: not touched here.

## Questions for the author

1. Walls right at the tarmac, or behind the verge? They stand behind the 1.5 m verge of a lane
   (where the telephone poles and signs are), 9.3 m apart; nearer would feel more enclosed and
   leave a car less room for a mistake.
2. Should the moor road itself (Viaduct Road, the top of Raven Howe Road) stay open and
   unfenced, as the research says a moor road is, or would you rather it were walled all the
   way to the gate?
3. How broken? About one piece of wall in seven has a tumbled length. More reads as neglect,
   fewer as a model village.
4. Heather in flower and bracken at its height are August's; cow parsley is brown by then. Is
   the game's summer strict about that, or would you like the white of May on the verges too?
5. The cattle grid is drawn level with the road and nothing rattles over it. Should it sound,
   and should the cob refuse it (a horse does: that is what the gate beside it is for)?
6. Would you like a true single-track class of road (CL11) for the moor, with the traffic
   giving way at passing places?

## The author's answers (2026-12-05, as recommended)

1. The walls stay behind the 1.5 m verge, as now.
2. The moor road (Viaduct Road, the top of Raven Howe Road) stays open and unfenced, as the
   research says.
3. About one piece of wall in seven has a tumbled length, as now.
4. The summer is strict August: heather and bracken, no white May cow parsley.
5. Yes: the cattle grid sounds when anything crosses it (a car, a van, a trap: a rattle that
   goes with the wheels' speed), and the cob refuses it. A horse ridden or driven at the grid
   stops and will not cross; the gate beside the grid is the way through (no gate is opened
   anywhere else in the game, so he walks the horse through the side gate).
6. No single-track class for now: CL11 stays deferred.
7. The grid shows on the page's map as a small mark.

The second pass on the walls and the plants (asked for after the first): what reads worst up
close and at driving distance (the cope and the stone's scale, the gaps and gateways, wall ends
at the gateposts, the verge plants' density and variety, the hedges where the lanes leave the
moor). Scenery only, but for the grid of answer 5.

Done 2026-12-05 (the second pass; scenario `country-lanes-close` for the close cameras,
`cattle-grid` for the grid):

- The grid (answers 5 and 7, `core/src/cattle_grid.rs`, a feature of its own): every pair of
  wheels on the bars is heard (`grid<n>` in `main.js`, by speed); his own trap's cob pulls up
  short and will not go on (rule `grid`, the dev menu's switch); pulled up, Space held walks him
  through the gate in a dip to black, and the trap stands beyond. The page's map draws the grid
  as a small barred mark, named on the big map only. The moor ride's way passes 60 m from it
  (`the_ride_to_the_camp_does_not_cross_the_grid`), so `moor-ride` is as it was.
- The wall's stone (CL20 above). The gateways' stoops are squared pillars as deep as the wall's
  head, set against it (no slot of light between), standing a hand over the cope with a
  capstone and the gate's hooks. A tumbled length's stones now lie in the field (they lay in
  the lane: the spill's side was the wrong way round), a few more of them, some at the stub's
  verge side and on it.
- Where a wall takes over from a hedge (or gives way to one) it runs on into the hedge's end:
  no gap of a sampling step between them (Keld Lane at -2196,-79).
- The verge: four more plants in the atlas (knapweed, grasses in seed, spear thistle,
  meadowsweet; the strips are half as deep to make room), each land's mix wider, a plant every
  0.9 m in place of 1 m, sizes from 0.65 to 1.35, standing from the back of the mown verge to
  the wall's or the bank's foot; one in four with a low tuft of grass or heather at the foot,
  nearer the road; bracken and gorse three cards near by; every card darker towards its foot.
  (First 0.8 m and one in two: `moor-lane` cost 2 ms more of GPU time than main, so thinned.)
- The hedges are August's too: the elder in berry, the dog rose in hip, the cow parsley at the
  hedge's foot gone to seed (they were in June's flower, white and pink); the bramble flowers
  and fruits in August and is as it was.

Still not good enough: the plant cards are still lit from above (CL19's leaf material wants
the strips and the plants apart in two textures first: the strips must not sway); the grid is
still a bridle gate a trap could not truly pass (the dip hides it: a wider gate set back into
the wall would be truer).
