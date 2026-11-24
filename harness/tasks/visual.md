# Visual bugs (patrol)

Found by the map patrol (`node patrol.mjs`, `harness/docs/patrol.md`): batch `gpu-1` (WebGPU, 252
locations, 1194 shots) and `gl-1` (WebGL, 30 locations). Shot paths are under
`harness/out/patrol/<batch>/` (not in the repository: re-run the batch or the scenario to get
them); `findings.json` and `report.html` there list every shot of each bug. Each high and medium
task has a scenario that re-shoots just that spot: `node hw.mjs run patrol-<name> --client webgpu`.
Glass in vehicles and the phone box, and the bus station platform, are being fixed elsewhere and
are not listed here.

- [x] **V1 Step and black band where a street meets a junction.** At most estate and country
  T-junctions the carriageway and pavement step by several centimetres where the street ends
  and the junction surface begins, and the vertical face shows as a black band right across the
  road (both clients). `patrol-junction-step` (`gpu-1/shots/107-junction-garth-road-x-ings-road-eye-a.jpg`,
  also `004-...-low`, `036`, `043`, `062`, `074`, `077`, `098`, `108`, `112`, `122`, `124`, `199`, `202`, `203`).
  Likely `town/graph.rs` `node_surface` (junction flat at `gr.node_y`) against `edge_surface` /
  `sections` (street graded to the ground up to its trimmed end). Fixed when: the eye-level and
  low shots of `patrol-junction-step` show one continuous surface with no band or lip, and a
  re-run of `--only junction` shows none either.
  Done: a plain junction was drawn flat at `node_y` while each road ran on following the land to
  where its strip begins, up to 3.5 m off (896 road ends over 5 cm). `town/graph.rs`
  `node_surface` now draws the junction (carriageway fan, corner pavements and kerbs) through
  the height of each road's end, the corners easing from one to the next; a roundabout or turning
  head stays level and its roads are pinned to its height where their strips begin
  (`roads/ground.rs` `Ground::new`, `profile`, which now interpolates by distance along);
  test `every_road_meets_its_junction_level`. After: `harness/out/vfix-after/patrol-junction-step/`
  (before: `harness/out/vfix-before/`).
  Also checked at the two junctions the author found it at in play (scenario
  `patrol-author-junctions`: the Langrigg Road / Moor Road / High Street crossroads by the Turf
  Betting parade, and Kiln Garth's Carr Lane / Church Street / High Street crossroads): level,
  one corner pavement with a kerb face, no seam, the double yellows run on. Two things the
  author saw there are fixed with it: the back edge of every pavement now has a face down under
  the ground (`Gen::skirt`; where the ground beside it lay lower a dark gap showed), and a main
  road's hatched centre strip is two edge lines with thin diagonal bars every 3 m (it was solid
  white blocks 1.5 m by 4 m, which read as oversized give-way bars at junctions). After:
  `harness/out/vfix-after/patrol-author-junctions/`.
- [ ] **V2 Becks stop in sealed trenches; no bridge or culvert where a road crosses.** Skel Beck,
  Whinney Gill and Ings Beck end in closed earth trenches a few metres either side of every road
  over them; the road runs on solid ground with no bridge, parapet or culvert, and Skel Beck never
  reaches the harbour (Beckfoot Bridge and Beck Bridge stand you in the dry trench).
  `patrol-beck-no-bridge` (`gpu-1/shots/020-place-beckfoot-bridge-aerial.jpg`, `034-place-beck-bridge-aerial.jpg`;
  also `106`, `123`, `125`, `159`, `200`, `201`, `216`, `246`, and WebGL `gl-1/shots/005-place-beck-bridge-aerial.jpg`).
  Likely `roads/ground.rs` (beck cut stopped by the road grading) and `town/graph.rs` `bridges`
  (water crossings get no deck or culvert). Fixed when: each beck runs under the road in a
  culvert or under a small bridge with parapets, water continuous, and Skel Beck reaches the basin.
