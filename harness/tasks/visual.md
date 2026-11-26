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
- [x] **V2 Becks stop in sealed trenches; no bridge or culvert where a road crosses.** Skel Beck,
  Whinney Gill and Ings Beck end in closed earth trenches a few metres either side of every road
  over them; the road runs on solid ground with no bridge, parapet or culvert, and Skel Beck never
  reaches the harbour (Beckfoot Bridge and Beck Bridge stand you in the dry trench).
  `patrol-beck-no-bridge` (`gpu-1/shots/020-place-beckfoot-bridge-aerial.jpg`, `034-place-beck-bridge-aerial.jpg`;
  also `106`, `123`, `125`, `159`, `200`, `201`, `216`, `246`, and WebGL `gl-1/shots/005-place-beck-bridge-aerial.jpg`).
  Likely `roads/ground.rs` (beck cut stopped by the road grading) and `town/graph.rs` `bridges`
  (water crossings get no deck or culvert). Fixed when: each beck runs under the road in a
  culvert or under a small bridge with parapets, water continuous, and Skel Beck reaches the basin.
  **Done.** Cause: `roads/ground.rs` `Ground::exact` graded the ground level across every road's
  corridor, filling the beck's channel there (the cut came back only outside the corridor, "on a
  culvert" nobody built), and `quay_walls` left a 40 m gap round Skel Beck's mouth. Fix: every road
  that crosses a beck off a deck now goes over on a small stone bridge (`ground::BeckSpan`, found
  by `beck_spans` where the channel is more than 0.5 m under the road): the grading skips the
  channel there so bed, banks and water run on under the road, the deck is ground to anyone on it
  (`ground::span_y`, in `height`), and `graph::beck_bridges` draws the slab, a stone parapet with a
  coping each side (solid) and the abutments. Skel Beck now runs under the Coast Road into the
  basin. Test: `becks_have_one_level_across_and_never_rise_downstream` checks every crossing has a
  bridge with water under it and that Skel Beck is wet all the way into the harbour. After:
  `out/webgpu/patrol-beck-no-bridge/01-020-aerial.png`, `02-034-aerial.png`.
- [x] **V3 Untextured boxes: plain beige tower blocks and flat panels on terrace gables.** Done:
  they were the far map's stand-ins (`graph::far_tile`), which are drawn whether or not the tile
  is loaded and so must lie inside the real building, and did not: a plot of flats always got a
  30 m box 24 by 18, which round a 3-4 storey deck-access slab (two in five plots of flats) is a
  windowless beige tower, and a cottage's or guest house's box was centred on its own width while
  the builder starts at the plot's left end, so it stood 0.1 m out of the end gable, with the
  roof box as the dark band over it (the roof boxes also poked out of the hipped ends of every
  pair of semis). Now `far_tile` uses the builder's own frame (left end of the frontage, inset,
  `shift`), the flats' stand-in is the block or slab actually built (`flats_on`, shared with
  `build_plot`), and the roofs are the real roof's pitch half a metre lower (`far_roof`). After:
  `harness/out/webgpu/patrol-flat-boxes/` (`02-168-eye-b`, `04-178-eye-b`, `05-heights-overview`).
  Original task: Some
  towers at The Heights are windowless beige boxes beside the textured ones (an aerial camera
  ends up inside one), and terrace end gables on The Front, Gill Head, Cold Keld and Low Ings
  carry a flat beige or terracotta rectangle with a dark band above. Both clients show them (the
  WebGL client draws no far stand-ins), so they are near geometry.
  `patrol-flat-boxes` (`gpu-1/shots/082-edge-langrigg-rows-8-2-eye-b.jpg`, `168-streets-gill-head-21-eye-b.jpg`,
  `178-streets-the-heights-9-eye-b.jpg`, `177-edge-the-heights-9-4-aerial.jpg`; WebGL `gl-1/shots/022-edge-the-heights-9-4-eye-a.jpg`).
  Likely `town.rs` `tower` (blocks built without a facade) and `terrace_row` / `gable_roof` (end
  gable); check `town/graph.rs` `far_tile` / `place_far` in case stand-in boxes leak into the near
  tile. Fixed when: every tower has its facade and no gable carries a flat box in `patrol-flat-boxes`.
- [x] **V4 Under the bypass bridge: embankments poke through the abutments, a crop field covers Langrigg Road.**
  Looking along Langrigg Road under the Skelby Bypass, green embankment mounds show in front of the
  brick abutments and wing walls and a striped crop-field surface lies over half the carriageway.
  `patrol-bypass-underbridge` (`gpu-1/shots/136-bridge-under-skelby-bypass-x-langrigg-road-eye-a.jpg`).
  Likely `roads/ground.rs` `Deck` (embankment next to the lower road), `town/graph.rs` `bridges` and
  `country` (field polygons not cut by the road under a deck). Fixed when: the road under the deck
  is clear tarmac between clean brick abutments, no grass or field showing through.
  **Done.** Cause: `roads/ground.rs` `Ground::exact` left the ground under a bridge ungraded only
  where the nearest point of the road over was within the span measured along that road, so near
  the abutments (and right along a skew crossing) the embankment's grading came out over the road
  below; and the far map's 40 m ground squares (`graph::far_ground_graph`, 1.6 m under the true
  ground) spanned from the top of the embankment to the road and stood over it, in the field's
  crop. Fix: `Deck::clear` and `Ground::under_deck`: the way under a bridge is the strip of its
  clear width either side of the road (or line) below, and the embankments stop square to it; a
  ground square cut by that line is drawn as its two pieces with a step between
  (`graph::abutment_square`, `ground::land` answers the same); the far ground is on the 4 m lattice
  by bridges; `under_road` finds the road below under a deck (tarmac, not field), and
  `ground_cover` makes any country ground standing 1.2 m over the land grass (an embankment's side
  beside the road below was in crop rows, its nearest road being that lower one). Test: the bypass
  bridge test walks Langrigg Road under the deck to the back of its pavements. After:
  `out/webgpu/patrol-bypass-underbridge/01-136-eye-a.png`.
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
- [x] **V8 Harbour basin edge is a staircase of square steps.** The west edge of Skelby Harbour by
  the Coast Road is a run of 4 m square steps of grass bank and water. `patrol-harbour-steps`
  (`gpu-1/shots/020-place-beckfoot-bridge-aerial.jpg`). Likely `town/graph.rs` `water_square` /
  `quay_walls`. Fixed when: the basin has a smooth bank or a quay wall along that side.
  **Done.** Cause: `town/graph.rs` `quay_walls` left out the wall wherever the point 3 m inland
  belonged to a beck's level, which reaches 21 m from its line over the banks
  (`Ground::beck_at`), so the west side of the basin had no wall for 40 m round Skel Beck's mouth
  and the 4 m ground and water squares showed as steps. Fix: the wall is left out only where the
  beck's channel is actually under its water (and, with V2, the beck now comes in there under the
  Coast Road). After: `out/webgpu/patrol-harbour-steps/01-020-aerial.png`.
- [x] **V10 Dry-stone wall ends float above falling ground.** Field walls on Howe Lane keep a level
  top and hang in the air where the ground falls away at the lane, cap jutting out; the wall on
  Howe Top is level across the slope. `patrol-wall-float` (`gpu-1/shots/183-road-howe-lane-38-1101-2367-eye-b.jpg`,
  `157-place-howe-top-eye-a.jpg`). Likely `town.rs` `boundary` (kind 5: one height per segment)
  and `town/graph.rs` `country` (walls cut back from the road). Fixed when: walls follow the ground
  and end on it.
  **Done.** Cause: `town.rs` `boundary` drew a wall's faces and capping in 8 m pieces each straight
  between the ground at its ends (`gwall`), standing on it with nothing below, and open at the
  ends; where the ground fell in between (a lane's cutting, the slope of Howe Top) the wall hung
  over it. Fix: dry-stone walls (kind 5) go in 2 m pieces, 0.3 m into the ground, with closed
  ends (`gwall_step`). After: `out/webgpu/patrol-wall-float/01-183-eye-b.png`, `02-157-eye-a.png`.
  Left over: field walls are cut back from a lane by whole pieces in `graph::country` (V17's
  hedges are the same code), so a wall can stop up to 4 m short of the verge with no gatepost.
- [x] **V11 Skelby Station is a lone house on a vast concrete apron.** Done: `build_site` built
  the station as a pub (`pub_house`, "THE COBLE" on it) on the paved 64 m square every site gets
  plus a second concrete square, and nothing knew the line was there. Now `town/station.rs`
  builds it from the end of the nearest `rail`: the track (shingle ballast, concrete sleepers,
  rails) runs on from the line's drawn end to buffer stops 10 m short of Moor Road, a 4.8 m
  platform along it on the site's side (brick face, white coping, yellow line, flags, a ramp at
  the road end), a canopy on green columns with a valance, the station building at the road end
  (brick under slate, doors and windows to the platform, "SKELBY STATION" over the door to the
  forecourt, steps down), running-in boards, platform lamps, a bench, palisade fencing behind the
  platform, along the far side of the line and across behind the buffers, and a tarmac forecourt
  off the road with a lamp and a taxi, and at the country end a ramp off the platform down to a
  boarded foot crossing over the line (a gate in the far fence, a STOP LOOK LISTEN board; a
  terminus with one platform has no call for a footbridge). The rest of the site is grass and is walked at ground
  level (`graph::site_unpaved`); the crowd waits on the forecourt (`station_spots`). After:
  `harness/out/webgpu/patrol-station/` (`02-148-aerial`, `03-station-above`,
  `04-station-platform`, `05-station-across`, `06-station-forecourt`, `07-station-crossing`,
  `08-station-crossing-above`). What is left is V23.
  Original task: No platform, canopy or track
  beside it; the line ends short of it. `patrol-station` (`gpu-1/shots/148-place-skelby-station-front.jpg`,
  `148-...-aerial.jpg`). Likely `town/places.rs` station builder, `graph.rs` `build_site`. Fixed
  when: a platform with the track alongside, the apron no bigger than a forecourt.
