# The building site: the scenario and the layout (first, one agent)

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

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
  - Add `area newbuild` and `place newbuild` to `network.txt` (`research.md`, "The site").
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