- [ ] **V3 Untextured boxes: plain beige tower blocks and flat panels on terrace gables.** Some
  towers at The Heights are windowless beige boxes beside the textured ones (an aerial camera
  ends up inside one), and terrace end gables on The Front, Gill Head, Cold Keld and Low Ings
  carry a flat beige or terracotta rectangle with a dark band above. Both clients show them (the
  WebGL client draws no far stand-ins), so they are near geometry.
  `patrol-flat-boxes` (`gpu-1/shots/082-edge-langrigg-rows-8-2-eye-b.jpg`, `168-streets-gill-head-21-eye-b.jpg`,
  `178-streets-the-heights-9-eye-b.jpg`, `177-edge-the-heights-9-4-aerial.jpg`; WebGL `gl-1/shots/022-edge-the-heights-9-4-eye-a.jpg`).
  Likely `town.rs` `tower` (blocks built without a facade) and `terrace_row` / `gable_roof` (end
  gable); check `town/graph.rs` `far_tile` / `place_far` in case stand-in boxes leak into the near
  tile. Fixed when: every tower has its facade and no gable carries a flat box in `patrol-flat-boxes`.
- [ ] **V4 Under the bypass bridge: embankments poke through the abutments, a crop field covers Langrigg Road.**
  Looking along Langrigg Road under the Skelby Bypass, green embankment mounds show in front of the
  brick abutments and wing walls and a striped crop-field surface lies over half the carriageway.
  `patrol-bypass-underbridge` (`gpu-1/shots/136-bridge-under-skelby-bypass-x-langrigg-road-eye-a.jpg`).
  Likely `roads/ground.rs` `Deck` (embankment next to the lower road), `town/graph.rs` `bridges` and
  `country` (field polygons not cut by the road under a deck). Fixed when: the road under the deck
  is clear tarmac between clean brick abutments, no grass or field showing through.