- [x] **V12 Staithe Steps is a 50 m wide plain of flags.** Done: nothing was laid along a footpath
  (`layout::plot_kind` and `plots` skipped `Class::Path`), so the 2 m path ran down the middle
  of the gap the terraces grid left for it, all of it the district's concrete. Now a path through
  the terraces gets terraced houses facing it on both sides behind little walled front gardens
  with grass and a flagged path to the door (`build_plot`, `terrace_garden`, the yard 2.2 m
  shorter), and the path itself (`graph::path_surface`) has a stone edging and is stepped
  wherever it climbs (level treads at the ground's height rounded up to whole 12 cm risers, so
  they meet across tiles; a walled flight where steeper than 1 in 12); a park's railings no
  longer run across it (`areas` looks along the whole piece). After:
  `harness/out/webgpu/patrol-staithe-steps/` (`01-015-eye-a`, `02-015-aerial`, `05-steps-up`).
  Original task: The path is a flat paved corridor tens of
  metres wide with no steps, walls or rails. `patrol-staithe-steps` (`gpu-1/shots/015-road-staithe-steps-37-27-657-eye-a.jpg`).
  Likely `town/graph.rs` `edge_surface` for `Class::Path` and `roads/layout.rs` plots (nothing laid
  along a path). Fixed when: a path a few metres wide with steps where it climbs, walls or the
  backs of plots either side.
- [x] **V13 Railway under the bypass: a wing wall crosses the track, sleepers float.** Under the
  bypass a brick wing wall cuts diagonally across the rails and the sleepers lie above the ballast
  (both clients); under the Coast Road bridge the sleepers are sparse and float.
  `patrol-rail-underbridge` (`gpu-1/shots/143-railbridge-under-skelby-bypass-eye-b.jpg`,
  `054-railbridge-under-coast-road-eye-a.jpg`; WebGL `gl-1/shots/018-railbridge-under-skelby-bypass-eye-b.jpg`).
  Likely `town/graph.rs` `bridges` (wing walls square to the upper road, not clear of the line)
  and `rails`. Fixed when: the line runs clear between the abutments on sleepers bedded in ballast.
  **Done.** Cause: `town/graph.rs` `bridges` built each abutment square to the road over it at
  the span's end, with 9 m wing walls along that road, so at a skew crossing (the bypass meets the
  line at about 35 degrees) the abutment and a wing wall ran across the track; and `rails` drew
  flat strips (ballast at 0.12 m, sleepers at 0.2 m, rails at 0.26 m over the ground at the
  4 m points) with no thickness. Fix: the abutments stand along the road or line below at its
  clear width (`Deck::clear`), their wing walls go on along that line as long as the embankment
  stands over the ground in front, and are solid; the track is a ballast bed at the highest
  ground under it with shoulders down into the ground, sleepers (boxes) bedded in it every
  metre, and rails standing on them. After: `out/webgpu/patrol-rail-underbridge/01-143-eye-b.png`,
  `02-054-eye-a.png`.
- [ ] **W1 WebGL: translucent streaky ghost boxes across the sky.** In nearly every WebGL shot the sky
  carries pale, vertically streaked, semi-transparent shapes like tall boxes and roof slopes.
  `patrol-webgl-sky` with `--client webgl` (`gl-1/shots/007-road-coast-road-0-43-1386-eye-a.jpg`,
  `006`, `017`, `022`, `027`). Likely `game/src/backend.rs` (the sky dome's material / draw order
  against depth) or the dome texture the core paints (`render.rs`, `tex.rs`). Fixed when: a clean
  sky on WebGL in that shot and the `smoke` scenario.
- [x] **W2 WebGL: tarmac reads as rippled water at grazing angles; blocky light patches on roads.**
  From low down the road on WebGL is a field of glossy ripples, eye-level views show bright
  specular sheets, and square lighter patches (shadow texels) lie on the carriageway.
  `patrol-webgl-tarmac` with `--client webgl` (`gl-1/shots/007-road-coast-road-0-43-1386-low.jpg`,
  `011`, `021` low, `030-...-eye-a.jpg`). Likely `game/src/backend.rs` road material (filtering,
  specular) and the shadow settings in `game/src/lib.rs`. Fixed when: the low shot reads as matt
  tarmac like the WebGPU one.
  Done: the WebGL client bound every generated texture's flat roughness (0.5 for tarmac, under a
  normal map of strength 3.5) and ignored the per-texel roughness map the WebGPU client uses
  (tarmac ~0.9). `backend.rs` `Backend::new` now binds that map as the roughness texture. The
  "light patches" were the same gloss: a specular sheet of sky inside the house shadows, not
  shadow texels; with the road matt the shadows are solid (the CSM settings were not the cause).
  After: `out/patrol-webgl-tarmac/01-007-low.png`, `02-030-eye-a.png` (scenario extended with the
  030 eye-level view and 011 low).
- [ ] **V9 Van floor is one-sided.** A camera that ended under the back of a van sees up into the cab
  through the floor (no downward faces). Only a camera under a vehicle sees it (low chase cameras,
  wrecks on their side). `gpu-1/shots/049-road-north-lane-39-104-1474-low.jpg`. Likely `assets/cars.py`
  (van underbody), `render.rs` `build_car`. Fixed when: the underside is closed from below.
  Found (not fixed): the underside is closed. The van's (and every car's) underside faces down at
  0.31 m and the WebGPU client draws vehicle atlases from both sides (`mats.rs` `make_shipped`);
  test `render::tests::every_car_is_closed_from_below` checks it for all eight. The patrol's low
  camera is 0.4 m up, and the van's floor is at 0.35 m (`assets/cars.py`: the floor sits a few
  centimetres over the underside, at the wheels' hub height), so that camera was inside the cab,
  above the floor: what it saw was the cab from within. Twin down-facing faces were tried and
  dropped (they z-fight on the double-sided WebGPU materials). What is left is a model question:
  a van's load floor ought to be ~0.55 m up with the underside ~0.2 m (`cars.py` `floor_h` and the
  body's bottom for the van, a re-bake), or the patrol's low view could stay out of vehicles.
  Repro: `patrol-van-floor` (a van parked on Hare Ings, cameras under it at 0.22 and 0.4 m).
- [x] **V14 Town roads at night are nearly black between lamps.** At 22:30 long stretches of the
  Coast Road, Church Street and estate streets show almost nothing outside small lamp pools.
  `gpu-1/shots/009-road-coast-road-2-100-391-night.jpg`, `013-place-the-ship-launch-night.jpg`,
  `125-...-night.jpg`. Likely `webgpu/src/lights.rs` (budget, range), `sky.rs` `ambient_night`.
  Fixed when: kerbs, house fronts and the road are readable between lamps on a lit street.
  Done: mostly there were no lamps. `town/graph.rs` put one every fifth 6 m step, counted afresh
  from each junction, so a stretch under ~45 m between junctions (a terrace grid, and the Coast
  Road and other main roads through one) got none. `lamp_spots` now spaces them about 30 m by
  length with at least one a stretch, on alternate sides, also where a road runs along a district
  edge with houses either hand; the far stand-ins use the same spots. `webgpu/src/lights.rs`: a
  lamp's range 30 -> 40 m and its cone 0.75/1.38 -> 1.0/1.45 rad, so neighbouring pools meet.
  No change to exposure, tonemapping or the ambient fill. Repro `patrol-night-roads`; after:
  `out/webgpu/patrol-night-roads/`.
