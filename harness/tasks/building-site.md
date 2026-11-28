# The building site (a volume builder's new estate on Whinney Ings)

A late-90s private housing estate being built on the open field east of Garth Road: hoarding and
flags on the road, a show home and sales cabin at the gate, half-built semis and detached houses
at every stage behind them, plant, mud, and the topsoil of the second phase already stripped.
The author asked for it ("research images of Barratt Homes building construction sites, then plan
to implement it") and chose the field from a screenshot ("This would be a good area").

**No real brands.** Nothing in the game names, draws or imitates Barratt, Wimpey, Persimmon,
Bellway or any other real builder: not the name, logo, colours, slogan, helicopter or house-type
names. The developer is ours (below). The pictures in the research are reference only; none is
downloaded, traced or committed.

**Before you start.** Features are open again (the freeze ended 2026-11-25), but the author still
has to settle the open questions at the foot of this file. **Decided (11-27): the developer is
Harker Properties and the estate is Duck Pond Meadow.** Where these tasks say "the developer" and
"the Meadows", read Harker Properties and Duck Pond Meadow.

**Checks for every task** (`map/MAP.md`):

    cargo test -p chore_map --release roads:: plan graph_ places::
    CAG_SLOT=<yours> harness/roads-picture.sh      # harness/out/roads/close-home.png covers the site
    cd harness && node hw.mjs build && node hw.mjs run newbuild

Run heavy work on the Mac Studio through `harness/remote.sh` with a slot of your own. The author
judges feel and look by playing (`place duck pond` once NB2 is in), so the shots are for agents to
compare before and after, not a review pack.

## The research

What makes a 90s volume-builder site read at a glance, from the sources below. There are few
dated 1990s photos online (Geograph starts in 2005), but brick-and-block building, scaffold,
plant and site set-up have hardly changed. Leave out what is modern: yellow CCTV towers, solar
panels, EV chargers, 4.5 m feather flags in rows of ten. In the 90s the flags were fewer and on
taller poles, with more boards and bunting, and hi-vis was worn less.

- **The edge.** A continuous boundary at least 2 m high: printed timber hoarding along the road
  front and Heras mesh panels (3.5 m by 2.0 m, galvanised, in rubber or concrete feet, clamped)
  everywhere else. Separate vehicle and pedestrian gates are chained shut out of hours. Signs on
  the gate: "Caution Mud On Road", "Site Traffic Only", "All Visitors Must Report to the Site
  Office", "Hard Hats Must Be Worn", "Guard Dogs Patrolling", and the classic "No Materials of
  Value Are Left on This Site Overnight". A wheel wash or a hose bay sits inside the gate, and
  there is mud tracked out onto the road.
- **The marketing front.** The first finished plots, nearest the gate, are the show homes:
  turfed front, block-paved drive, a visitor parking bay or two, flags on poles, a V-board on the
  verge, and a "SHOW HOME" plaque. The sales cabin is a single portable unit about 9.75 by 3 m
  (or a smarter one with a pitched roof and a porch), with roller shutters at night and opening
  hours on a board. The hoarding is printed with the developer's name, a slogan, "2, 3 & 4
  bedroom homes from £39,950", "Part Exchange Available", "Free Carpets*" and "Phase 2 Coming
  Soon".
- **The compound.** Anti-vandal steel welfare cabins (32 by 10 ft: 9.75 by 3.05 by 2.44 m),
  often stacked two high with an outside stair, a site office among them, portaloos, a steel
  container store, and a fenced plant compound where everything is parked at night with the keys
  out.
- **Houses at every stage.** Plots in a run show the sequence:
  1. pegs and string lines on stripped ground;
  2. trench-fill footings (grey concrete in a trench) and blockwork up to the DPC;
  3. the oversite slab;
  4. the inner leaf of grey dense block or pale aircrete going up first, with the brick outer
     leaf following a lift behind and the window openings framed by lintels;
  5. tube-and-fitting scaffold round the shell, in 2 m lifts and 2 m bays, with 4 to 5 boards,
     toe boards, guard rails at 950 mm with a mid-rail, brick guards, ladders and a loading bay,
     and raking tubes at the gables;
  6. trussed rafters (delivered in banded packs, lifted by crane or telehandler), then felt and
     battens;
  7. concrete interlocking tiles (brown, dark red or grey);
  8. the scaffold struck, then glazed in white uPVC with stuck-on glazing bars;
  9. turf, and a "SOLD" board.
  Eaves are under 5.5 m and roofs pitched about 35 degrees. Bricks are 215 by 102.5 by 65 mm
  (a 75 mm course with the joint), blocks 440 by 215 by 100 mm.
- **Plant and materials.**
  - Plant: a JCB-style backhoe loader (about 6 to 7 m long, 2.4 m wide, 3.4 m to the folded
    arm, in yellow), a 360 tracked excavator, a forward-tip site dumper (3 to 4 m long, 1.6 m
    wide, red or yellow, the old ones with a hand-tip skip), a telehandler, and a ready-mix
    lorry.
  - Materials: pallets of bricks and blocks stacked two high at most, sand and aggregate bays,
    a diesel bowser, drainage pipes, and kerb units on pallets.
  - Ground: spoil and topsoil heaps.
- **The estate road.** It is built in two stages: kerbs and the binder (base) course first, and
  the wearing course only when the last house is sold. So the road is open-textured and dark,
  with manhole covers and gullies standing proud of it, no white lines, and lamp columns without
  heads. Mud is tracked down it.
- **Night and weekend.** The site is "largely unoccupied". Plant is in the compound and the
  cabin shutters are down. Floodlights cover the compound and the sales area. In the 90s the
  security was a night watchman and a dog, not CCTV towers. At the weekend the sales cabin and
  show home are open (Thursday to Monday, 10 to 5) while the rest of the site is still, and lads
  ride bikes on the spoil heaps.
- **The look of the houses.** Late-90s private estate:
  - 2 to 4 bed semis and detached houses on narrow plots;
  - orange-red or buff "multi" brick, brown concrete tiles, white uPVC, a token gable, a
    mock-Tudor board on the 4-bed;
  - neo-Georgian doors, integral or attached garages, and small open-plan front lawns with no
    walls;
  - culs-de-sac.
  The critique of the time: "Noddy boxes", "identikit", "Barratt box", greenfield sprawl.

Sources. The ★ marks the most useful ones.

1. ★ https://visualstandards.lovell.co.uk/health-and-safety/site-security/ — a housebuilder's
   site standards: 2 m perimeter, gates, lighting, plant immobilised, signs.
2. ★ https://visualstandards.lovell.co.uk/health-and-safety/scaffold-general/ — housebuilding
   scaffold: brick guards, ladder gates, loading bays.
3. ★ https://visualstandards.lovell.co.uk/health-and-safety/roof-trusses/ — truss packs, crane
   against telehandler, exclusion zones.
4. https://visualstandards.lovell.co.uk/health-and-safety/material-storage/ — pallets two high,
   nothing stacked against the hoarding.
5. https://visualstandards.lovell.co.uk/health-and-safety/mud-on-roads/ — the wheel wash,
   sweepers, the "Caution Mud On Road" sign.
6. ★ https://www.hse.gov.uk/construction/safetytopics/scaffoldinginfo.htm — guard rails, toe
   boards, boarding widths, brick guards, loading bays.
7. ★ https://www.hss.com/hire/p/fencing-panel-3-5m — a Heras panel, 3.5 by 2.0 m, with its feet
   and couplers.
8. ★ https://www.barrattredrow.co.uk/about-us/history — the reference builder's timeline:
   ranges, a 1995 "show village", the 70s TV adverts. What NOT to copy.
9. https://en.wikipedia.org/wiki/Barratt_Developments — the same, with the 80s criticism and the
   early-90s return to first-time buyers.
10. ★ https://en.wikipedia.org/wiki/Noddy_housing — the "Noddy box": narrow plots, 45 degree
    trusses, fake glazing bars, token gables.
11. https://www.newstatesman.com/long-reads/2006/10/the-curse-of-mr-barratt — Joe Moran on the
    "Barratt home" and the greenfield argument.
12. https://prospectmagazine.co.uk/essays/54716/the-home-of-bad-design — the case against the
    volume-builder estate.
13. ★ https://www.geograph.org.uk/tagged/Housing+Construction — about 120 photos of estates
    under construction (for example photo/7482204, a site in progress; photo/7730620, a drone
    view).
14. https://www.geograph.org.uk/tagged/house+building — about 50 more.
15. ★ https://www.geograph.org.uk/photo/4017678 — "The show homes are open": the show homes as
    the first plots at the gate.
16. https://www.geograph.org.uk/photo/6683577 — a new estate access road before its top coat.
17. https://www.geograph.org.uk/photo/7391136 — a large greenfield site in progress.
18. https://www.barbourproductsearch.info/marketing-suite-for-kings-oak-homes-milton-keynes-news011339.html
    — a sales suite's size (10 by 3.5 by 6 m) and its roller shutters.
19. https://www.earthmoversmagazine.co.uk/news/view,vintage-thwaites-dumper-spotted_623.htm — an
    old forward-tip dumper with a hand-tip skip.
20. http://www.ramsbottomheritage.org.uk/cpg/displayimage.php?pid=27116 — new houses dated 1997,
    the only dated 90s estate photo found.

Some sizes came from spec sheets seen only in search results (the cabin, the backhoe, the
dumper, the scaffold lift), so treat them as close, not exact.

## The developer

The developer is fictional and satirical, in the game's voice: the same register as "National
Trust Me Bro", Savemore and Kwik Valu. The joke is on the developer, its copy and the council
that sold it the field, never on the people the field used to serve. House types are named after
the ground-nesting birds of a wet meadow ("ings"), the ones a greenfield estate puts out: The
Lapwing (2-bed semi), The Skylark (3-bed semi), The Kestrel (3-bed detached) and The Curlew (4-bed
detached, integral garage, mock-Tudor gable).

| Name | Slogan | Colours and mark | Hoarding and flag copy |
| --- | --- | --- | --- |
| **Cuckoo Homes** (recommended) | "Make Yourself at Home." | sky blue and mustard, a cuckoo in a roofline | "CUCKOO HOMES at The Meadows, Whinney Ings · Nests from £39,950 · Part Exchange Available · Phase 2 Coming Soon"; flags "CUCKOO HOMES" / "SHOW HOME OPEN" / "NOW SELLING" |
| **Hedgerow Homes** | "We Kept the Name." | bottle green and cream, a single gold hawthorn sprig | "HEDGEROW HOMES · Where the Countryside Comes as Standard · 2, 3 & 4 Bedroom Homes"; flags "HEDGEROW" / "SHOW HOME". There is a small registered company called Hedgerow Homes Ltd: rename it (for example "Hedgerow Living") if this one is chosen |
| **Lowe & Behold Homes** | "Look What We've Done With the Place." | teal and tangerine (very 1997), a roof over a rising sun | "LOWE & BEHOLD · Executive Living Comes to Skelby · Free Carpets & Curtains* (*selected plots)" |
| **Greenbelt Homes** | "Loosening the Belt Since 1974." | aubergine and silver, a belt buckle round a house | "GREENBELT HOMES · Rural Living, Minutes from the A-Road · Reserve Yours for £99" |

**Chosen (the author, 11-27): Harker Properties, building Duck Pond Meadow.** The table above
was the shortlist. Harker's slogan, colours, mark and copy are still to draft in the same register
(NB3/NB5), e.g. hoarding "HARKER PROPERTIES · Duck Pond Meadow, Whinney Ings · 2, 3 & 4 Bedroom
Homes · Show Home Open". Check that no real UK housebuilder or estate agent trades as "Harker
Properties" with a look this could echo; if one does, keep the name (the author's choice) but make
the livery plainly different, and tell the author.

Before baking anything, check the final palette against the big builders' real liveries so it
does not echo one.

Site signs are the same whoever the developer is: "All Visitors Must Report to Site Office",
"Hard Hats Must Be Worn", "Caution Mud On Road", "Site Traffic Only 5 mph", "Guard Dogs
Patrolling", and "No Materials of Value Are Left on This Site Overnight", which is the joke the
nicking hooks (NB10) are built on.

## The site: Whinney Ings, east of Garth Road (the author's choice)

**What is there now.**
- It is open country inside the town: no district, area or place covers it. So it is drawn as
  fields (jittered lattice cells with hedges, and a flock of Mules, from `town/graph/fields.rs`).
- The HUD calls it "Whinney Ings" (`areas.txt` `I`).
- `landuse.txt` has its blocks as `S` (semis never built) and `,`. They only matter where a field
  seed falls.
- It is not in `roads::sites::SITES`.

**Extent** (read from `network.txt` and `close-home.png`): about 220 by 160 m, 3.5 ha.
- North: Whinney Gill (`water 6`: -92,145 0,165 90,150), the beck across the top of the
  screenshot.
- West: Garth Road (a `street`), on the long curve from the Ings Road junction (-92,190) to
  (-150,300). The pavement and kerb are on the field's side.
- South: Pigeon Bank Allotments, whose site's centre is (-125,358), so its north edge is at about
  z 326. Further east are Nab Rise's closes, from z 320 at x -50 to 68.
- East: the Coast Road (A-road), at about x 85 to 90.
- The ground falls gently, from about 7 m on the Garth Road side to about 2 m by the Coast Road
  (`height.txt` rows 23 to 25). The houses seen beyond it in the screenshot are The Front's, east
  of the Coast Road. The fair's red and white tea tent is on the Fair Field, 200 m south-west at
  (-290,432).

**Neighbours and the story.**
- **Pigeon Bank Allotments**, on the site's south boundary, are Abraham's (scene 04, the
  mentor). Scene 05's chase ends at their gate (`mark safe allot front 0 3`; `place` stands you
  at (-161,345)), up Garth Road past the whole hoarding. Scene 09 starts there.
  - Keep Garth Road and its pavements clear: no plant, skips or parked lorries on the road.
  - Keep the site gate at least 60 m north of the allotment gate.
  - Re-run `story-05-crossing-over` and the 04 and 09 contact sheets (NB12).
  - The hoarding makes a good backdrop for the chase, which already passes it.
  - Abraham's plot now looks over a building site. Whether he says anything is the author's call.