- [x] **V5 Jagged paved slab spills across a terrace junction.** In Staithe Bank a large area of
  flags with a stepped outline lies across the mouth of a terrace street, following no kerb.
  `patrol-alley-slab` (`gpu-1/shots/094-streets-staithe-bank-4-eye-a.jpg`). Likely `town/graph.rs`
  `node_surface` (corner fill) or the back alley's `edge_surface` running into the street. Fixed
  when: the junction is tarmac to clean kerb lines and the alley meets it at its own width.
  Done: the slab was the ground (the district's paved ground) coming up through the junction: on
  a slope the ground under a junction, graded to the roads' lines running on into it, stood over
  the junction's flat surface (V1). `town/graph.rs` `node_surface` now draws the carriageway in
  three rings from the middle, each point and each corner kerb point no lower than the ground,
  and `roads/ground.rs` `profile` takes a road inside a plain junction as running straight from
  the junction's drawn middle (`Ground::node_mid`) to its end, so the ground graded to it lies
  under the surface. After: `harness/out/vfix-after/patrol-alley-slab/`, from above
  `harness/out/vfix-after/slab-down/` (a 5 cm sliver of ground still shows at one corner where a
  road's own strip begins).
- [x] **V6 Country A-road and slip-road junctions are shapeless unmarked tarmac blobs.** Where the
  bypass slips join the dual carriageway and where Moor Road meets Raven Howe Road the junction is
  a large irregular apron with no markings, the central reservation simply stops, and a black
  sliver triangle shows at one edge. `patrol-slip-blob` (`gpu-1/shots/130-junction-a-x-skelby-bypass-aerial.jpg`,
  also `139`, `140`, `173`). Likely `town/graph.rs` `node_surface` (the give-way fan for oneway and
  dual arms meeting at shallow angles). Fixed when: slips merge as tapers with edge and lane
  lines, and no black sliver.
  Done (in part: the tapers are V6b): `town/graph.rs` `node_surface` drew nothing round a
  country junction's corners, so the ground showed there, as tarmac in four-metre squares
  (`under_road` counted an A-road's undrawn pavements, and a ground square whose corners agreed
  was one kind all over whatever its middle). Now a country corner is the roads' grass verge,
  `under_road` stops at what an A-road draws, a square whose middle differs is cut along the true
  line, and where slip roads leave or join a dual carriageway its central reservation, kerbs, edge
  lines and lane lines run on through the junction. The black sliver was V1's step. After:
  `harness/out/vfix-after/patrol-slip-blob/` (130, 173, 139), eye level at 139
  `harness/out/vfix-after/v6-139/`.
- [ ] **V6b Slip roads run beside the dual carriageway at their own height, with no taper.** Where
  a slip leaves or joins the bypass the two run side by side for tens of metres as separate roads,
  each graded to its own smoothed line: their verges meet a step apart (a long dark wedge from
  above), and the slip's mouth is a wide apron where the two kerb lines meet at a shallow angle,
  with no nearside edge line or taper marking. `patrol-slip-blob` (`03-139-aerial`),
  `harness/out/vfix-after/v6-139/01-a.png`. Likely `roads/ground.rs` `Ground::new` (grade a
  oneway slip to the dual's height where they run within a corridor of each other) and
  `town/graph.rs` `node_surface` (a merge drawn as a taper with a broken edge line rather than as a
  junction fan). Fixed when: the slip and the dual share one surface along the taper, with lines.
- [x] **V7 Turning-head tarmac spills past its kerb ring.** At the cul-de-sac by Langrigg School
  Field the tarmac under the kerbed semicircle is a larger square running onto the verge and field.
  `patrol-turning-head` (`gpu-1/shots/075-place-langrigg-school-field-aerial.jpg`). Likely
  `town/graph.rs` `node_surface` (turning head patch not clipped to the ring). Fixed when: the
  tarmac stops at the kerb all round.
  Done: not the turning head but the ground under it. `town/graph.rs` `under_road` (the ground is
  tarmac under a road, so grass tufts do not grow through it) measured a point across the nearest
  stretch of road only, so a road ran on as tarmac ground for 22 m past its end, a corridor wide:
  out of every cul-de-sac, a lane's end, a junction's corners. Now a point must be square to some
  stretch of road; past a dead end it is not, and inside a junction only within a road's
  carriageway. After: `harness/out/vfix-after/patrol-turning-head/`.
- [ ] **V8 Harbour basin edge is a staircase of square steps.** The west edge of Skelby Harbour by
  the Coast Road is a run of 4 m square steps of grass bank and water. `patrol-harbour-steps`
  (`gpu-1/shots/020-place-beckfoot-bridge-aerial.jpg`). Likely `town/graph.rs` `water_square` /
  `quay_walls`. Fixed when: the basin has a smooth bank or a quay wall along that side.
- [ ] **V10 Dry-stone wall ends float above falling ground.** Field walls on Howe Lane keep a level
  top and hang in the air where the ground falls away at the lane, cap jutting out; the wall on
  Howe Top is level across the slope. `patrol-wall-float` (`gpu-1/shots/183-road-howe-lane-38-1101-2367-eye-b.jpg`,
  `157-place-howe-top-eye-a.jpg`). Likely `town.rs` `boundary` (kind 5: one height per segment)
  and `town/graph.rs` `country` (walls cut back from the road). Fixed when: walls follow the ground
  and end on it.
- [ ] **V11 Skelby Station is a lone house on a vast concrete apron.** No platform, canopy or track
  beside it; the line ends short of it. `patrol-station` (`gpu-1/shots/148-place-skelby-station-front.jpg`,
  `148-...-aerial.jpg`). Likely `town/places.rs` station builder, `graph.rs` `build_site`. Fixed
  when: a platform with the track alongside, the apron no bigger than a forecourt.
- [ ] **V12 Staithe Steps is a 50 m wide plain of flags.** The path is a flat paved corridor tens of
  metres wide with no steps, walls or rails. `patrol-staithe-steps` (`gpu-1/shots/015-road-staithe-steps-37-27-657-eye-a.jpg`).
  Likely `town/graph.rs` `edge_surface` for `Class::Path` and `roads/layout.rs` plots (nothing laid
  along a path). Fixed when: a path a few metres wide with steps where it climbs, walls or the
  backs of plots either side.
- [ ] **V13 Railway under the bypass: a wing wall crosses the track, sleepers float.** Under the
  bypass a brick wing wall cuts diagonally across the rails and the sleepers lie above the ballast
  (both clients); under the Coast Road bridge the sleepers are sparse and float.
  `patrol-rail-underbridge` (`gpu-1/shots/143-railbridge-under-skelby-bypass-eye-b.jpg`,
  `054-railbridge-under-coast-road-eye-a.jpg`; WebGL `gl-1/shots/018-railbridge-under-skelby-bypass-eye-b.jpg`).
  Likely `town/graph.rs` `bridges` (wing walls square to the upper road, not clear of the line)
  and `rails`. Fixed when: the line runs clear between the abutments on sleepers bedded in ballast.
- [ ] **W1 WebGL: translucent streaky ghost boxes across the sky.** In nearly every WebGL shot the sky
  carries pale, vertically streaked, semi-transparent shapes like tall boxes and roof slopes.
  `patrol-webgl-sky` with `--client webgl` (`gl-1/shots/007-road-coast-road-0-43-1386-eye-a.jpg`,
  `006`, `017`, `022`, `027`). Likely `game/src/backend.rs` (the sky dome's material / draw order
  against depth) or the dome texture the core paints (`render.rs`, `tex.rs`). Fixed when: a clean
  sky on WebGL in that shot and the `smoke` scenario.
- [ ] **W2 WebGL: tarmac reads as rippled water at grazing angles; blocky light patches on roads.**
  From low down the road on WebGL is a field of glossy ripples, eye-level views show bright
  specular sheets, and square lighter patches (shadow texels) lie on the carriageway.
  `patrol-webgl-tarmac` with `--client webgl` (`gl-1/shots/007-road-coast-road-0-43-1386-low.jpg`,
  `011`, `021` low, `030-...-eye-a.jpg`). Likely `game/src/backend.rs` road material (filtering,
  specular) and the shadow settings in `game/src/lib.rs`. Fixed when: the low shot reads as matt
  tarmac like the WebGPU one.
- [ ] **V9 Van floor is one-sided.** A camera that ended under the back of a van sees up into the cab
  through the floor (no downward faces). Only a camera under a vehicle sees it (low chase cameras,
  wrecks on their side). `gpu-1/shots/049-road-north-lane-39-104-1474-low.jpg`. Likely `assets/cars.py`
  (van underbody), `render.rs` `build_car`. Fixed when: the underside is closed from below.
- [ ] **V14 Town roads at night are nearly black between lamps.** At 22:30 long stretches of the
  Coast Road, Church Street and estate streets show almost nothing outside small lamp pools.
  `gpu-1/shots/009-road-coast-road-2-100-391-night.jpg`, `013-place-the-ship-launch-night.jpg`,
  `125-...-night.jpg`. Likely `webgpu/src/lights.rs` (budget, range), `sky.rs` `ambient_night`.
  Fixed when: kerbs, house fronts and the road are readable between lamps on a lit street.
- [ ] **V15 Wet ground reflections: orange "lava" puddles, dark smears under kerbs, ghosted cars.**
  `gpu-1/shots/007-streets-the-front-10-eye-a.jpg`, `014-...-eye-b.jpg`, `069-...-eye-b.jpg`,
  `067-place-the-wagon-and-horses-rain.jpg`. Likely `webgpu/src/surfaces.rs` + `ground.wesl` (SSR),
  TAA in `sky.rs`. Fixed when: puddles reflect brick as brick, no dark band under kerbs, no ghost.
- [x] **V16 Corner pavements at estate junctions are faceted polygons.** `gpu-1/shots/004-streets-whinney-garth-estate-11-eye-a.jpg`,
  `039-junction-beck-lane-x-howe-lane-rain.jpg`. Likely `town/graph.rs` `node_surface` (corner fan
  with few segments). Fixed when: corners are smooth radii.
  Done: `town/graph.rs` `node_surface`: a corner's kerb curve had 8 straight pieces, and the back
  of its pavement, where the pavement was as wide as the kerb's radius or wider (terraces,
  alleys), fell back to the straight line between the two ends, cutting in across the corner.
  Now 15 pieces, and such a back is the sharp corner the two back lines make. Scenario
  `patrol-corner-facets` (new). After: `harness/out/vfix-after/patrol-corner-facets/`.
- [ ] **V17 Field hedges cut back from lanes leave orphan stubs.** `gpu-1/shots/047-road-north-lane-39-350-1387-aerial.jpg`.
  Likely `town/graph.rs` `country` (boundaries trimmed by `off_road`). Fixed when: hedges run to
  the lane verge or end at a gate, no free-standing pieces.
- [ ] **V18 Pasture and greens show a regular grid of brown dots from above.** `gpu-1/shots/047-...-aerial.jpg`,
  `075-...-aerial.jpg`, `117-place-hare-ings-aerial.jpg`. Likely `tex.rs` (grass / pasture) and
  `graph.rs` `ground_cover`. Fixed when: no visible repeat from the 30 m aerial.
- [ ] **V19 Flat roofs of flats, parades and shops are plain untextured beige.** `gpu-1/shots/061-...-aerial.jpg`,
  `064-place-skelby-market-place-aerial.jpg`, `072-...-aerial.jpg`. Likely `town.rs` flat-roof
  builders. Fixed when: roofing felt, edges or plant on the roofs.
- [ ] **V20 Supermarkets turn a blank wall to the road.** `gpu-1/shots/081-place-kwik-valu-front.jpg`,
  `095-place-savemore-supermarket-front.jpg`. Likely `town/places.rs` supermarket (square to the
  map, entrance away from the road). Fixed when: the shop front or car park faces the road.
- [ ] **V21 Blea Rigg Mine: spoil heaps and chimney untextured.** `gpu-1/shots/221-place-blea-rigg-mine-front.jpg`.
  Likely `town/places.rs` `enginehouse`. Fixed when: textured stone and spoil.
- [x] **V22 A loose strip of tarmac lies in the field beside the end of Ings Lane.** Both clients.
  `gpu-1/shots/236-road-ings-lane-43-850-2896-aerial.jpg`, `gl-1/shots/029-...-aerial.jpg`. Likely
  `roads/layout.rs` lanes (an overshoot stub kept) or `graph.rs` `edge_surface`. Fixed when: no
  disconnected piece.
  Done with V7: the loose piece with the jog in it was the tarmac ground `under_road` ran on for
  22 m past the end of Ings Lane. The lane now ends square on its own strip. It still stops 22 m
  short of the generated lane south of it (Keld Green Lane): running it on in `network.txt` re-cut
  the generated lane into a hook and a junction too close to another, so it is left as a dead end.
  Scenario `patrol-ings-lane-stub` (new). After: `harness/out/vfix-after/patrol-ings-lane-stub/`.
- [ ] **V23 The ground beside a pavement lies a step below it.** The ground is graded to the road's
  own height right up to the back of the pavement, which stands a kerb (14 cm) above it, so a
  forecourt, a district's paved ground or a verge meets the pavement's back edge a step down (now
  with a concrete face, `Gen::skirt`, rather than a gap). Seen at Kiln Garth's crossroads
  (`patrol-author-junctions`, `04-kiln-garth-sw-eye`). Likely `roads/ground.rs` `exact` (grade
  beyond a paved road's corridor to the pavement's height; careful that the 4 m lattice does not
  then lift the ground through the carriageway at the kerb). Fixed when: the ground meets the back
  of the pavement level.
- [ ] **V24 Kwik Valu's car park: the district's paved ground comes up through it in jagged
  patches.** Seen from above (`patrol-author-junctions` area; `gpu-1/shots/081-place-kwik-valu-aerial.jpg`
  shows it too). Likely `town/places.rs` supermarket car park drawn flat over ground that
  follows the land. Fixed when: one car park surface.