- [x] **V15 Wet ground reflections: orange "lava" puddles, dark smears under kerbs, ghosted cars.**
  `gpu-1/shots/007-streets-the-front-10-eye-a.jpg`, `014-...-eye-b.jpg`, `069-...-eye-b.jpg`,
  `067-place-the-wagon-and-horses-rain.jpg`. Likely `webgpu/src/surfaces.rs` + `ground.wesl` (SSR),
  TAA in `sky.rs`. Fixed when: puddles reflect brick as brick, no dark band under kerbs, no ghost.
  Done: `ground.wesl` swapped the sky's reflection for the scene's with Schlick's Fresnel at full
  strength, but the lighting had added the sky with Bevy's split-sum term times the ambient
  occlusion's specular occlusion. Where the occlusion dimmed it (near kerbs, walls, everywhere a
  little) more sky was taken away than had been put there: the blue went below zero and was
  clipped, leaving the brick's red as "lava" (measured: puddle R/B ~34 in linear against the
  wall's ~3.5) and the road by the kerbs dark. The swap now uses the same term
  (`F_AB`, `calculate_F0_dielectric`, `specular_occlusion`). Also (`reflect.wesl`): a hit on a
  surface that does not face the ray is refused (normal prepass), and wet ground looks its hit up
  where it was last frame by the motion vectors (`mirror_scene_late`), so a passing car is not
  mirrored a frame behind itself; the ground's march thickness is a third of `ssr_thick`
  (`surfaces.rs` `GROUND_THICK`; water unchanged). Note the default `wet` is 0.3, so puddles show by
  day. Repro `patrol-wet-puddles`; after: `out/webgpu/patrol-wet-puddles/`.
- [x] **V16 Corner pavements at estate junctions are faceted polygons.** `gpu-1/shots/004-streets-whinney-garth-estate-11-eye-a.jpg`,
  `039-junction-beck-lane-x-howe-lane-rain.jpg`. Likely `town/graph.rs` `node_surface` (corner fan
  with few segments). Fixed when: corners are smooth radii.
  Done: `town/graph.rs` `node_surface`: a corner's kerb curve had 8 straight pieces, and the back
  of its pavement, where the pavement was as wide as the kerb's radius or wider (terraces,
  alleys), fell back to the straight line between the two ends, cutting in across the corner.
  Now 15 pieces, and such a back is the sharp corner the two back lines make. Scenario
  `patrol-corner-facets` (new). After: `harness/out/vfix-after/patrol-corner-facets/`.
- [x] **V17 Field hedges cut back from lanes leave orphan stubs.** `gpu-1/shots/047-road-north-lane-39-350-1387-aerial.jpg`.
  Likely `town/graph.rs` `country` (boundaries trimmed by `off_road`). Fixed when: hedges run to
  the lane verge or end at a gate, no free-standing pieces.
  Done: `country` dropped whole 8 m pieces whose middle was near a road and always one more for the
  gate, leaving lone pieces between the gap and the lane. `boundary_runs` now finds where a
  boundary may stand (every 2 m, its ends to 25 cm), so a hedge or wall runs to the verge, puts a
  4 m gate only where 6 m stand either side, and drops a length under 6 m joined to neither
  corner. Repro `patrol-fields-above`; after: `out/webgpu/patrol-fields-above/01-047-aerial.png`.
- [x] **V18 Pasture and greens show a regular grid of brown dots from above.** `gpu-1/shots/047-...-aerial.jpg`,
  `075-...-aerial.jpg`, `117-place-hare-ings-aerial.jpg`. Likely `tex.rs` (grass / pasture) and
  `graph.rs` `ground_cover`. Fixed when: no visible repeat from the 30 m aerial.
  Done: the `T_GRASS` tile (`tex.rs` `grass`, 5 m) had dark "worn muddy patches" where its noise
  was low: the same spots in every repeat. Taken out, and the tile's light/dark spread narrowed.
  After: `out/webgpu/patrol-fields-above/02-075-aerial.png`, `03-117-aerial.png`.
- [x] **V19 Flat roofs of flats, parades and shops are plain untextured beige.** Done: the felt
  was there, but the "parapet" over it was one solid box the size of the whole roof
  (`parade0`, `deck_flats0`, the bus station's office, the school; `garage_row0`'s sat flush
  with the felt and fought it). Now `Gen::flat_roof` lays the felt inside a coping of four
  strips, and `roof_plant` puts soil-vent pipes, cowled extracts and on a long roof a rendered
  tank room on it; the parades' flats have chimney stacks on their party walls. After:
  `harness/out/webgpu/patrol-flat-roofs/` (all three). `gpu-1/shots/061-...-aerial.jpg`,
  `064-place-skelby-market-place-aerial.jpg`, `072-...-aerial.jpg`. Likely `town.rs` flat-roof
  builders. Fixed when: roofing felt, edges or plant on the roofs.
- [x] **V20 Supermarkets turn a blank wall to the road.** Done: `town::supermarket` built the shop
  in a frame that always faced south (`F::new(.., 1)`), whichever side its road was. Now it is
  built in the site's own frame: the car park (three rows of bays, lamps, trolleys) between the
  road and the shop, the shop at the back facing it and the road with its glazed front, an
  entrance canopy, a trolley shelter and the place's name on a red board over the roof; the
  facade's fascia says "OPEN 7 DAYS" rather than another shop's name. After:
  `harness/out/webgpu/patrol-supermarket/` (all four). `gpu-1/shots/081-place-kwik-valu-front.jpg`,
  `095-place-savemore-supermarket-front.jpg`. Likely `town/places.rs` supermarket (square to the
  map, entrance away from the road). Fixed when: the shop front or car park faces the road.
- [x] **V21 Blea Rigg Mine: spoil heaps and chimney untextured.** Done: `places::engine_house`
  drew the stack as a palette-coloured tube and the heaps as palette balls. Now the stack is
  rubble stone (`T_STONE`, as the engine house) on a square plinth with a string course and a
  brick top (`Gen::shaft`), and the heaps are rough domes of shale and stone (`T_BANK`) sunk into
  the ground (`Gen::heap`). After: `harness/out/webgpu/patrol-mine/` (both).
  `gpu-1/shots/221-place-blea-rigg-mine-front.jpg`.
  Likely `town/places.rs` `enginehouse`. Fixed when: textured stone and spoil.
- [x] **V22 A loose strip of tarmac lies in the field beside the end of Ings Lane.** Both clients.
  `gpu-1/shots/236-road-ings-lane-43-850-2896-aerial.jpg`, `gl-1/shots/029-...-aerial.jpg`. Likely
  `roads/layout.rs` lanes (an overshoot stub kept) or `graph.rs` `edge_surface`. Fixed when: no
  disconnected piece.