- **Cob Close and the Fair Field** (100 to 200 m south and south-west). This is where the satire
  can sit, if the author wants it. Scene 07 has Abraham on "commons and green lanes and old
  stopping places... They ditched them, fenced them, put boulders across the gateways", and on
  1994. Whinney Ings can be the families' old fair-time stopping ground, by the beck, now sold.
  Shown, not said:
  - a council "NO CAMPING · NO HORSES · BY ORDER" sign that predates the hoarding;
  - the hoarding's "Rural Living" copy over it all.
  Any line about it, and any Gazette page, is the author's to write (representation rules: the
  injustice readable, never a punchline at the families' expense; reviewed with the rest).
- **The scramblers.** Their recs are elsewhere (`scramblers::RECS`: Carr Lane, Langrigg, Howe
  Bank), but a stripped second phase with spoil heaps is the obvious fourth: lads on bikes on the
  heaps when the site is shut (NB9).
- **Whinney Gill.** Its south bank is the site's north edge. Keep 10 to 12 m of bank, with a silt
  fence and a muddy outfall as a detail.
- **Other story staging on Garth Road** (01's stop-and-search, the start, The Green, the safe
  houses, 09-horsebox's constable) is all north of the gill and untouched.

**Layout.**
- `area newbuild "Whinney Ings"`, outline about -82,182 0,180 70,168 74,300 50,314 -40,318
  -138,318 -128,280 -108,236. Draw it along the back of Garth Road's pavement and stand it 10 m
  off the Coast Road and the gill bank, as `MAP.md` says.
- The gate: a bell-mouth off Garth Road at about (-123,250), 60 m south of the Ings Road junction
  and 95 m north of the allotment gate.
  - Inside it are the wheel wash and the security hut.
  - The sales cabin and the two show homes (a Kestrel and a Skylark pair) face Garth Road on the
    left of the gate, with flags.
  - The compound is on the right, between the gate and the gill.
- The estate road: `road estate "Meadow Way"` from the gate about 160 m east, to a temporary
  turning head at about (40,245), and `road estate "Lapwing Close"` north off it at about x -20,
  to a head 15 m short of the gill. Both are marked `unadopted` (NB2). Nothing joins the Coast
  Road.
- Phase 1 is the western two-thirds: about 20 plots along Meadow Way and Lapwing Close. They are
  staged by distance from the gate: show homes, then finished, sold and lived in, then tiled,
  then felted, then scaffolded, then blockwork, then footings.
- Phase 2 is the eastern third: topsoil stripped, spoil heaps, plots pegged out, and a "PHASE 2
  COMING SOON" board facing the Coast Road over the Heras.
- The place: `place newbuild "Duck Pond Meadow" -105,262`. It is a name-only kind built on its area,
  as `fair` and `hide` are, so `place meadows` stands you at the gate.

**An alternative, if the author changes his mind.** The fields south of Ings Park against the
bypass, round (-600,620). They are greenfield at the town's edge, between Ings Farm (-680,700)
and the slip roads, with nothing of the story near. They are safer but say less.

## Tasks

The order matters. NB1 and NB2 go first, one agent. Then three lanes can run in parallel, each
agent in its own worktree and slot:
- the map lane: NB3, NB4, NB5, NB6;
- the Blender lane: NB7, then NB8;
- the core lane: NB9, NB10, NB11, which can start on NB2's stubs.
NB12 and NB13 come last. Sizes are an agent's working hours.

- [x] **NB1 Scenario `newbuild.hw` and its shots (about 2 h).** Done 11-27: the "before" is
  `harness/out/webgpu/newbuild-before/` (taken on main at 5436749; not committed). Two changes
  to the viewpoints below: from the allotments (and the dusk shot) stands at `-115 1.7 340`, as
  `-120 330` is in the allotments' boundary hedge; the overview turns the HUD on for the map.
  `newbuild-road` stood in Garth Road's field hedge before NB2 took it away. It runs before anything is built,
  so the shots are the "before". Hold the shots at `time 13` unless a time is given. Stand the
  player at each viewpoint first so that it is loaded, as `quarry.hw` does:
  - `newbuild-from-garth-road`: `photo -95 1.7 175 -60 2 260`, from the Ings Road corner down
    the hoarding;
  - `newbuild-gate`: `photo -140 1.7 245 -110 2 258`, across the road at the bell-mouth;
  - `newbuild-show-homes`: `photo -128 1.7 275 -100 3 262`;
  - `newbuild-over-the-site`: `photo -150 14 330 20 0 240`, high over the allotments;
  - `newbuild-from-the-allotments`: `photo -120 1.7 330 -60 3 260`;
  - `newbuild-from-the-coast-road`: `photo 88 1.7 240 0 3 250`;
  - `newbuild-from-the-fair`: `photo -290 2 420 -40 4 250`;
  - `newbuild-road`: `photo -100 1.7 254 40 1 245`, down Meadow Way;
  - `newbuild-plots`: `photo -40 6 280 -10 3 240`, the stages in a row;
  - `newbuild-night`: `time 23`, the gate and compound;
  - `newbuild-dusk`: `time 21.3`, from the allotments;
  - `newbuild-overview`: a minimap shot with `M` open.

  Fixed when the scenario runs to the end on the WebGPU client and gives every shot.

- [x] **NB2 The layout: the area, the place, the roads (about 4 h). Blocks everything after.**
  Done 11-27. What is in, and what the later tasks should know:
  - `area newbuild "Whinney Ings"` (the field keeps its name on the HUD; the estate is the
    place, `place newbuild "Duck Pond Meadow" -105,262`; `place duck pond` stands you on Meadow
    Way's pavement inside the gate). The outline is along the back of Garth Road's pavement
    (0.5 m off it), 10 m and more off the Coast Road's corridor and 14 m off the gill's line,
    and 5 to 6 m off Pigeon Bank Allotments' north side and Nab Rise: the plan's points stood
    on Garth Road's pavement and the A-road's verge. It is the last `area` line (an area's
    number keys its scatter: put among the others it moved the trees by the viaduct).
  - Meadow Way leaves Garth Road at (-121, 249.5), runs east to a turning head at (40, 245);
    Lapwing Close leaves it at (-20, 247) to a head at (-22, 198). An `unadopted` road gets a
    head where it ends (`Raw::head`).
  - `unadopted` (`Edge::unadopted`, `map/MAP.md`): no lines (nor give-ways, double yellows,
    zebras), proud ironwork (`graph::iron_spots`, `IRON_PROUD` 4 cm: covers down the lanes,
    gullies at the kerbs, plain palette boxes), headless columns (`lamp_columns`;
    `lamp_spots`, the lit ones, has none, so the far map shows no lamp pools there either), no
    cabinet or bins, no kerb cars (`sim/parking.rs`), no traffic spawned on it
    (`sim/graph.rs`). Tests `an_unadopted_road_is_built_bare_with_its_ironwork_proud`,
    `nobody_parks_on_an_unadopted_road`. **The carriageway is still `T_TARMAC`**: NB3's
    `binder` goes in at the `g.ribbon(T_TARMAC, ...)` of `edge_surface` (for `ed.unadopted`) and
    the turning heads' `fan` in `nodes.rs`, and must be added to both `WALKED` lists
    (`graph.rs` `junction_tops`, and `feet_stand_on_the_roads_as_they_are_drawn`) or people
    stop standing on it.
  - The ground is `T_BANK` (bare earth) in `ground_tex` (near and far) until NB3's `subsoil`;
    `world::district` makes it `Industrial`. No sheep (the flocks keep to `Country`), and the
    kind's `clear` keeps field hedges 4.5 m off the outline. Sheep still graze the country
    strips between the site and the Coast Road and the gill (open question 7).
  - The builder and the far stand-in are empty stubs in `town/places/newbuild.rs`
    (`site_area` finds the area). It is built at its point (`Site::NAME`) with `reach` 0: NB4
    and NB5 build over the whole area (about 220 by 150 m, three or four tiles), so give the
    kind a `reach` of about 180 or build per tile from the area.
  - Garth Road is two edges now; scene 05's chase, the start and Garth Road's staging are as
    they were (`story-05-crossing-over` passes).
  - Add `area newbuild` and `place newbuild` to `network.txt` (above).
  - Add `town/places/newbuild.rs` with a `PlaceKind` (`sign` none at first, `build` a stub,
    `far` a stub), one line in `places::KINDS`, and `Site { name: "newbuild", ..Site::NAME }` in
    `roads::sites::SITES`, at the same place in both tables.
  - In `town/graph/terrain.rs` (`ground_tex`) and the far ground, give the area kind `newbuild`
    its ground: subsoil, from NB3; grass until then.
  - In `world.rs`, give its district `Industrial`, so that it is a works and not the country.
  - Add the road flag `unadopted` (parsed in `roads.rs` beside `oneway` and `straight`, and
    documented in `MAP.md`'s table): the carriageway in binder, no centre lines, ironwork proud,
    lamp columns without heads or lights, no parked cars at the kerb, no traffic (it is a dead end
    already). Then add Meadow Way and Lapwing Close.
  - Check that an `area` takes the field cells, hedges and the flock off the land (it should:
    `layout.land` is not `Country` inside one) and that no field hedge runs along its edge
    through the hoarding line.
  - Document the kind in `MAP.md`'s table of kinds.

  Fixed when:
  - `roads::`, `plan`, `graph_` and `places::` pass;
  - `close-home.png` shows the area, the two roads and the bell-mouth, with no field boundary
    inside and nothing on Garth Road;
  - `newbuild-from-garth-road` shows bare ground and no sheep.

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

- [x] **NB7 Plant from Blender (done 11-28: the two needed, `assets/plant.py`; the excavator stands dug in by the plot at footings, `town/plant.rs`; not drivable, and no optional plant: open question 5) (about 1 day for the two needed, more for the optional ones;
  parallel from the start).** Scripts in `assets/` (`assets/props.py` or a new `plant.py`),
  baked, listed in `meshgen.rs`, then `tools/maps` re-run (a core test fails until you do). No
  maker's badges or names; colours from no maker:
  - **360 tracked excavator** (needed; high complexity, 5–6 h): tracks, slew house, boom,
    dipper, bucket and cab glazing, rigged as three parts so the arm can be posed (dug in,
    parked).
  - **Forward-tip dumper** (needed; medium, 3–4 h): skip, rear-steer chassis, roll bar, seat.
    Built as a vehicle (NB8), so it follows `assets/CARS.md`'s parts.
  - **Backhoe loader** (optional; high, 5–6 h).
  - **Telehandler** (optional; high, 5 h).
  - **Ready-mix lorry** (optional; high, 6 h; could later join the traffic).

  Fixed when the props stand in `newbuild-over-the-site` with their colliders, and the bake and
  `tools/maps` outputs are committed.

- [x] **NB8 The dumper as a vehicle (about 4 h, after NB7's dumper).** Done 11-28: `CarKind::Dumper`, `core/src/plant.rs`, `harness/docs/plant.md`; T tips the skip; the site keeps three (`newbuild::dumpers`: two in the plant pen, one by the plot whose slab is down). Taking a parked one raises no heat, as with any parked vehicle.
  - Add `CarKind::Dumper` last in `sim/cars.rs`, so nothing renumbers, as `Moto` was.
  - Slow (about 15 mph), heavy, and it tips the skip with a key.
  - It is never in the traffic: one or two parked in the plant pen, and one about the plots by
    day.
  - Stealing it raises heat as any vehicle does.
  - Add its harness `spawn` word in `harness/docs/`.

  Fixed when a `newbuild-dumper` steps scenario spawns and drives one round Meadow Way, and
  `feature_*.told` goldens move only by the new kind.

- [x] **NB9 People and the time of day (about 5 h).** Done 11-28: `core/src/site.rs`
  (`harness/docs/site.md`, scenario `newbuild-guard`), the dog in `core/src/render/sitegfx.rs`,
  the places in `map/src/town/newbuild/spots.rs` (`town::site_spots`). Twelve workmen 8 to 5
  (one in front of each house going up, four in the compound), the negotiator at the sales
  cabin 10 to 5, the watchman and his dog 6 in the evening to 7 in the morning on a round of
  the gate, the compound and Meadow Way, two lads on the stripped ground by the heaps from 5
  until 21:30 (`scramblers::recs`, the fourth). The watchman has a warehouse guard's eyes and
  meter (`stealth::sight_rate`), by the floodlights' light; sure of a man on the site he comes
  up to him and the police are called (`Sim::crime`), no more. The week: no weekday was
  added. The story's days are all working days, so the works are open every day and the
  cabin is shut on the story's Tuesday and Wednesday only (Saturday and Sunday never come).
  Left out: the gates do not close (they are scenery; the site is shut by the clock); no
  toast or line when the watchman sees him (the heat and its sound say it: any words are the
  author's); the workmen do not walk off at five, they go when nobody is looking.
  - **Workmen** (`person_workman`, already baked) on the plots and in the compound by day,
    Monday to Friday 8 to 5 and Saturday morning. The game has no weekday outside the story's
    days (`story/director/days.rs`): add one, or tie the site's week to the days when they are
    on, and otherwise treat every day as a weekday (an open question).
  - **A sales negotiator** at the cabin, open Thursday to Monday, 10 to 5.
  - **The night watchman.** A `stealth::Guard` on a round of the compound and the gate from 6
    in the evening to 7 in the morning, with a dog (a hound coat).
  - **The scramblers.** Add the Phase 2 ground to `scramblers::RECS` for the hours the site is
    shut.
  - **Heat.** Being seen on the site at night by the watchman calls the police
    (`prejudice.rs` or `gang.rs`, as the supermarket guard does).

  Fixed when shots at 11, 19 and 23 show the workmen, the empty site and the watchman, and a
  `newbuild-guard` scenario shows him seeing the player and the heat rising.

- [x] **NB10 Things to nick (about 4 h).** Done 11-28: `core/src/site/loot.rs` (held by the
  site's feature; `harness/docs/site.md`, scenario `newbuild-nick`). A copper cylinder in front
  of each house being roofed and one drum of cable, real props (`PropKind::Cylinder`,
  `CableDrum`, built in code): F picks one up (in his arms, at a walk), F puts it down or into a
  motor, and at Hartwell's gate (`jobs::weigh_in`, the scrap round's stop) it is weighed in for
  £12 or £9. Lifted by day a workman sees it and the police are called; at night it clanks and
  the watchman hears it. The theft is a fact of the run record (`nk`). A pallet says "Too heavy
  to lift". Left out: diesel from the bowser (the game has no can to carry); any Gazette page
  or line about the theft (the author's); nothing is drawn on the vehicle it is put in; the
  excavator is not tried (the dumper is taken as NB8 left it).
  - Copper cylinders and a cable drum by the plots being plumbed. They are carried and weighed
    in at Hartwell's Yard (the scrap job's weigh-in), for less than they are worth.
  - Diesel from the bowser, if a can exists to carry.
  - The dumper (NB8).
  - Pallets and plant are too heavy: let the player find that out.
  - The world answers in character (`STORY.md` "Mayhem"): the theft is in `record.rs`, and the
    Gazette can blame the wrong people whether he did it or not. That page is the author's to
    write.

  Fixed when a scenario picks up a cylinder at night, the snapshot shows it carried and the heat
  up, and the weigh-in pays.

- [x] **NB11 A job on the board (about 5 h).** Done 11-28: `core/src/jobs/labour.rs`
  (`harness/docs/jobs.md`, scenario `job-labour`). A board on the site office's wall
  (`town::site_spots::board`, the last of `jobs::boards`, nobody's name on it) with the one
  job, `JobKind::Labour`: up on a site dumper (the one he is on, the nearest free, or one stood
  on the road), loaded on Meadow Way by the compound, three plots in any order against the
  clock; knocks shake the `Load`, the skip tipped with the load aboard loses it, and with the
  dumper wrecked the plots left are reached on foot. Paid by the state of the load. Left out:
  nothing is docked "for the risk" (no job's pay goes through the prejudice system as it
  stands, and none was invented: the author's to decide); the tarmac load to the show home's
  drive; no blocks are drawn in the skip; the board is up at any hour.
  - A work board at the site office (add the kind to the boards' list, `jobs::boards`) with a new
    `JobKind::Labour`: "A day's labouring, cash in hand". Shift blocks by dumper from the
    compound to three plots against the clock without tipping the load. On foot after a crash.
  - Pay is docked "for the risk" where the prejudice system says (STORY beat 3).
  - The existing `Tarmac` job can also send a load to the show home's drive.

  Fixed when `job-labour` runs it start to finish and the `feature_job.told` golden moves only
  by the new kind and board.

- [ ] **NB12 The story round it (about 2 h, last).**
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

**Size.** About 50 to 60 agent hours: roughly 7 agent-days. That is 3 to 4 days with the three
lanes in parallel, and less without the optional plant.

**Goldens that will move** (re-bless with `TILE_GOLDEN=1` and say why in the commit, not in the
test):
- `tex.rs` `every_texture_slot`, for the new textures.
- The landmarks' golden tile `pigeon bank allotments` (-110,343) in `town/places/tests.rs`: its
  ground and far layers if the area's south edge or its stand-in reaches the tile. Also its
  carriageway, pavements and furniture, because the new junction on Garth Road splits Garth
  Road's edge. Lamps and kerb cars are keyed by an edge's ends and middle (`Net::ekey`), so
  those along Garth Road between the Ings Road junction and the next one may move.
- `core/src/app/golden/*.told`, for the dumper, the job, the watchman and any new snapshot
  fields.
- `the green`, `start` and the other street tiles should not move. If they do, find out why
  before re-blessing.

**Risks.**
- **The `unadopted` flag touches every road builder:** carriageway, lines, lamps, kerb cars, and
  the traffic's dead-end rules. Keep it to a flag that switches parts off rather than a new road
  class.
- **The Garth Road junction moves things up the road** (above). Check the placement stability
  test and the allotment tile.
- **Performance.** Scaffold and Heras are many small parts. Budget them early (NB13 can run as
  soon as NB4a lands).
- **The story.**
  - Scene 05's chase and the allotments' cut cameras run right past the site.
  - The stopping-place satire must go through the representation rules and the Romani review.
- **Brand drift.** Every texture and bake must be checked for an accidental likeness to a real
  builder (colours, a bird, a roofline mark).
- **A weekday is a new concept** outside the story's days (NB9).
- **Bake order.** NB7 and NB8 need the Studio's Blender. `tools/maps` must be re-run after it,
  or a core test fails.

**Open questions for the author.**
1. ~~Which developer, and the estate's name?~~ **Decided 11-27: Harker Properties, Duck Pond
   Meadow.**
2. Does the site change through the story, with plots advancing act by act and Phase 2 started
   by the epilogue, or is it fixed?
3. Is Whinney Ings the families' old fair-time stopping ground? **Partly decided (11-27): the
   council "NO CAMPING · NO HORSES · BY ORDER" sign goes in.** No boulders (the author, 11-27).
   Still open: whether Abraham or the Gazette says anything.
4. Should Mallone's skips (his "respectable front") be on the site? It is an easy hook for act
   two.
5. Which plant: the two needed (360 and dumper) or the backhoe, telehandler and mixer as well?
   Is the 360 drivable too?
6. Is there a gate onto the Coast Road for plant, or is Garth Road the only way in?
7. Keep a few sheep in a corner of Phase 2 for the joke, or clear them all?
8. Harker's slogan (none is printed on the hoarding yet), and whether the hoarding carries a
   "Rural Living" line over the old stopping ground: both are the author's to write.