- [ ] **V23 Skelby Station: what V11 left.** The station now has its track, platform, canopy,
  building, boards, lamps, fences and forecourt (`town/station.rs`, scenario `patrol-station`).
  Still to do: (1) a train: a two-car diesel unit stood at the platform part of the day, and now
  and then one arriving or leaving (it would need the line drawn properly first: `graph::rails`
  draws each authored segment as one flat quad, hundreds of metres long, with two sleepers, V13);
  (2) people on the platform (`crowd::place_spots` puts them on the forecourt, because the
  crowd test and `collide_circle` take the platform's collider for a wall); (3) the forecourt has
  no dropped kerb or bellmouth from Moor Road, and the same goes for the supermarkets' car parks
  (the site's kerb runs right round); (4) a signal at the platform end and a lamp hut, and lit
  windows after dark (the far map has the building and platform as plain boxes,
  `station_far`); (5) the station is a terminus with one platform and a barrow crossing: if the line is ever
  run on north again, a second platform and a footbridge. Fixed
  when: `patrol-station` shows a train at the platform in its morning shot and waiting
  passengers on the platform.
- [ ] **V2b The small beck bridges are plain slabs, and nobody can go under one.** (Left from V2,
  a design job.) `graph::beck_bridges` builds every road-over-beck crossing alike: a flat stone
  slab 0.45 m deep, plain parapets, square abutments, whatever the road (a country lane, the A-road
  at Beckfoot, The Front, whose slab clears the water by only 0.15 m because the beck's level is
  held 0.6 m under the road there). The span runs as far as the channel is 0.5 m under the road,
  so a skew crossing gets a long bridge. The deck is the ground over the whole span
  (`ground::span_y`), so to a man wading down the beck the ground under the bridge is the deck
  (what that does to him has not been tried), and the water under it is not water to the
  simulation (`water_y`). Wanted: a stone arch for the old
  lanes and town streets, a concrete box culvert with headwalls for the narrow gills under the
  A-roads, spans set by the channel's width, not its banks; and the way under open to a wader.
  `patrol-beck-no-bridge`; `node patrol.mjs --only beck`. Fixed when: the crossings look like
  the kind of road they carry, and the `beck` scenario can wade under one.
- [x] **V24 Back yards: broken yard walls and coal houses, open lean-tos, people through the walls.**
  Behind the High Street parade on Coble Row (Kiln Garth) the last yard of the row had no wall on
  its open side, its coal house stood clear of the walls with no collider (a passer-by walked in
  and through it), the walls were hollow slabs with unjoined copings; along the terrace alleys the
  sculleries' lean-tos floated over their walls. Done: `town.rs` `yard_wall` (closed, coped,
  solid, butting), `scullery` (gables to the roof line, flashing, fascia), `yard_gate` (planked
  door in a frame); `town/graph.rs` `row_neighbours`/`yard_ends` (one shared wall, rows closed at
  their ends), the coal house built into the corner and solid; `world.rs` `Cell::spill` (a wall
  over a tile's edge is solid from the next tile too); `sim/people.rs` `steer_clear` (walkers go
  round walls). Scenario `backyards` (`humans_in_walls == 0`).
  Done with V7: the loose piece with the jog in it was the tarmac ground `under_road` ran on for
  22 m past the end of Ings Lane. The lane now ends square on its own strip. It still stops 22 m
  short of the generated lane south of it (Keld Green Lane): running it on in `network.txt` re-cut
  the generated lane into a hook and a junction too close to another, so it is left as a dead end.
  Scenario `patrol-ings-lane-stub` (new). After: `harness/out/vfix-after/patrol-ings-lane-stub/`.
- [ ] **V25 The ground beside a pavement lies a step below it.** The ground is graded to the road's
  own height right up to the back of the pavement, which stands a kerb (14 cm) above it, so a
  forecourt, a district's paved ground or a verge meets the pavement's back edge a step down (now
  with a concrete face, `Gen::skirt`, rather than a gap). Seen at Kiln Garth's crossroads
  (`patrol-author-junctions`, `04-kiln-garth-sw-eye`). Likely `roads/ground.rs` `exact` (grade
  beyond a paved road's corridor to the pavement's height; careful that the 4 m lattice does not
  then lift the ground through the carriageway at the kerb). Fixed when: the ground meets the back
  of the pavement level.
- [ ] **V26 Kwik Valu's car park: the district's paved ground comes up through it in jagged
  patches.** Seen from above (`patrol-author-junctions` area; `gpu-1/shots/081-place-kwik-valu-aerial.jpg`
  shows it too). Likely `town/places.rs` supermarket car park drawn flat over ground that
  follows the land. Fixed when: one car park surface.
- [x] **V27 Parked cars' tyres sink into the pavement and the kerb.** From the author, 01-out's
  stop-and-search by Whinney Garth Shops: a parked hatchback's rear tyre disappears into the kerb
  and the flags, the body level at road height. Measured (`kerb_wheels_stand_on_what_is_under_them`,
  every wheel of every kerb car in Staithe Bank, Kiln Garth, Whinney Garth Estate and the town
  centre rayed against the tiles' triangles): every kerb car sat 4-5 cm into what is drawn
  (median -4.8 cm), and 83 wheels stood in a kerb's face, sunk up to 19 cm.
  Cause: a kerb car was posed on the ground height plus a fixed perch (+5 cm, roll PAVE_Y / 1.45),
  but the tiles draw the carriageway a skin (4 cm) and the pavement a kerb (14 cm) above the road's
  profile; and its line across the road ignored where its tyres fall: vans on the streets had
  their kerb-side tyres in the kerb's face, 4x4s and wrecks turned from vans on the terraces their
  road-side ones, and a pub's paved site laid over the end of a street sank others.
  Done: `parking::rest_pose` fits each untouched kerb car's height, pitch and roll by least squares
  to the drawn surface (`town::drawn_road_y`) under its four treads (wheels read from the model),
  and both clients pose it by that (`Car::rest`, `render::car_frame`); a wreck sits on its rims,
  each flat tyre a little different. `fit_line` keeps every tread 2 cm clear of the kerb line and
  the outer one clear of the back of the pavement (a van on a street goes two up on the kerb, or
  the spot stays empty), a spot on a bend where a tread would still cross a kerb is left empty,
  and none where a place's paved site runs over the road. Now every wheel is within -2.0..+0.6 cm
  (median -0.7) and none is on a kerb's face. Shots (WebGPU, same steps before and after):
  `out/webgpu/vfix-wheels-before/`, `out/webgpu/vfix-wheels/` (the author's hatchback low at the kerb, Milbank Street's terrace, a
  wreck).
- [x] **V28 Parked cars vanish as he drives the gry's trap past them.** From the author, the cob
  job ("Someone's chored the gry") on Whinney Lane: a parked hatchback and a saloon gone between
  two shots, in plain view. Cause: a kerb car kept 6 m plus half its length clear of any job's
  vehicle, and that took away cars already standing, so the trap he drove cleared every kerb it
  came near. Done: a job's vehicle clears its room once, when it is put down; while he drives it,
  none; and an untouched kerb car is otherwise taken away (too far, on a scene's mark, beside a
  job's vehicle) only when the camera is off it (`Sim::in_sight`). Snapshot `parked_seen`,
  `cars_gone_in_sight` (expected 0 in `job-gry`, which now drives on past the kerbs, and `parked`).


- [x] **V29 Kerb cars hit at Back Staithe Street's dead end on some seeds.** After integration A
  (town P24 sends traffic out of dead ends; parked V27/V28), `kerb_cars_come_and_go…` still fails on
  seeds 14 and 15 of 16: a car turning round in the dead end of Back Staithe Street hits kerb cars.
  The town branch alone failed 6 of 16; the parked branch alone none. Fixed when: all 16 seeds pass
  and no kerb car is hit by traffic turning in a dead end.
  (2026-11-25, townsfolk: with the slower pram and trolley walkers the test's own seed hit it too,
  a Mini pushing on (`Ai::ignore`) in the dead end into a Hatch at -93, -673. A car pushing past
  what holds it up now still stops for a kerb car square ahead of it (`sim/cars.rs`); the test
  passes again. The 16-seed sweep has not been re-run.)
  **Done** (2026-11-26): the sweep is now a test, `kerb_cars_are_not_hit_on_any_of_sixteen_seeds`
  (`sim/parking/tests.rs`, ignored for its 70 s: `cargo test -p chore_core --release kerb_cars_are
  -- --ignored`; `KERB_SEEDS=a-b` sweeps others, `KERB_DEBUG=1` prints who was near each car
  that woke). With the townsfolk change above (a car pushing past what holds it up still stops
  for a kerb car square ahead), seeds 0-15 hit none, nor do 16-63: the cause was `Ai::ignore`
  letting a car turning in the dead end push on into the parked cars; nothing more to change.
- [x] **V30 The police car's light bar throws a white wedge of light up the house wall at night.**
  The GPU probe's estate-night shot (Keld Road at 22:00, a police car beside his hatchback:
  `node gpu/gpuprobe.mjs`, spot `estate-night`), `harness/out/gpu/base720/shots/estate-night.png`:
  a hard-edged white wedge or shaft rises from the light bar up the wall of the house behind. It
  is there both before and after the GPU quick wins (GP2-GP6, GP18), so it does not come from the
  colour grade. Fixed when: the light bar glows and flashes without a wedge or shaft on nearby
  walls.
  Done (2026-11-26). The wedge was not the light bar: with `gfx head_lm 0` it went and with
  `gfx blue_lm 0` it stayed. It was the police car's own headlamps, nosed up to the garden fence
  2-3 m from the house: a spot light is a round cone with no cut-off along its top, so aimed along
  the road (0.07 down, 0.55 rad to its edge) it lit the wall as high above the lamps as below,
  to the eaves. `webgpu/src/lights.rs` now aims a pair of headlamps 0.09 lower and narrower
  (0.16 / 0.40 rad), so the top of the cone is about 15 degrees over the level: on the wall a
  soft pool under the sills; along the road the beam still reaches (`chase-night`). The bar
  itself was rebuilt as a late-90s British one (`assets/cars.py` `x_cop`, `assets/CARS.md`):
  long, low and straight, a black base 15 mm clear of the roof on rubber feet that stand on the
  crowned roof with straps to the door frames, a blue lens over each half, a white box with
  POLICE ahead and behind, rounded end caps; police car and carrier both rebaked. Seen in the
  probe's steps (`estate-night`), in day and night close-ups of both with the lights flashing,
  and in a pursuit after dark.

- [x] **V31 Trees stand on the railway line across Langby Moor.** Seen by the author in play
  (2026-11-25), driving off the Coast Road west of HMP North Sands: a mature tree's trunk stands
  between the rails, with more trees overhanging the track. The tree scatter (`town/dress.rs` /
  the countryside's woods) doesn't keep clear of the rail corridor (`town/rail.rs`). Not urgent:
  if the line is meant to be disused it could stay overgrown, but then it should read as abandoned
  (rust, weeds between the sleepers, no trains), and no trunk should stand between the rails
  where trains run. Fixed when: no tree trunk within ~3 m of a running line's centre (a test over
  all tiles), and a shot down the line at Langby Moor shows a clear cutting, or the line is
  deliberately dressed as disused.
  **Done** (2026-11-26). Trains: none run anywhere in the game yet, but both lines are running
  lines as drawn (`network.txt`: the Skelby and Moors Line to Skelby Station, where V23 plans a
  train; the Beckfoot Branch is the coast line turning down to the works; the closed stretch north
  of the station is Viaduct Road), so the line across Langby Moor (the Beckfoot Branch west of
  HMP North Sands) is kept clear rather than dressed as abandoned. Cause: nothing that plants a
  tree (the woods' ten-metre scatter, hedgerow trees, parks, sites) or a field boundary looked
  for the railway: along both lines 1460 trees, 220 within 8 m of the track's middle and 86 with
  their trunk within 3 m (between the rails at -1224,-1212, -1172,2528 ...). Now `Gen::tree_kind`
  plants none within `RAIL_TREE_CLEAR` (8 m: the bed, the cess and a crown's overhang) of a line
  (`Layout::rail_dist`), field hedges and walls stop `RAIL_HEDGE_CLEAR` (4.5 m) short of it, and
  the far stand-in's wood blobs keep 12 m off. Test `no_tree_stands_on_the_railway` (every tile
  along both lines: 1237 trees, none nearer than 8 m). Shots `mapfix` (WebGPU):
  `v31-langby-moor-along`, `v31-langby-moor-above` (the wood stands back, the hedges stop at
  the line), `v31-howe-bank-along`.

- [x] **V32 The garage doors are flat untextured panels.** Seen by the author in play
  (2026-11-25) on the gry job's garage court on Beck Drive, Whinney Garth Estate: "Need some
  material on those garage doors": grey, green and blue boxes stood on the brick. Done: a
  generated atlas of sixteen doors (`T_GARAGE_DOOR`, `core/src/tex/garage.rs`): steel up-and-over
  doors pressed with horizontal ribs, vertical ribs or vertical grooves in faded council greens,
  greys, blues, a red and browns, chipped, rusting up from the bottom edge and down from the
  handle, dented and kicked, three numbered by hand and two tagged; a bare rusted one and two
  timber side-hung pairs. The relief is in the height field (normal map) and rust, wood, the lock
  and spray paint have roughness of their own. `Gen::garage_front` builds the front of both kinds
  of block (the estates' courts, `garages`; the row behind an estate parade, `garage_row0`):
  brick piers and a course over each opening, the door set 0.1 m back between brick reveals, a
  T-handle (or a padlock) as geometry; each door is picked by a hash of where it stands, never
  the same twice side by side. Scenario `garages` (the three Beck Drive courts, the first the
  gry job's, wide, close and after dark; Larch Walk; the row behind Whinney Garth Shops).
- [x] **V33 Grass meets paving in a saw-tooth edge, seen from above at an angle.** From the author
  (2026-11-25), 03's offer by Whinney Garth Shops (Garbo's "Hay and scrap" close-up): where the
  grass strip between Garth Road's pavement and the shops' paved site meets the paving, the edge
  reads as a jagged saw-tooth, not a straight kerb line. Investigated (talkcam): the ground is cut
  straight there. The cover sampled every 0.25 m changes on one straight line (the site's east
  side, 1.3 degrees off the 4 m lattice, `mixed_ground` cuts it), a shot straight down
  (`photo -88.5 9 39 -89.5 0 43` after `tp -86 45`) shows both edges of the strip straight, and so
  does a low shot along it (`photo -84 1.2 44 -92 0 44`). Only from above at an angle
  (`photo -86.56 2.6 39.96 -88.5 1.0 42.6`, or the cut's own close-up) does the edge turn to
  teeth: the grass texture's relief (its normal map has hard-edged raised patches, lit as little
  terraces with dark pits) and the tufts (`webgpu/src/grass.rs`, cards up to ~0.4 m wide placed
  anywhere in a grass triangle, so those near its edge hang over the paving) make the edge
  ragged. Likely `core/src/tex.rs` `grass()` (softer, smaller relief) or the normal map
  `tools/maps` makes from it, and `grass.rs` (keep a tuft's card inside the grass: narrow it to
  its distance from an edge the grass shares with no other grass triangle). Fixed when: the same
  angled shot shows the grass meeting the paving along a straight line, the tufts stopping at it.
  **Done** (2026-11-26). Relief: `tex::grass` (and the pasture's `field_tile`, which had the same)
  drew its height a hash a texel (0.4-0.8 at a normal strength of 2.5), hard-edged pits and
  plateaus; now soft, fine blades (smooth value noise two by four texels) over a gentle swell at
  1.2, biased level everywhere rather than faded at the edge (the ground's triangles carry no
  distance to an edge to fade by). Tufts: `grass.rs` finds where a tile's grass stops
  (`grass_edges`: each side of a grass triangle, in quarters, beyond which no other grass
  triangle lies, so the seam where the ground's grass runs under a verge's is not an edge) and
  narrows each tuft's card to its distance from that edge less 6 cm, leaving out any narrower
  than 5 cm; the random stream is drawn the same, so tufts away from an edge are where they were.
  A tile is rebuilt when its neighbours' grass changes. Shots `mapfix` (WebGPU):
  `v33-garbo-angle` (the task's angled shot: both edges of the strip straight, tufts stopping at
  the kerb and the paving), `v33-garbo-down`, `v33-garbo-low`, `v33-garth-road-verge`,
  `v33-green-lawn`; `story-03-graft`.
- [x] **V34 Kwik Valu's doors are two black slabs, its windows a house's.** The author: "Better
  doors on Kwik Valu." Done: `town/superstore.rs` (the supermarket builder, moved out of
  `town.rs`) builds the entrance as automatic sliding doors: two glass leaves in brushed
  aluminium with stop strips and "AUTOMATIC DOOR" stickers, fixed panes either side ("MIND THE
  DOORS"), the transom and its sensor with a red light, a coir mat outside and in, and a lit
  lobby behind (trolleys, the newspaper stand, the notice board, the store through the inner
  doorway). The leaves are `meshgen::Slider`s that `render/doors.rs` slides open when the
  player or anybody on foot is within 3.2 m. The windows are two new slots
  (`tex/superstore.rs`: the store behind the glass, strip lights, aisle signs, shelving runs end
  on, a chiller; "2 FOR £1", "BREAD 39p", "LAGER 4 PACK £3.49", a made-up "STAR DRAW" lottery
  card) in place of `F_SUPER`'s curtained house windows; lit after dark. Savemore is built by the
  same builder. After: `harness/out/webgpu/supermarket-doors/` (all).
- [x] **V35 Jagged paving over the road by the Drovers Arms, and the pub a blank brick box.** The
  author's screenshot from a trap at Carr Lane's junction (Carr Lane Estate): the pub's paved site
  met the tarmac in a ragged outline, lobes and loose grey triangles of paving lying in what read
  as the road, its markings cut off; and the pub a big gable with chimneys and nothing else.
  **Done.** The "road" was the pub's car park: `graph::site_paving` paved the whole site at 0.10 m
  over the ground and the builder laid the car park's tarmac at 0.115 m on a grid of its own over
  it, so on bending ground the two crossed and the paving came up through the tarmac in blobs
  and shards over the bay lines (the same under every site's car park, garden, green and
  playground). Now (`town/sitepave.rs`) what a site's builder lays with `top` is kept and the
  site is paved only round it; where a street comes onto a site (St Hilda's, the Wagon and Horses,
  Savemore, Whinney Garth Shops, the Drovers Arms, Langrigg School, The Miners Arms) the paving
  and every surface of the builder's are cut along the back of the pavement square by square (the
  true line, as the ground's cover is), not left in a staircase of whole 2 m squares, and the kerb
  round the square stops where the road comes on. The gable was the side of the house to the car
  park, which faced it with bare brick: the pubs (`town/pubs.rs`) now have the bar's windows and a
  door under a fascia with the name to the road, to the car park and to the beer garden, a window
  on each floor of the far gable with a faded painted sign and some soot, a sign hung from a
  bracket over the pavement and another on the post by the road, each painted from the name (a
  drover and his beast, a wagon, a miner's lamp and pick, a ship), lit windows and a lamp on the
  sign at night. The Drovers Arms' beer garden (`garden.rs`, `render/telly.rs`) has picnic benches
  with the empties and an ashtray, an outdoor screen under a lean-to with an original match on
  it (made-up sides of the town's villages, the score bug, GOAL), drinkers with pints watching it
  who cheer or groan at a goal (`gesture::PINT`, `CHEER`, `GROAN`), the crowd and commentary and
  a cheer on the page, afternoons and evenings. Tests `no_site_paving_lies_in_a_carriageway`,
  `garden::tests`; shots `sitepave` (WebGPU).

## Sweep 1 (2026-11-26)

Found by a full WebGPU patrol (batch `sweep1`: 262 locations, 1243 shots, at `175c09a`) and the
close-in scenarios (`landmarks districts shopfronts stadium sitepave supermarket-doors veg night
townsfolk strays parked driving quarry map-aerial docks`; `story-01-out story-04-the-old-man
story-06-market-day story-09-the-exchange story-12-home days`), on the build machine in slot
`patrol`. Shots and the report are in `eggbox/cag-work/patrol/harness/out/patrol/sweep1/` there
(`report.html`, `sheets/`, `evidence/`); the summary is `harness/tasks/sweep1.md`. A patrol
repro: `node patrol.mjs --repro sweep1 <location> <view> > scenarios/patrol-<name>.hw`. Each task
has a size (S/M/L) and a priority (High: every player sees it; Med; Low: polish).

### Roads, rail and street furniture

- [x] **V36 Traffic signals show red, amber and green all at once.** Done: `core/src/signals.rs`
  runs each signalled junction's UK cycle (red, red and amber, green, amber; 17 s green, 3 s
  amber, 2 s red all round with the next group's red and amber; the pair of arms that run on
  through each other one group, the rest the other), offset by where the junction is, on the
  simulation's clock. The tile's heads keep only the model's dark lenses; `render/signals.rs`
  puts a lit face in front of the lens that is on, near the camera. The traffic keeps to it
  (`Sim::stop_line`: it slows to the new solid stop line on red, and on amber when it can
  stop, and stands there without ever "pushing on"; at signals it no longer gives way by rank,
  nor to cars held at a red). Tests `signals_run_the_uk_cycle_and_the_crossing_roads_take_turns`,
  `the_traffic_stops_at_red_and_goes_on_green` (0 of 13 went over the line on red, 15 stood at
  it); snapshot `signal`; scenario `signals` (day and night: one lamp per head).
  Was: Every signal head has its Every signal head has its
  three lenses glowing together, by day and at night: there is no phase. Every signalled junction
  in the town centre (High Street x Carr Lane x Church Street, -640, -556; Moor Road x High Street,
  -880, -560; High Street x Staithe Bank, -320, -552). Repro: `--repro sweep1
  signals-high-street-x-carr-lane-x-church-street night` (`sweep1/shots/065-...-night.jpg`, also
  `065-...-eye-a`, `083-...-eye-a`). Likely `core/src/town/furniture.rs` `signal_head` (three
  static `glow` lenses baked into the tile); the phase would come from the junction's control in
  the sim and be posed in `render.rs` (or the lenses become nodes the client lights). Fixed when:
  one aspect lit per head, the crossing roads' heads opposite, and the night shot shows one colour
  per head. Size M. Priority **High**.
- [x] **V37 Level crossings have no barriers, signs or lights; the track lies on a slab over the
  road.** Done: `signals::crossings` finds every road below an A-road that crosses a `rail` line
  (Beck Lane, Howe Lane, Mine Road); `town/graph/lxing.rs` builds automatic half barriers there:
  dark rubber panels flush with the carriageway and the pavements or verges, the rails' heads
  and flangeways in them; the ballast stops at the road and the track sinks to road level over
  the last 9 m (`graph::rails`); on each approach a solid stop line, the lines along the road
  stopping short of it and starting again beyond; the barrier machine and its red-and-white
  boom on the left; a light unit each side (two red lamps on a black backboard with a white
  edge, an amber under them, "STOP WHEN LIGHTS SHOW"); and the red triangle with the gate over
  a "LEVEL CROSSING" plate 45 to 60 m back. There are no trains, so a crossing closes for the
  harness command `crossing [seconds]` (the hook a train would call, `Closings::close`): amber,
  the reds flashing in turn, the booms down, held, up, lights out (`render/signals.rs`); the
  traffic stops at the lines. Tests `the_level_crossings_are_where_the_lanes_cross_the_lines`,
  `every_level_crossing_has_its_barriers_lights_and_signs`,
  `a_closing_runs_amber_reds_booms_down_and_up`; snapshot `crossing`, `crossing_boom`,
  `crossings_closed_cars`; scenario `signals`, `landmarks` (`beck-lane-level-crossing`). No
  "KEEP CROSSING CLEAR" or yellow box: no junction is near enough to any of the three to queue
  back over it. Was: Where a road crosses the Beckfoot Branch or the Skelby and Moors Line the track runs
  across the carriageway on its raised ballast bed, sleepers standing proud of the tarmac, and the
  lane lines and hatching run straight through; no half barriers or gates, no flashing lights, no
  warning signs on the approaches, no crossing panels (Beck Lane, -900, -1200; Howe Lane, -1064,
  -1630; Mine Road, -1253, 914). Repro, closer than the patrol's:
  `node hw.mjs do "hud off; time 11; seed 4390; tp -884.5 -1176.9 -2.92; wait 3; photo -897 1.6
  -1190 -900 0.5 -1200; wait 0.8; shot close; photo -905 6 -1192 -900 0 -1200; wait 0.6; shot above"`
  (`sweep1/evidence/verify1-01-crossing-close.jpg`, `-02-crossing-above.jpg`; patrol `037`, `041`,
  `158` aerial). Likely `core/src/town/graph.rs` `rails` (flush panels where the line is in a
  carriageway, the ballast stopped at the kerb lines) and `town/furniture.rs` (barriers, lights,
  warning signs; the road markings stopped short). Fixed when: the road is level across the
  rails with panels between them, barriers and lights each side and signs on the approaches, at
  all three. Size M. Priority **High**.
- [x] **V40 A lamp column stands in the railway cutting under the bypass.** Done: lamps, signs,
  name plates, fingerposts, shop boards (`signs::off_carriageway`) and telephone poles
  (`furniture::pole_spots`) keep 4 m off the railway's middle and out of the way kept clear
  under any bridge (`signals::off_railway`); the bypass lamp in the cutting is gone. Test
  `nothing_beside_the_roads_stands_on_the_railway_or_under_a_bridge`; scenario `signals`
  (`rail-under-bypass`). (The hedge that runs on through the cutting under the deck in the same
  shot is a field boundary, not street furniture: left for its own task.) Was: Under the Skelby
  Bypass bridge over the Skelby and Moors Line (-1310, 251) a bypass lamp column rises from the
  ballast beside the rails into the soffit. Repro: `--repro sweep1 railbridge-under-skelby-bypass
  eye-a` (`sweep1/shots/143-...-eye-a.jpg`, `-low.jpg`). Likely `core/src/town/graph.rs`
  `lamp_spots` / `lamp_to` (a dual's lamp stood on the ground where the road is on a deck; skip
  spots on a deck span or stand them on the deck). Fixed when: no lamp, post or sign foot under any
  deck (a test over the bridges), and the shot shows a clear cutting. Size S. Priority Med.
- [ ] **V53 The roundabout advance sign is blank.** On the Skelby Bypass approaching the Coast Road
  x South Road roundabout (30, 640) the green map-type sign shows the junction symbol but no
  destinations. Repro: `--repro sweep1 roundabout-coast-road-x-south-road-x-skelby-bypass eye-b`
  (`sweep1/shots/176-...-eye-b.jpg`). Likely `core/src/town/furniture.rs` `road_sign("primary")`
  and the Signs atlas (paint the arms' destinations, as the fingerposts have them). Fixed when:
  each arm names where it goes. Size S. Priority Low.
  Left open (sweep 1 moor pass): the sign is one Blender-built part (`assets/furniture.py`
  `sign_primary`) shared by every advance sign; naming each arm means painting per-junction text
  into an atlas cell and mapping it onto the face, as the fingerposts do: size M.

### Buildings and places

- [x] **V38 Every farm is the same blank barn and a town terrace pair on a concrete square.** All
  eight farms (Howe Farm -1090, -1500; Ings Farm -680, 700; High Rigg -1720, -180; Carr House
  -1050, 720; Nab Farm -120, 590; Gill Head -2200, -880; Low Carr -1650, -500; Cold Keld -2440,
  700) are the same three things: a long corrugated shed with no door, opening or window (its
  long side a blank wall to the road), a pair of terraced town houses as the farmhouse, and one
  car on a bare concrete square; no muck heap, bales, tractor, trailer, gate, dog or hens. The
  copy-paste reads straight away across the map. Repro: `--repro sweep1 place-howe-farm front`
  (`sweep1/shots/040-...-front.jpg`, `-aerial.jpg`; `132`, `147`, `243` front). Likely
  `core/src/town/graph.rs` `build_site` `"farm"` arm (`g.terrace_row`, `g.shed`); `town.rs`
  `shed`. Fixed when: a detached farmhouse, a barn with a big opening (or a Dutch barn with bales)
  and a door, yard clutter, and no two farms alike (hash on the place). Size M. Priority **High**.
  Done: `core/src/town/farm.rs` builds a farmstead round each of the nine yards from a plan drawn
  on the farm's name (`farm::plan`): one of four detached farmhouses (double-fronted stone under
  slate; rendered under pantiles with a glazed lean-to porch; stone with a lower kitchen wing;
  a longhouse with its byre in line), porch, chimneys, sash or casement windows with dressed
  sills and lintels, a walled garden, the washing out; a steel portal barn of bales or a stone
  cart shed of arches; a silage clamp under black sheeting and tyres; by kind a dairy's parlour
  and bulk tank on stands (and a churn stand at the lane end), a sheep farm's hurdle pens and
  stock trailer, or an arable farm's grain store and auger; a Dutch barn of hay; a slurry tank
  or feed silos; mud, puddles, an open gate at the mouth and a field gate in the side wall; an
  old tractor, a trailer, a quad, a Land Rover-style pickup, wrapped bales, a muck heap, rusting
  machinery in nettles, a collie (the stray dogs' running dog standing, in a new black-and-white coat,
  `T_COLLIE`, assets/hound.py) and hens' houses where eggs are sold; the farm's name board at the
  lane end, some with a second board (eggs, logs, hay). Anything outside the yard stands only
  clear of the roads and water (`farm::blocks`); no hedge, wood or flock runs into a farmstead
  (`farm::in_farmstead`); stand-ins in `place_far`; small things near by only (`Parts::near`,
  out to `render::NEAR_LOD`). Scenario `farms` (every farm front, eye level, back, its board).
- [x] **V39 The stadium car park's cars are coloured boxes.** In Beck Lane Ground's car park the
  parked cars are two stacked cuboids with box wheels in six flat colours, next to the real car
  models on Beckfoot Road. Repro: scenario `stadium` `05-away-end-and-car-park`; patrol `--repro
  sweep1 road-beckfoot-road-27-607-1089 aerial` (`030`, `031` aerial). Likely
  `core/src/town/stadium.rs` `car_park` (the `cuboid_m` cars). Fixed when: the bays use the
  parked-car models (`parking`, as the supermarkets' do) or are left empty. Size S. Priority Med.
  Done: `stadium::car_park` no longer builds the box cars or their colliders; a bay picked by the
  hash of where it is (16 in 100, was 22: the cars are real now, and two side by side are thinned
  by the simulation's 5 m rule) puts a spot in `Cell::parked`, nose in to the line it shares with
  the row behind, which the simulation makes one of the town's own parked cars, as the
  supermarkets' and the quarry's are: the Blender models in their paint, solid to drive into, and
  stealable.
- [x] **V43 Copy-paste on facades: TO LET bay after bay, the same "NE" tag on every tower base.**
  `F_SHOP_UP_B` carries a red TO LET board and is the back of every parade bay and every
  deck-flat bay and one front bay in three, so a parade shows a row of identical red boards
  (Whinney Garth Shops, -125, 40; Howe Bank Parade, -760, -1285; the High Street);
  `F_TOWER_BASE` paints the same "NE" tag on every ground-floor bay of a tower, so each tower
  shows "NE NE" side by side (The Heights, -990, -795). Repro: `--repro sweep1
  place-whinney-garth-shops front` (`105`), `--repro sweep1 edge-the-heights-9-3 eye-a` (`212`,
  `214`); scenario `shopfronts` `12-parade-wide`. Likely `core/src/tex.rs` `shop_upper`,
  `tower_base` (board-less and tag-less variants) and `core/src/town.rs` `parade0`, `deck_flats0`,
  `tower0` (pick by hash: at most one board a row, one tag a block). Fixed when: no two
  neighbouring bays carry the same board or tag. Size S. Priority Med. Done: the boards and the
  tags are no longer painted into facade slots but are pictures of their own in a new generated
  atlas at the end of the slots, `T_DECALS` (`core/src/tex/decals.rs`, cut out): sixteen agents'
  boards (TO LET, FOR SALE, SHOP TO LET, OFFICES TO LET, FLAT TO LET, LET, SOLD, UNDER OFFER in
  three layouts and a dozen colours, for made-up agents named after Skelby's own places or
  invented partnerships: Skelby Lettings, Staithe Estates, Howe Bank Lets, Beckfoot Homes,
  Braithwaite & Coe, Gowland Hepple, Kirkup Dobson, Carr & Moorey, Beecroft & Son) and
  thirty-two pieces of graffiti (throw-ups, chrome pieces, joined-up tags with drips, block
  letters with drop shadows, felt-tip messages like "TEZ WOZ ERE" and "KEV 4 SHAZ"; short
  made-up names, no real writer or crew, nothing offensive), some fresh, some faded and wearing
  through. `F_SHOP_UP_B` lost its board (it keeps the buff brick and the lit window),
  `F_TOWER_BASE` its tag, `F_IND` its "DAZ", the empty shop (`F_SHOP_SHUT`) its fascia's TO LET (a ghost of the old
  name now) and its two shutter tags. `town.rs`: `Gen::decal`, `agent_board` (a board on a 2 cm
  backing), `graffiti`; everything picked by `spot_key`, a hash of where it is, never by an
  index: a parade gets at most one board over its flats (more likely the longer it is, none when
  it has an empty shop), an empty shop a SHOP or OFFICES board on its fascia and up to two
  different tags on its shutter, and a tower block tags on about a third of its ground-floor bays
  round all four sides, never two bays side by side (round the corner too), never the same tag
  twice on a block (`tower_tags`). The industrial unit (`F_IND`) painted the same "DAZ" on every
  unit of every shed (and the farms' barns): gone from the texture, and a tag on the brick of
  about one unit in three instead, never the same as its neighbour's, none on a farm's barn
  (`shed0`). The flats over a parade take the buff brick by where each is,
  not every third bay. Fewer empty shops: the estates' list had two in fifteen, the second is the
  charity shop now (44 empty of 685 fronts in the town). The same front twice side by side: a
  single shop's left-hand neighbour is now found across a short gap or a bend (`graph::row_shop`),
  where rows had been counted as two and four pairs stood side by side (two kebab shops, two
  Cheggs, two Cedar Grills, two empty shops); test `no_shop_front_twice_side_by_side` builds the
  town and finds none. The match-day fans (V55's "identical kit"): each fan's look is picked by
  where their spot is (`Sim::fan_look`), one in four in the club's shirt and one in ten in the
  away side's, the rest in their own clothes over the ten passers-by's models (and so their faces
  and skin), at heights of their own, and nobody dressed as a fan within 4.5 m already is (it was
  one in three in the same shirt and shorts, from the game's random numbers). Goldens: atlas 1
  and 2 re-blessed, `T_DECALS` and `T_BURNT` added at the end; tiles the heights, howe bank
  estate, whinney garth shops, market place and st hilda's church near (far as they were).
- [x] **V44 Place-name boards and street plates are in a dot-matrix bitmap font.** Done: every
  sign lettered in geometry (`Gen::sign`: street plates, fingerposts, the town sign, bus flags, name
  boards, the landmarks' fascias, the Gazette bills) is now drawn in a stroke font of its own,
  `core/src/signfont.rs`: a road-sign sans (Transport-like) built as smooth flat ink, mitred corners,
  bevelled points, square ends, curves in 12-degree steps, in place of a quad per 5 x 7 pixel; the
  name boards in the same face with slab serifs (`Face::Serif`), as a signwriter paints them.
  Plates and boards keep their size (and so who walks round them). The painted shop fronts keep the
  5 x 7 face in their textures, its lowercase `q` redrawn (`p` turned over). Scenarios `signs`,
  `landmarks`, `shopfronts`. The green
  boards naming places ("Whinney Garth Shops", "Howe Bank Parade", "Staithe Fisheries", "Howe Hill
  Cemetery", "Pigeon Bank Allotments", "St Hilda's Church") and the street plates ("OPAL ROW")
  are lettered in a blocky pixel face that reads as an LED display or a debug label, not a 1998
  sign (the Gazette A-board uses it too). Repro: `--repro sweep1 place-whinney-garth-shops front`
  (`105`), `place-howe-bank-parade front` (`211`), `place-bank-top-gardens eye-a` (`093`). Likely
  `core/src/town/signs.rs` (boards, plates) and the text painter in `core/src/tex.rs`. Fixed
  when: plates in a road-sign sans, boards in a painted face, smooth at 3 m. Size M. Priority Med.
- [x] **V45 The walls on the moor tops are oversized ashlar over a bare brick footing.** At Blea
  Rigg Top (-1500, 780) and Howe Top (-1560, -1240) the wall is dressed blocks about half a metre
  long in neat courses, and where the ground falls away a red brick face shows under it. Repro:
  `--repro sweep1 place-blea-rigg-top eye-a` (`157`), `place-howe-top low` (`224`). Likely
  `core/src/town/places.rs` `moor_top` (the wall's texture and footing) or `town.rs` `plinth`
  (the 5 m brick face under a facade on falling ground). Fixed when: rough dry-stone at the scale
  of the field walls, its footing stone and in the ground. Size S. Priority Med.
  Done: `town/drystone.rs`, a dry-stone wall built on the ground metre by metre (no `lifted`
  block, so no brick `plinth`): gritstone rubble in rough courses of every depth (`T_RUBBLE`,
  `tex/works.rs`, 2 m by 1.2 m, moss low down and in the joints, lichen on the faces), battered
  from 0.68 m at the foot to 0.4 m at the top and sunk 35 cm, coping stones on edge each its own
  thickness, height and lean (some mossy), and a tumbled length (by where the wall is) down to a
  ragged stub with its stones spilled on the heather. `places::trig` builds a 14.5 m wall with a
  shelter off it (on The Quarry's summit only the old windbreak's 6 m and its leg). After:
  `harness/out/webgpu/landmarks/27-trig-point.png`.
- [x] **V47 The gas works and the power station are plain untextured volumes.** Beckfoot Gas Works
  (-520, -1160): a flat sage-green gasholder drum and a plain red shed; Skelby Power Station (-40,
  -1090): flat pale cooling towers and a plain brown chimney tube, close up from the road. Repro:
  `--repro sweep1 place-beckfoot-gas-works front` (`028`), `place-skelby-power-station front`
  (`056`). Likely `core/src/town/graph.rs` `"gasworks"` (`Gen::gas_holder`) and the power
  station's builder in `town/places.rs`. Fixed when: the holder has its guide frame and rusty
  panels, the towers weathered concrete with streaks, the stack banded. Size M. Priority Med.
  Done: `town/works.rs` (fictional, no names on either). Gas works: a column-guided holder, the
  outer lift up to its cup and the bell above it in riveted plate (`T_HOLDER`: faded green, rust
  bleeding from the seams), a domed crown with handrail and vent, sixteen laced lattice standards
  on the tank wall with three tiers of girders, X-bracing in every bay and rollers on each lift;
  two mains on sleepers with valves (body, spindle, red handwheel) to a brick governor house, the
  outlet into the ground, a vent stack; the palisade with its gate on the road side. Power
  station: the towers on 30 pairs of raked legs over the pond kerb, the shell in weathered
  concrete (`T_TOWER`: lift lines, rain streaks, algae) with 28 rings (fewer showed the low sun's
  terminator as a sawtooth), a lip, red lights; the chimney tapering with red/white bands under a
  sooty top, a gallery and lights at 30 m and the top; a brick turbine hall with tall mullioned
  windows in stone surrounds and a roller door, the clad boiler house with a glazing band, the
  flue to the chimney; the coal stock, transfer tower and conveyor gallery on trestles; the
  switchyard: three transformers, four gantries with insulators and isolators, busbars, a pylon
  with the lines up to its arms; the palisade. Towers and chimney where the far stand-ins are.
  After: `landmarks/31-power-station.png`, `32-gas-works.png`.
- [x] **V42 "Cheggs family bakers" is one letter off a real bakery chain.** The takeaway front
  (`F_CHEGGS`: brown board, cream script edged in gold, wheatsheaves) reads as the North East's
  best-known high-street bakery with one letter changed; CLAUDE.md asks for no borrowed names or
  logos. Flagged for the author to decide (the parody may be meant). On the High Street, town
  centre and Kiln Garth parades. Repro: scenario `shopfronts` `11-cheggs`, `15-cheggs-board`.
  `core/src/tex/fronts.rs` `cheggs`, `town/shopfronts.rs`. Fixed when: kept on purpose, or given
  a name of its own. Size S. Priority **High** (a decision). **Decided (the author, 2026-11-26):
  the name stays, "Cheggs" is a deliberate parody.** The look was checked against the real
  chain's trade dress so that only the name winks at it: theirs is a navy fascia with a white and
  orange lowercase wordmark (and before that a traditional face beside a block of small squares);
  Cheggs is a chocolate-brown board, its capitalised name hand-lettered in cream edged in gold,
  wheatsheaves at the ends, a brown and cream blind: none of their colours, no lowercase
  wordmark, no square device. Nothing changed. (Note for whoever comes next: the window's "steak
  bake" ticket is a generic bakery word, not their product's styling; keep the board off navy
  and orange.)

### Ground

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

### Vehicles and HUD

- [x] **V41 Wrecks are featureless black silhouettes.** A wrecked kerb car is solid black: no
  panels, glass holes, rust or burnt paint, so it reads as a missing material (Milbank Street,
  Staithe Bank). Repro: scenario `parked` `12-wreck-close`. Likely `core/src/render.rs` (the
  wreck's tint) and `webgpu/src/mats.rs` (a burnt finish: rust, grey primer, scorched edges, high
  roughness). Fixed when: the wreck shows its body lines and a burnt finish in that shot. Size S.
  Priority Med. Done: a generated burnt finish at the end of the slots, `T_BURNT`
  (`core/src/tex/decals.rs` `burnt_tile`: soot near black, rust from dark brown to orange in
  patches and runs, the paint burnt back to grey primer and zinc in places with scorched brown
  round it, a roughness of its own per texel). The client's `Mat::Burnt` (`webgpu/src/mats.rs`)
  was the car's atlas times near black; it is now that finish on the model's own unwrap, over the
  model's own normal map and occlusion, so the panels, arches, lamp holes and door shuts read
  (no glass, no lamps, on its rims as before). And one kerb wreck in three, picked by where it
  stands (`parking::KerbSpot::bricks`, `Car::bricks`), has had its wheels taken too: it stands
  at its height on stacks of house bricks laid crosswise under each hub (`render/cars.rs`
  `brick_stacks`); shoved off them it is down on its sills. `kerb_wheels_stand_on_what_is_under_them`
  lets a car on bricks stand at its own height.
- [x] **V48 The speedometer reads km/h.** Done: the HUD's speedo shows mph (`hud_json` `mph`,
  `app::MPH`; `index.html` `#spd`), the page gives job and marker distances in yards and miles
  (`fmtDist`), and the snapshot keeps `car_kmh` for the scenarios with a new `car_mph` beside it.
  The fingerposts were already in miles and the limit roundels read 30 (mph); there is no
  speeding or speed-camera logic. The sim stays in metres and m/s. A 1998 British car's speedo is in mph. Repro: scenario
  `driving` `01-chase-cam` ("158 km/h"). `executor-wasm/main.js` (`h.kmh`), `index.html` `#spd`;
  the snapshot can keep `car_kmh`. Fixed when: the HUD shows mph. Size S. Priority Med.

### Characters and animals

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

### Polish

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

### Harness

- [x] **V52 `landmarks` "station" shoots the bus station, from inside a wall.** `placecam 0 55 10 3
  station` matches Skelby Bus Station, and the camera lands in a building
  (`sweep1/evidence/verify1-03-station-placecam.jpg`). `harness/scenarios/landmarks.hw`: name
  `skelby station`. Fixed when: `25-station` shows the railway station. Size S. Priority Low.
  Done: `landmarks.hw` names `skelby station`; `25-station` shows the railway station.

Not re-checked in sweep 1: V29 (a traffic test, not a picture), V30, V31 (the patrol has no shot
at Langby Moor), V33. The playthrough items named for this pass (horses at The Green, Seam Row
pop-in) are not open in `playthrough.md` (P16 and P23 are done) and were not looked for.
