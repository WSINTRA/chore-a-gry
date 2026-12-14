# The map

Skelby is designed: a road network drawn in `map/data/network.txt` (A-roads in long curves with
roundabouts, a dual-carriageway bypass on a bridge over Langrigg Road, old main roads that bend
and meet at angles, terraces in small grids each at its own angle, council estates of loops and
closes, a beck that meanders, a railway, a coast that curves, named places), turned into a graph
of junctions and curved edges by `map/src/roads.rs` and `map/src/roads/*.rs`, and built tile by
tile on that graph by `map/src/town/graph.rs`. Under it lie the older plan files of
`map/data/` (`plan.rs`): the lie of the land, what grows in the fields, the names of the country,
the street names the generators draw on. Edit a file, rebuild, and the map changes; a mistake
stops the game with the file and line (`cargo test -p chore_map --release roads:: plan`
checks them in seconds). All of it is the crate `chore_map` (this folder: the code in `src/`,
the files in `data/`), which knows nothing of the simulation; `chore_core` re-exports its modules
(but `plan` and `signfont`) at the same paths, so `crate::roads::net()` reads the same on either side.

    CAG_SLOT=<yours> harness/roads-picture.sh      # the map as PNGs -> harness/out/roads/
    cargo test -p chore_core --release map_overview -- --ignored --nocapture
    cargo test -p chore_map --release roads::                       # the graph's own tests
    cargo test -p chore_map --release graph_                        # the town built on it
    cargo test -p chore_map --release estate_density -- --nocapture

Look at `harness/out/roads/town.png` (and `overview.png`, `close-*.png` at 2 px to the metre)
after every change to `network.txt`: the picture is how the layout is judged. `map_overview`
prints every named place with where `place <name>` stands you, and the named roads; in the game
`M` shows the same map.

Coordinates are metres, x east (the sea), z south; north is -z. The start is on Garth Road at
(-72.7, 16), the wagon on The Green round (-40, -40).

## `network.txt`

One thing per line; a line that starts with white space continues the one before; `#` starts a
comment. Points are `x,z`.

| Line | Meaning |
| --- | --- |
| `road <class> "<name>" [oneway] [straight] [unadopted] : x,z x,z ...` | a road as a smooth curve through the points (`straight`: a polyline). Classes: `dual a main street estate terrace alley lane track path` (widths, pavements, speeds and parking are `roads::Class`). `unadopted`: a developer's estate road the council has not yet taken on (`Edge::unadopted`): only its binder course laid (the texture `binder`, on its strips, junctions and heads, near and far), no lines of any kind, manhole covers and gullies standing proud of it (`graph::iron_spots`, `IRON_PROUD`), lamp columns without heads or light (`lamp_columns`; `lamp_spots`, the lit ones, has none), no cabinet or bins, nobody parked at the kerb and no traffic, and a turning head where it ends. Meadow Way and Lapwing Close on Duck Pond Meadow |
| `junction roundabout\|mini\|signals x,z [radius]` | the kind of the junction nearest the point (others are plain give-ways) |
| `bridge x,z` | the roads that cross here do not meet: the more important goes over the other on a bridge (see "Bridges") |
| `viaduct x,z x,z` | the road between these two points (one stretch: no junction between) runs on a viaduct, level from the land at one end to the land at the other (see "Bridges") |
| `water <width> "<name>" : points` | a beck; 6 m and wider stops generated streets |
| `rail "<name>" : points` | railway: nothing generated crosses it; a dual carriageway or an A-road crosses it on a bridge, the lesser authored roads on the level; no tree within 8 m of the line, no field hedge or wall within 4.5 m (`town::RAIL_TREE_CLEAR`) |
| `coast : points` | the shore, north to south |
| `district <pattern> "<name>" [key=value ...] : outline` | local streets are generated inside the outline. Draw it along the roads that bound it |
| `area <kind> "<name>" : outline` | open space or one big site, no streets or plots: `park green field pasture fair docks quay prison basin`; `carpark` (tarmac, its bays, coach bays, lamps and the burger vans laid out square to the football ground's site: Beck Lane's, `stadium::car_park`); `pitch` (a stopping place: the ground inside is levelled at the mean of the land and eased onto over 12 m round it), `paddock` (grazing in a post-and-rail fence), `newbuild` (a building site: its topsoil stripped to the clay, the texture `subsoil`, a works to `world::district`; its place, a `newbuild`, keeps field hedges a few metres off its edge). A new area goes after the others: an area's number keys its scatter (`graph::areas`) |
| `place <kind> "<name>" x,z` | a named place (see "Named places") |
| `rise <metres> <reach> : points` | a shape put on the lie of the land (`layout::Rise`, added in `ground::base`, so roads, becks, pitches and everything else are built on it): the ground raised by the metres along the line through the points (lowered where negative), easing to nothing `reach` metres either side with a rounded crest (steepest about 1.5 x metres / reach); one point makes a knoll or a dip. The fold at Raven Gill is three of these |
| `hill "<name>" x,z <profile>` | an authored hill on the land (`roads::hill::Hill`, put on in `ground::base` before the rises): its shape is the table of heights along evenly spaced rays from the summit in `map/data/<profile>.txt` (monotone along each ray, smooth round), with a collapsed face (a crag over a fan of scree) in one sector, eased onto the land by a smooth maximum; the file also says what grows where (`Hill::cover`: the intake height, the top, the wood). No generated lane or farm track goes within `free` less 30 m of its summit. The Quarry is the one there is |

Roads need no junction list: wherever two cross, or one ends on another (within 9 m), there is
a junction, and junctions within 13 m of each other are one. End a road exactly on a point of
another's list to be sure of it. A stretch under 14 m that leads nowhere is dropped as an
overshoot, and a generated stretch under 40 m that only doubles another between the same two
junctions, within 6 m of it all the way, is dropped too (`build::split_doubles`: a lane run on
to the road ahead beside the first yards of the next lane). `cargo test roads::` fails with the place if roads cross without meeting, a bend is
tighter than its class allows (`Class::min_radius`), a named place has no road, or the network
is in more than one piece.

District patterns (`roads/patterns.rs`), all seeded by the district's name so the result is the
same every time:

| Pattern | What it lays out | Options |
| --- | --- | --- |
| `terraces` | streets 47 m apart with a back alley between each pair, cross streets every 100-140 m, at `angle` degrees | `angle row block margin` |
| `centre` `works` `front` `avenues` | the same grid, wider and without alleys: shopping streets, yard roads, the streets between the coast road and the front, straight estate avenues | `angle row block margin` |
| `estate` | loop roads that follow the outline two plot-depths in and from each other, short links between them, a few ways in, and culs-de-sac with turning heads into whatever is left | `first spacing rings gates infill` |
| `closes` | one way in, a wandering spine, closes branching to turning heads | `gate` |
| `towers` | one access loop | `first` |
| `village` | nothing: a village is its authored lanes and the cottages along them | |

Beyond the districts, lanes are a loose mesh between jittered points 560 m apart (`layout::lanes`),
cut where they would enter a district, cross the railway or the bypass; each farm gets a track
to the nearest road. Lanes are generated out to about 6 km from the town (beyond that, and beyond
the ends of the A-roads at 4 km, the country has no roads). Street names come from `streets.txt` (a name that ends as that kind of
street does), then from word lists.

Speed humps: a `humps "<street>" [cushions]` line gives a residential street (an estate road or
a terrace; not an `unadopted` one) round-top humps, 3.7 m long and 9 cm high, kerb to kerb but
for the gutters, about every 70 m, 18 m and more from its junctions and only where the road
runs straight; with `cushions`, a pair of speed cushions (1.7 m wide, 7.5 cm high), one in each
lane. `roads/humps.rs` says where they are and how high the road stands at a point of one
(`rise`); `town/graph/humps.rs` draws them from it with the white triangles on each ramp and a
warning triangle on a post where the street is come into from one without; `town::road_top`
and `wheel_top` hand `footing` the same shape (for a wheel as a kerb under the tyre, so a
vehicle is lifted and tipped by it, `sim::parking::kerb_lift`), and the traffic takes them at
`humps::SPEED` (15 mph; `sim/graph.rs`, `hump_ahead`). The streets generated are listed, with
the humps there are, by `cargo test -p chore_map --release residential_streets -- --ignored
--nocapture`. Scenario `humps`.

### Plots: what stands along the roads

Plots are laid along both sides of every edge by its district's kind (`layout::plots`):
terraced houses (with a corner shop at one street end in three; along a footpath through the
terraces, such as Staithe Steps, facing it over little walled front gardens, the path stepped
wherever it climbs: `graph::path_surface`), shops on main roads and in the
centre (flats over, two or three floors in the centre, a walled yard behind; which front each
shop has goes by where it is, the High Street's, the town centre's and Kiln Garth's, or the
estates' list: `town/shopfronts.rs`), guest houses on the
front, works units, flats, village cottages, and on the council estates pairs of semis, short
terraces of four or six (about every other block) and now and then a garage court of six
lock-ups, with a pair set across each corner of an estate junction facing it. A council house is
6 m wide behind a 5.3 m front garden. Every plot is first laid at its shortest (19 m for a
council house) so that the frontages behind and beside it get their houses too, and the back
gardens are then let out three metres at a time into whatever land is left, up to 34 m; the
private houses of the closes stand on 12 by 30 m plots. Anything that would stand in a road,
water, an open space or another plot is left out, so houses follow the curve of their street and
stop for junctions. `estate_density` (a test) prints houses to the hectare per district, on the
district's own land (less open spaces and named sites), and fails if a council estate is under
24: they are at 25 to 27 (they were 19 to 22), the closes at 7 to 9, the terraces at 43 to 60.
Estate loops are 52 m in from the edge and 60 m apart by default (`first`, `spacing`).

Whatever is decided by chance along a road, at a junction, on a plot or at a named place (the
houses' kinds, corner shops, the side a lamp or a telephone pole stands, bins, postboxes,
cabinets, zebras, the cars at the kerb, a shop's front) draws on a key from where it is, never
on its number: `Net::ekey` (an edge's ends and middle, to the decimetre), `nkey`, `plot_key`,
`place_key` (its name). Adding or removing a road numbers every edge afresh, and so used to move
lamps, bins and kerb cars all over the town; now it changes only what is near it
(`placement_is_stable_under_a_far_road` adds a road 2.6 km off before everything else in the
file and checks the tiles elsewhere are built the same, near and far, with the same kerb cars).
Do the same in anything new: `hash(n.ekey(e), ..)`, not `hash(e as i32, ..)`.

### Named places

    place <kind> "<name>" x,z

Kinds with a builder take a 64 m site beside the nearest authored road, stood back (or slid
along it) until none of it is on any authored road's pavement. Once the districts' streets are
laid out round it, a site one of them still comes over is moved again, a little, if there is
somewhere clear (`layout::resite`; it moves nothing else), and otherwise is paved and kerbed
only where it is off the roads (`graph::site_paving`, `town/sitepave.rs`: cut along the back of
the pavement square by square of a 2 m lattice, as the ground is, not in a staircase; every
surface the builder lays with `top`, a car park, a garden, a playground, is cut the same way);
a railing that would cross a carriageway is left open there. A site is paved only where its
builder has laid nothing of its own (the paving under a car park's tarmac crossed it where the
ground bent: blobs of paving through the Drovers Arms' car park). Tests: no site paved over a
road, none of a site's surfaces in a carriageway or paved under its own tarmac or grass, no
building on a road or its pavement (`town::graph::tests`). The church, market, bus station, scrapyard, football ground,
allotments, cemetery, school, playing field, pubs, post office, chippy and shops
(`layout::free_site`) face their road square on at whatever angle it runs; the supermarkets,
the power station, the gas works, the warehouse and the station are square to the map.

Each kind of place is one file, `map/src/town/places/<kind>.rs`, and one line in the table
`places::KINDS`, and one in the layout's table `roads::sites::SITES`, which says how big
its site is (none: it is built at its point), whether it is square to the map, paved, moved off
the roads, given a track, snapped onto a door, kerb or lane (the layout lays the sites before the
town is built, and does not reach up into it). Its `PlaceKind` (`places/kind.rs`) says where the
fingerposts put it, whether it is on the skyline, and holds its builder, its stand-in for the
distant map, any paving it lays besides its site and where it keeps field hedges off.
`graph::build_site`, `build_spot` and `far::place_far` only look the kind up. What several
builders do alike (paving the site round what they lay, a works' concrete yard,
a fence or wall round the site with the gate in front, a name board, rows of parking bays, the
far map's boxes) is `places/kit.rs`, `SiteKit`. The bigger builders keep files of their own in
`town/` and the kind's file calls them: the pubs in `town/pubs.rs` (a front with the name on
the fascia to the road, to the car park and to the beer garden, a sign painted from the name; the
beer garden's drinkers and, where `town::SCREENS` says, its outdoor screen with the match on
are `core/src/garden.rs`, `matchday.rs`), Beck Lane Ground (`stadium.rs`), the supermarkets (`superstore.rs`),
the works (`works.rs`), the gatehouse (`gatehouse.rs`), the station (`station.rs`), the farms
(`farm.rs`), the atching-place (`camp.rs`). A new kind of place is a new file and a line in the
table; a word `network.txt` uses that names no kind is an empty site, square to the map.

| Kind | What is built |
| --- | --- |
| `church` `market` `busstation` `scrapyard` `football` `allotments` `cemetery` `school` `field` `pub` `postoffice` `chippy` `shops` | the landmark on its site (the allotments: `places/allot.rs`, twelve plots whose beds, sheds and clutter `allot::plan` picks by hash of where they are; runner beans and crops are alpha-cut cards on `T_ALLOT` in `Parts::veg`, drawn at three levels of detail like the trees; the two plots inside the gate keep scene 04's grass and only low crops between it and the gate, a test checks; no field hedge runs through the site; the football ground's is 104 m square, not 64: Beck Lane Ground, `town/stadium.rs`, `docs/STADIUM.md`; on the skyline) |
| `supermarket` `power` `gasworks` `warehouse` | the same, square to the map; a supermarket's car park is on the road side of its site and the shop at the back faces it and the road, under its name board |
| `station` | built from the end of the nearest `rail` line (`town/station.rs`), not from the site: the track runs on past the line's drawn end to buffer stops 10 m short of the road, a platform along it on the site's side with a canopy, the station building at the road end, running-in boards, lamps, palisade fencing, a ramp off the country end to a boarded foot crossing, and a forecourt off the road; the rest of the site is left as grass, unpaved and walked at ground level (`graph::site_unpaved`) |
| `amusements` | the guest houses within 70 m of it on the front are arcades and bingo |
| `pier` | Skelby Pier off the promenade at the place's z (`places/pier.rs`, built with the seafront by `gen_beach`, to its own `PIER_*` numbers and `pier_deck`): a ramp up from the promenade between the gateway's kiosks, a 9 m planked deck 3.2 m over the sands on cast-iron legs, a landing with the tea room and a kiosk, the neck's lamps, seats and life rings, the head with the pavilion of amusements and the anglers' end; closed all round, stood on as the floor there by everyone and everything (`footing`'s `PIER` and `SEAFRONT`); its railings and seats east of the tile are kept by the tile of the sands; a stand-in in `place_far` |
| `spire` | the Vertical Pier on the promenade (the kind, the file and their functions keep its first name, `spire`) (`places/spire.rs`): a white tower with a stair winding four times round its core to an open look-out 20 m up, coloured steel skirts under the stair's edge, a café in its foot and the council's boards; the stair is climbed by the player (`footing`'s `STAIRS` from `spire::level_under`; kept on it by `spire::keep`, which its tile holds in `Cell::keeps`); no hedge round it; a stand-in in `place_far` |
| `harbour` | the Coble Landing: cobles drawn up on the quay with their pots |
| `viaduct` | a name on its deck; the viaduct is the `viaduct` line's (see "Bridges") |
| `mast` `trig` `enginehouse` | on the point |
| `fair` `coursing` `horses` | the horse fair; a coursing field; cobs turned out loose |
| `camp` | the wagon and the player's cob |
| `farm` | a farmstead round the yard (`town/farm.rs`), drawn on the farm's name so that no two are alike: a detached stone or rendered farmhouse (one of four, porch, chimneys, sash or casement windows) behind a walled garden with the washing out; a steel portal barn of bales or a stone cart shed of arches across the back, the silage clamp beside it; down the far side a dairy's parlour and milk tank, a sheep farm's pens or an arable farm's grain store, then a Dutch barn of hay, and a slurry tank or feed silos; mud, puddles, gates, bales, muck heap, rusting machinery in nettles and a collie; its tractor, trailer, quad and pickup (and a sheep farm's stock trailer) are not drawn but real vehicles, put where `farm::kit` says by `chore_core`'s `farmyard.rs`; the farm's name board at the lane end (some with eggs, logs or hay for sale). The yard's open side faces its nearest road and stands back from every road (`layout::farm_yard`); what stands outside the yard is put down only clear of the roads and water (`farm::blocks`); no field hedge, wood or flock runs into it (`farm::in_farmstead`); a track to the road from the gate; stand-ins in `place_far`; its small things drawn near by only (`Parts::near`) |
| `townhall` | Skelby Town Hall at the head of Bank Top (`places/townhall.rs`, `docs/townhall/`): one baked model of the whole building, exterior only (`assets/town_hall.py`), on a 60 m site that faces the High Street at its own angle, its clock tower on the corner so that Bank Top's straight ends on it; the model's z = 0 is the lowest ground under it (the land buries the foot of its west end); its parts are its levels of detail (the masses in `Parts::tex`, ornament and railings in `Parts::veg`); the dials (stopped at 1:37, lit after dark), the box office's sign and bills are `T_TOWNHALL`; solid as boxes, nothing walked on or into; on the skyline, the tower's stand-in always drawn |
| `green` `bridge` `place` `prison` | a name on the map (a green may have a tethered cob; the prison its gate lodge) |
| `hide` | the atching-place the families keep (`town/camp.rs`): on its `pitch` area, a fire spot (blackened stones, a kettle iron with the kettle on, logs to sit on) towards the back away from the lane, two bow-top wagons drawn up behind it, a 90s touring caravan beside them, two cobs on tethers, harness over a rail, washing on a line, a wood pile, crates and a garden chair round the fire, and three cobs on the top of the nearest `paddock` (its highest ground through its middle), which is fenced post-and-rail; stand-ins for the wagons and the caravan in `place_far` |
| `folly` | the shooting box (`places/folly.rs`): a little domed stone prospect house on the point, its doorway down its hill (away from the nearest `hill`'s summit), dark inside, door and shutters gone; it wants a `pitch` area for its terrace; a stand-in always drawn in `place_far` |
| `gate` | gateposts: moved onto the nearest road's centre line (a lane, where it leaves a bigger road), two stone pillars either side of it with a few yards of dry-stone wall off each; its face looks along the lane, away from the road |
| `phonebox` | a red kiosk (the `PhoneBox` prop), lit after dark by its own ceiling lamp and a spill of light from the door (its panes are real glass, their own surface: `assets/MAPS.md` "Glass"): moved to the back of the pavement of the nearest road that traffic uses, its door to the road |
| `grid` | a cattle grid (`places/grid.rs`): moved onto the nearest lane's centre line, looking along it; bars across the carriageway between two concrete kerbs, drawn on the road at the road's own height (nothing drives or walks differently), a wing of rails from the roadside wall on one side and a bridle gate stood open on the other; the roadside walls run up to it (`roadside::edging_at`) |
| `wayside` | a small thing stood beside a road, chosen by a word of its name (`places/wayside.rs`): `seat`, `milestone`, `bield` (a cross of walling), `trough`, `poles` (snow poles), `passing` (a passing place on a single-track road: a bay worn bare beside it and a plain white diamond on a post), `stone` (a standing stone), `peat` (stacks), `cairn`, `butts`, `fold`, `barn`; solid, off every road's corridor, and not named on the map or the HUD. The twelve there are line the way to the camp (`harness/tasks/moor-ride.md`) |
| `door` | a name on somebody's front door: moved onto the front door of the nearest council house (`Semi`, `Row` plots), its face to the road; nothing is built (`place` stands you on the pavement looking at it) |
| `newbuild` | a volume builder's estate going up on its `newbuild` area (`places/newbuild.rs`): a name on the area, as the fair is; its roads are the network's `unadopted` estate roads, off the street by a bell-mouth. The site is `town/newbuild.rs`, planned once from the network and built tile by tile from `graph::areas` (the kind's own builder has nothing to do): plots along both sides of the estate roads, a house on each at the stage its distance from the gate gives it, from lived in to pegged out (`newbuild/house.rs`), two show homes on the road front; printed hoarding along the council's road and mesh panels round the rest, the gate, the sales cabin, the compound and the second phase (`newbuild/yard.rs`); its heaps are `rise` lines, topsoil on the ground. A house going up is walked into and its scaffold climbed (`footing`'s `WORKS`). `harness/tasks/building-site/`. Duck Pond Meadow, Harker Properties', on Whinney Ings inside Garth Road's curve: `place duck pond` stands you on Meadow Way inside the gate |
| `docks` | Mallone's warehouse and the docks round it on the staithe (`map/src/docks.rs`, `town/docks.rs`): the point is the middle of the warehouse's floor, which is square to the map with its loading bays to the south; the whole of it must stand inside one 80 m tile (a test checks), and the harbour basin's edge must run 37 m south of the point |

Work is posted (a noticeboard, a blue `W` on the map) at every `postoffice`, `pub`, `chippy`,
`market`, `shops`, `scrapyard`, `busstation`, `amusements` and `fair`, and at the wagon
(`jobs::boards`). Jobs send you to places by name and to houses by their street
(`jobs::build_job`): scrap is weighed in at the `scrapyard`, car-boot stock goes to the `market`
or the `fair`, lifts go to the pier, the church, the bus station and so on, market day is worked
on the `market`, a match-day fare goes to the `football` ground, a cob is driven from the nearest
`horses` field to the `fair`, hay comes from a `farm`. Where a vehicle pulls up for a place is
the near lane of the road its front looks at (`Net::place_spot`, `spots.rs`).

A place also has its people (`core/src/sim/crowd.rs`, `place_spots`): traders and browsers at the
`market`'s stalls, queues at the `busstation`, drinkers at a `pub`, queues at the turnstiles,
stewards, and fans in scarves along the road in front (match days: afternoons and evenings) at
the `football` ground, dealers at the `fair`, holders on the
`allotments`, anglers on the `pier`, and so on, by the part of the day; and every tile has the
queue at its bus stops, kids playing out on the estates, somebody at a terrace door, walkers on
the greens (`crowd::spots`).

## How the world is built on the graph

- **Ground** (`roads/ground.rs`): the plan's heights (`height.txt`, moved with the coast) with
  the becks cut in, graded level across every road and for a few metres beyond (but not across
  a beck's channel under a bridge, nor between a bridge's abutments), on a 4 m lattice.
  `world::ground_y` answers from it (the land's height: what the builders build on, and where
  every answer of `footing::at` begins). The ground is drawn straight
  from one lattice point to the next, and where roads meet on a slope (a cross street or back
  alley climbing as the street falls, a fork, a slip road) the grading to both stood over the
  carriageway in jagged wedges round the corners (Jet Street, Langrigg Rows): each lattice
  point is let down, by up to `SINK_MAX`, until nothing drawn from it stands over what the
  roads lay (`Ground::sink`, `road_at`, a junction's surface `Fan`). Test
  `the_ground_never_comes_up_through_a_carriageway`; `harness/roads-picture.sh` draws
  junctions as laid, with any ground through them in red (`junction-*.png`, `JUNCTIONS=x,z;..`).
- **Where roads meet** (`roads/ground.rs`, `roads/ground/meet.rs`): each road has a long
  profile of its own (the land along it, smoothed, more for faster roads; pinned to one height
  at each junction, `node_y`, which the most important road through decides; a roundabout and
  a turning head are level). Every strip is level across, so two roads drawn over each other
  must be at one height or there is a step between them. Three rules keep them so
  (`meet::settle`), the roads taken most important first (`Class::rank`, a drawn road before
  a generated one):
  - *The lesser road gives way.* Wherever its carriageway lies over what a more important
    road lays, or its pavements over that road's carriageway (two that leave a junction at a
    narrow angle, a slip road off the bypass, a track along a main road), it takes that
    road's height there. The same inside the junction the two meet at: a side road leaves a
    main road from a landing at the main road's level out to the back of its pavement, and
    two roads of a rank that leave within 60 degrees of each other go out together.
  - *Back to its own line gently.* Beyond, it eases back to its own profile over 16 m or
    more, never more than 6% steeper than its own line (`EASE_GRADE`); a short road between
    two such places shares the distance out.
  - *A junction is drawn straight from its middle to each road's end*, so its middle
    (`node_mid`, `meet::mid_y`) is the mean of the ends of its most important roads only (the
    through road keeps its line, with no hump where a side road leaves steeply), a road that
    is not cut back from the junction (the bypass where a slip road leaves it nearly straight
    on) fixes the middle at its own height, and a road with a lesser one leaving alongside
    it runs straight on as far as that one's end reaches. Round a corner the kerb goes from
    the one road's end height to the next's by its length (`ground::kerb_ys`). A street is
    level with its turning head as far as its own strips stop (`ground::ends`, `head_cut`).
  Not across a bridge or a viaduct: there the roads do not meet (`bridge`, `viaduct` in
  `network.txt`; a road within 10 m of a deck's span is left to its own profile). Tests:
  `town::graph::wheels::roads_that_lie_over_each_other_are_at_one_height` (every pair of
  roads whose strips overlap, within 10 cm, and no corner kerb steeper than 1 in 3),
  `wheels_stand_on_the_roads_as_they_are_drawn` (no step of 10 cm in half a metre anywhere a
  vehicle can be, and no lip), and in the simulation `sim::lip_tests` (a car driven over each
  of the 37 places that had a lip or two roads laid apart). What is left, known and small: two
  roads that leave a junction side by side are each drawn straight from its middle, each
  sloping along its own line, so where both cover the same ground they part by up to 8 cm
  across the wider one (the bypass's slip roads); the ground is 10 to 15 cm under the road at
  a sliver by the kerb at the roundabouts' mouths (`EDGE_MAX`). To look at a place: `AT="x,z" cargo test -p chore_map --release junctions_near --
  --ignored --nocapture` prints the junctions there with each road's trim and heights;
  `laid_at` everything laid over the point.
- **What stands on it** (`map/src/footing.rs`): one question, `footing::at(x, z, who, hint)`,
  answered with the height, the kind of surface (`Kind`: carriageway, pavement, verge, a site's
  paving or raised surface, the promenade, the sands, the pier, a bridge's deck, a stair, a solid
  top, the ground), the level (`Level::Ground` or `Upper`) and, asked for, the normal
  (`Footing::normal`). Nothing else in the simulation or the posing chooses between ground, road
  and deck. Who asks (`Asker`) decides which surfaces count, in a fixed order (`footing::stack`):

  | `Asker` | who | stands on, the topmost first |
  | --- | --- | --- |
  | `Walker` | a townsperson, an animal, a ragdoll or a thing put down where the simulation has it, the player set down (`tp`); the camera | a turn of the Vertical Pier's stair under one at a known height (`Hint::reach`, `Hint::at`); a bridge's deck for one said to be on the upper level (`Hint::on`: the player beside the vehicle he gets out of up there); the pier's deck; the land |
  | `Feet` | whoever is drawn (people's feet, a horse's hooves, a dog, a ewe), what people push or drop | what a vehicle lays down where it stands (a horsebox's floor and its ramp let down, handed over by the simulation each step: `footing::lay`); a bridge's deck for one said to be on the upper level (`Hint::on`: the cob of a trap up there); the pier's deck; the Front as drawn (promenade, sands); the roads' tops (`town::graph::road_top`); a site's paving and raised surfaces (`roads::sites`); the land |
  | `Climber(&World)` | the player on foot | the tops of solid boxes he can reach (`World::top_under`: a wall, a roof, the station's platform); the Vertical Pier's stair; a bridge's deck; the pier's deck; the land |
  | `Wheel` | a vehicle's wheel, driven or left where it stands | the deck of the bridge it is up on (`Hint::on`, `Hint::was`); the pier's deck; the roads' tops as drawn, kerbs and all (`town::graph::wheel_top`: the carriageway's level, never under the land, and the kerb on it), over the Front as drawn (promenade, sands) and a site's paving and raised surfaces, stood on where they are the higher (a kerb drawn over the promenade is a kerb on it); the land |

  Each surface is a provider (`LAID`, `TOPS`, `STAIRS`, `WORKS`, `DECKS`, `PIER`, `UNDER`, `SEAFRONT`, `ROADS`,
  `SITES`, `LAND`; `WORKS` is the building site's: the slab of a house going up for feet, and for
  the climber and a walker set down from a height a scaffold's boarded lifts and the ladders up
  to them, `town/newbuild.rs`), which either covers what is under it (`Lay::On`) or lies over it and is stood on
  where it is the higher (`Lay::Over`). The pier's deck is everyone's who is inside its railings
  (people are simulated on it, where they are drawn: they were on the sands 3.2 m under it; test
  `people_on_the_pier_are_on_its_deck`), but for whoever is known to have been well under it
  (`Hint::at`, `Hint::was`, `Hint::reach`: 1.5 m or more, where the sands lie that far under
  it), who stays on the sands, as a vehicle under a bridge stays on the road below. A new thing to stand on (a bandstand, a jetty) is one
  more provider, put in the stacks of whoever may stand on it: its kind's file hands the
  footing what it lays, as `places/pier.rs` and `places/spire.rs` do; no caller changes.
  `footing` is over the town's builders and `world`, and neither asks it anything (`world` no
  longer reaches up into `town`: what is solid but no box, the Vertical Pier's stair, is a `Keep` its
  tile holds). The answers for feet and for wheels at ground level are kept for the last few
  thousand points asked. People and animals are drawn on the tops the roads lay and vehicles on
  the carriageway as it is drawn, not on the ground, which lies a skin under the roads and, let
  down, as much as 0.6 m under them (a trap's wheels as any vehicle's and its cob's hooves as
  anyone's feet, on the level the trap is on: they were drawn on the land, 4 cm into the road
  and a kerb's height into a pavement, and under a bridge the trap was on; tests
  `a_trap_stands_on_the_road_as_it_is_drawn`, `the_cob_stands_on_the_road_as_it_is_drawn`). A vehicle stands on exactly what is drawn: the roads
  that lie over each other are laid at one height ("Where roads meet", above), so there is no
  step in a carriageway to carry it across. On foot on a bridge the player stands on its deck (he was dropped through
  it to the road below: test `he_gets_out_on_a_bridge_and_stands_on_its_deck`).
  A wheel's answer has two parts: the level of the carriageway (`Footing::road`), carried on
  under a pavement, a kerbed verge or a reservation at the level of the carriageway beside it,
  and the kerb drawn on that (`Footing::kerb`); `y` is the two together, the top as drawn, and
  `Footing::normal` the slope of the first alone (a kerb is a step under one wheel, not a slope
  under the vehicle). A vehicle, driven or left at the kerb, stands by one rule
  (`render::car_frame`): on the road's plane under its middle (`Car::footing`), lifted and
  tipped by the kerbs under its four tyres (`sim::parking::kerb_lift`, `Car::lift`; its height
  is `Car::y`). So one left two wheels up on the flags does not move when somebody starts it
  (a parked tyre was an asker of its own, on the kerbs a driven wheel pressed flat: the car
  dropped a kerb's height into the paving as it woke), a car driven up a kerb rides up it wheel
  by wheel, and with every tyre on the carriageway it stands exactly as it did. A car left on
  the pier rests on its deck (a hatchback goes between the gateway's bollards). Tests
  `a_kerb_car_does_not_move_when_it_is_started`, `kerb_wheels_stand_on_what_is_under_them`,
  `a_car_left_on_the_pier_rests_on_its_deck`.
  Tests: `footing::tests::every_asker_stands_where_the_surfaces_put_him` (every asker, sampled
  over every tile the roads reach and closely on Skelby Pier, the Vertical Pier, the bridges and the
  raised sites, against each answer written out the long way; `..._densely` a metre apart,
  ignored, some minutes; `the_whole_map_against_another_commit`, ignored: every asker's answers at
  8.5 million points written out (`FOOTING_DUMP`) or held bit for bit to another commit's
  (`FOOTING_BASE`) but where `meant` says they were meant to change;
  `what_a_footing_costs`, ignored, the cost of a query and of a frame's
  worth; `how_the_askers_differ`, ignored, prints where two askers stand at different heights); and the surfaces against what is drawn: `feet_stand_on_the_roads_as_they_are_drawn`
  (feet and wheels, against the triangles drawn), `wheels_stand_on_the_roads_as_they_are_drawn`
  (every road driven along both ways on five lines every half metre, over every level
  crossing, bridge, viaduct and culvert: no step, no lip, no lean, the height drawn),
  `roads_that_lie_over_each_other_are_at_one_height`, `every_raised_surface_a_site_lays_is_stood_on`,
  `the_pier_deck_is_stood_on_where_it_is_drawn`,
  `the_spire_is_climbed_tread_by_tread_to_its_look_out`, `the_spires_tile_keeps_it`.
- **Tiles** (`town/graph.rs`): 80 m tiles are the unit of streaming, but only as buckets. A
  tile draws the ground in it, the stretches of road and the junctions whose middle is in it
  (carriageway, kerbs, pavements, verges, centre lines, give-way lines, zebras, bus stops,
  roundabout islands, junction corners kerbed round on a curve, an estate road's grass verge
  carried round them, and two roads that meet end to end at 45 degrees or more cut back and
  kerbed round as a junction is (`roads::build::planarize`, `graph::nodes`), turning heads kerbed round with a pavement that joins the street's and the end of a town road that simply stops kerbed across with the pavement round it, `graph::head_kerb`, `end_kerb`; lamps every 30 m, parked cars), the bridges whose crossing
  is in it, the signs of its junctions, the buildings of the plots and sites whose middle is in
  it, the open spaces' railings and trees, and the fields: fields are the cells of a jittered
  lattice of seeds (no two the same shape) with hedges or walls between them, taking their crop
  from `landuse.txt` at the seed. A hedge is a hedgerow (`town/hedge.rs`, on the atlas
  `tex/hedge.rs`): trimmed along the roads, otherwise trimmed, overgrown, laid or gappy and
  patched with post and wire by a key from where its boundary is; its height, width, lean,
  shrubs (hawthorn, blackthorn, hazel, holly, elder, dog rose), thin places and holes go by how
  far along it a point is; a ditch along some; a field gate stood open in each gateway; now and
  then an oak or an ash. Drawn at three levels of detail like the trees, solid along its own
  footprint; sheep keep `hedge::REACH` clear of its line besides their own clearance, and of the
  boundary of any open space. Harness: scenario `hedges`, `goto hedge|hedgecorner|fieldgate`.
- **The roadside of a country lane** (`town/graph/roadside.rs`; the research is
  `docs/lanes/report.html`, the tasks `harness/tasks/visual/country-lanes.md`): each side of
  every lane and track outside the town is, by the land beside it, open (the moor), walled (rough
  ground, a hill's cover, anywhere with moor across the road or within a field or two) or hedged
  (the lowland). `roadside::plan` cuts each side into pieces of 8 m or less by what `edging_at`
  finds every 2.5 m, and never puts one across a junction, another road's corridor, a bridge or a
  beck, the railway, a farmstead, a named place's ground (a cattle grid's excepted), the camp or
  a tethered cob; a field's gateway about once a field (stone stoops in a wall, timber posts in a
  hedge, a five-bar gate shut). The wall is `drystone::along`: behind the verge (0.45 m beyond
  the corridor), battered, its cope stone by stone near by (on edge, leaning, slabs on a
  coverband, buck-and-doe by the field) and a ridge further off, one piece in seven tumbled into
  the field; the hedge is the fields' hedgerow on a grass bank. A piece is solid as one box and
  is the tile's whose ground the middle of its chord is on. Laid over the surface as cut-out
  strips on the atlas `tex/verge.rs` (`T_VERGE`): the verge grown in over each edge of the
  tarmac and a track's grass crown (`roadside::wear`; the carriageway under them is as it was);
  and along the back of the verge the plants of August by the land, in drifts
  (`roadside::verge_plants`: bracken, foxglove, rosebay, cow parsley gone over, rush, bleached
  tussocks, ling, gorse; crossed cards near by, one card to 200 m). Far off a wall or hedge is a
  low ridge (`roadside_far`). Harness: scenario `country-lanes`; `cargo test -p chore_map
  --release roadside_census -- --ignored --nocapture` prints what is planned along every road.
- **Junctions out in the country** (`town/graph/nodes.rs`, `town/graph/forks.rs`): a corner
  between two arms of one road running on through a junction follows the road's own edges, not
  the straight line between the ends of its strips (`Net::corner_along`, the rim and the ground
  the same); a junction whose roads' first metres go round it in another order than the ends of
  their strips is drawn round by the ends (`Net::round`); the ground is tarmac there only under
  the junction's own outline (`terrain::under_road`); an A road's centre line, and its edge
  line on the side no road leaves, run on across it (`lines_through`). Only where no road into
  the junction draws pavements (A, lane, track, path): a main road or street just outside a
  district keeps its town corners. The grass band beside a country road (`ground_cover`)
  widens by degrees as the road stands higher over the land, from every road near, not by a
  jump at 1.2 m from the nearest one. Where a lane or track
  forks off a road at a shallow angle (`forks::fork`: Leazes Gate off Moor Road, Beacon Lane
  along South Road) the two lie over each other past the junction: the lane's worn verge stays
  off the other's carriageway, an A road's edge line is broken across the lane's mouth, no
  give-way line is painted out in the road, and a track is laid a hair under the bigger road.
  None of it moves a road or a junction, and wheels and feet stand where they did but on the
  country junctions' corners. `cargo test -p chore_map --release fork_census -- --ignored
  --nocapture` lists the forks and any junction leaving tarmac ground bare; `JUNCTION_R=50
  JUNCTIONS=x,z harness/roads-picture.sh` draws one wider, with the paint and the lanes' wear.
  Scenario `country-forks`.
- **Buildings**: the builders (`terrace_row`, `council_block`, `parade`, `shed`, `tower` ...)
  given a frame at any angle (`F::free`); what they make solid is an oriented box (`world::Obb`).
- **Traffic and people** (`sim/graph.rs`): the AI's three junctions are node numbers; a car
  steers for a point ahead on the left-hand lane of its edge (`Net::lane`), follows the turn
  path through a junction (`Net::turn`, clockwise round a roundabout; round a sharp bend
  where two roads join end to end the lanes leave off short of it for a curve of 9 m,
  `Net::bend_back`), and waits at the mouth when it is on the lesser road or entering a
  roundabout and something is moving through. Ordinary traffic keeps out of dead ends
  (`world::through_neighbors`) and is never started heading into one.
  People walk the pavements edge by edge and cross at junctions. The police come from a
  junction 90 to 210 m off, out of his sight and the camera's; with none such, none is sent yet.
- **The bus** (`sim/bus.rs`): the 12 Circular is a named sequence of roads (High Street, Staithe
  Bank, Coast Road, Beckfoot Road, Beck Lane) joined into a loop of junctions, with seven stops
  placed on it by name; each stop has a shelter, a flag and a queue.
- **Signs** (`town/signs.rs`): a name plate at the back of the pavement just round each corner
  of a town junction of three or more roads, facing across the street it names, and where a
  lane leaves a bigger road; a fingerpost wherever a main or A-road meets others (roundabouts
  included) and at some country crossroads, an arm for each way with one or two places and the
  miles to them (each post, plate and lamp half a metre or more from every kerb and out of the
  junction, `Net::clearance`, `signs::off_carriageway`; a test checks every sign and post); "SKELBY welcomes careful drivers" on each A-road or main road as it comes into
  town; the route on each bus stop's flag. The screen shows the street under the district
  (`world::street_at`).
- **The page's map** gets every road as a line with its class and name (`town::map_json`).

### Bridges

Where a `bridge` point says two roads cross without meeting, and wherever a dual carriageway or
an A-road crosses the railway, the more important road is lifted (`roads/ground.rs`, `Deck`):
6.6 m over what is under it across the span, and down again on embankments either side, which
the ground follows; between the abutments the ground goes on at the lower road's own level. The
abutments stand along the road or railway below, at the edge of the way kept clear for it
(`Deck::clear`: its corridor and 2.5 m, or 6.5 m for the line), however skew the crossing, and
the embankments stop square to that line (`Ground::under_deck`; a square of the ground lattice
it cuts is drawn as the two pieces either side of it, `graph::abutment_square`). The tile draws
the deck's soffit and fascias, a parapet each side, the brick abutments and their wing walls on
along the same line for as long as the embankment stands over the ground in front
(`graph::bridges`); the abutments and wing walls are solid. A vehicle carries a
level (`Car::upper`, `footing::Level`): on a deck it stays on whichever level it came in on, at
the deck's height (`footing`'s `DECKS`) and kept between the parapets (`ground::deck_keep`), and
vehicles on different levels pass through each other. Nothing up on a deck is a solid box
(a box has a top and no underside, and would stand in the road below: the bypass's
reservation beam is not solid over a span, `town/furniture.rs`). Whoever is on foot up on the
deck is kept out of its parapets all the same, as they are drawn
(`graph::bridges::parapet_keep`, a `world::Keep` of the deck's tile, which goes by the height of
his feet: he ran through them and dropped to the road). A jump that clears their height clears
them, as it does a wall's. The deck is under a vehicle over the
whole of the way kept clear below it and 8 m of embankment either end, measured square to
that way and not along the deck's own road (`Deck::carries`): the bypass crosses the Skelby
and Moors Line at 36 degrees, and the corners of its deck, left out, dropped a car in the
outside of either carriageway into the cutting (test `a_bridges_deck_reaches_its_corners`). The bypass goes over Langrigg Road (with
a roundabout either side and four slip roads) and over the Skelby and Moors Line; the Coast
Road goes over the Beckfoot Branch. Scenario `bypass-bridge`.

Wherever any other road crosses a beck it goes over on a small stone bridge (`ground::BeckSpan`,
`graph::beck_bridges`): along the stretch where the beck's channel lies more than half a metre
under the road the ground is not graded across it, so the channel and its water run on under the
road (Skel Beck under the Coast Road into the harbour); the road's deck is ground to everyone on
it (`ground::span_y`), with a stone slab under it, a parapet with a coping each side outside the
pavements (solid) and an abutment into the bank at each end.

A solid box belongs to the tile its middle is in (`graph::keep_own`), and a bridge is built by
the tile its crossing is in: so each tile also works out the bridges, small bridges and viaducts
of the eight tiles round it and keeps what of their parapets, abutments and wing walls stands in
it (they were nobody's: the parapet of a small bridge by a tile's edge was solid on one side of
the road only, at five of the becks' bridges, and he walked off the other into the beck). Test
`graph::bridges::tests::nobody_walks_through_a_parapet`: every 2 m along every parapet of every
bridge, viaduct and small bridge, walked at square for 20 m.

A `viaduct` line makes the stretch of road between its two ends a long deck (`Deck::viaduct`):
level from the land at one end to the land at the other, the road eased onto it over 50 m
either side, and the ground under it left as it lies. Its deck is ground to everyone on it:
`world::ground_y` (`ground::height`) answers the deck's height anywhere on its road, pavements
and parapets (`ground::viaduct_y`), so people walk its pavements, a man stood on it stays on it
and a car on it is on the upper level (`car_upper`); the terrain is drawn from the land itself
(`ground::land`). The tile builds it on brick arches about 17 m apart (`graph::viaducts`):
piers on footings in the land, the arches' undersides, spandrel walls up to a parapet each
side with a stone coping and a string course, sodium lamps on its pavements, and the piers and
parapets solid (each bay's parapet in four lengths end to end along the road's edge: one box to
a bay left a gap at the pier on the outside of a bend, 0.8 m wide where Viaduct Road turns, and
he walked through the parapet there); where the land comes up under a span it is filled. Nothing generated meets its
road on the span or passes under it. On foot he walks under its open arches all the same: the
deck is the ground only to whoever is up on it, and whoever is known to be under it (by the
height of his feet, `Hint::at`, `Hint::reach`) is on the land there (`footing`'s `UNDER`); the
boxes that stand up on the deck, its parapets and lamps, have a top and no underside, and are
over the head of whoever is `world::HEADROOM` (2.25 m) and more under the deck
(`World::collide_circle_at`: they were walls across every arch from the land up); the piers and
the bays the land fills stop him as they should. Tests
`graph::bridges::tests::he_walks_under_the_viaducts_arches` (every open bay walked under, every
filled one and every small bridge over a beck keeps him out), `he_runs_under_the_viaduct`.
Nobody walks under a small bridge over a beck: its parapets keep him out, as before, and the
land under it is not the channel's bed carried through (a metre's step at the Coast Road's). Skelby Viaduct (`viaduct -1320,-735 -1340,-1030`) carries
Viaduct Road on the trackbed of the closed line north of Skelby Station over Skel Beck at about
13 m, from Moor Road (where the level crossing was) to the hillside, where it turns west along
the hill to Raven Howe Road; the town lies below it to the east and the moor rises behind it to
the west. Scenario `viaduct`.

## The plan files under it

The older plan of the town as 80 m blocks (38 by 38, x from -2800 to 240, z from -1680 to 1360)
is still read for what the network does not say:

- `height.txt`: the height in metres at the middle of each block; the ground is a smooth
  surface through them (Catmull-Rom) with a metre or two of roll (more on the moor), flat east of
  x = 150. Keep neighbouring town blocks within 10 m (town streets steeper than 16% fail
  `town_streets_are_gentle_and_the_front_is_flat`); moor can step 25 m. Within 400 m of the
  west, north and south edges it gives way to the procedural hills (`plan::weight`, `world::CALM`).
- `landuse.txt`: one character a block, of which the country ones decide what a field is
  (`,` pasture, `"` hay meadow, `c` crop, `w` broadleaf wood, `f` pines, `^` open moor) and how
  rugged the land is; the town ones only matter as far as a field seed falls on them.
- `areas.txt`: the names of the country (shown as the district where no district of the
  network is).
- `landmarks.txt`: only where the pier is built (the named places are the network's; the
  viaduct is the network's `viaduct` line).
- `streets.txt`: one street name a line, the names the generators give out first (add new ones
  at the foot: names are picked by their place in the list).

## From a distance

`map/src/town/graph.rs`, `far_tile` and `far_ground_graph`, give for any tile a cheap stand-in
for what will be built there: its ground textures, its roads as strips, its houses as boxes,
the cooling towers and the gas holder (`place_far`, each kind's `far`), its woods as blobs; (the house boxes are
drawn whether or not the tile is loaded, so each lies wholly inside its real building: half a
metre in from the walls, under the eaves, its roof the real roof's pitch half a metre lower,
from the same frame the builder uses, `far_tile`, `far_roof`, `flats_on`); the low landmarks
(church, market, shops, pubs, post office, bus station) as boxes drawn only where their tile is
not loaded, so they neither pop in at 320 m nor show through the real building; and after dark
(`FarCell::lit`, `lit_soft`, shown only when the lamps are on) the lit windows on the houses'
fronts, every street lamp with its pool of orange on the road, the illuminations along the
Front and the red lights on the power station. The renderer draws these out to 1.9 km
(`render.rs`, `Far`); and wherever the camera is, the skyline (`town::skyline_cells`, a layer of
nodes of its own): the tiles a `hill` covers, so The Quarry stands on the skyline from the pier,
2.3 km off, with its crag's face as a stand-in (the same rock, coarse, in one colour) always
drawn a little inside the real one (`quarry::far`, `rock::Crag::far`), and the tiles of any kind of place whose `PlaceKind::skyline` is set (Beck Lane
Ground, its stands, roofs and floodlights; another tall landmark seen across the town, the
cooling towers or Raven Howe's mast, is that flag in its kind's file).
The client's camera does not cut these off: its far plane (2.4 km) only bounds a culling frustum
that Bevy tests without it, under a projection with no far plane (`webgpu/src/sky.rs`). A new kind of place wants a `far` stand-in in its file as well as its builder, or
it will pop in at 320 m: `far_tile` asks it for the sites in a tile and for the places without a
site whose point is in it (the viaduct's deck and piers and its lamps, the kiosk and its light,
the gateposts, the camp's paddock fence).

## The places of the story

The second half of `docs/STORY.md` is played at these (scenes name them in `place` lines,
`docs/STORY_PIPELINE.md`; `place <name>` finds them by any part of the name):

| Place (exact name) | Kind | Where | Scenario |
| --- | --- | --- | --- |
| `Skelby Viaduct` | `viaduct` | on the deck of Viaduct Road over Skel Beck, (-1320, -900); `place` stands you on its east pavement | `viaduct` |
| `The Phone Box, Kiln Garth` | `phonebox` | the back of Church Street's west pavement at the corner of the Kiln Garth terraces, across from the market (-667, -645) | `phone-box` |
| `The Moor Lane` | `gate` | the gateposts where Raven Gill Lane (a track) leaves Raven Howe Road below the mast (-1858, -1254) | `moor-camp` |
| `The Camp, Raven Gill` | `hide` | the end of Raven Gill Lane in the fold beyond Raven Howe (-2556, -1566), on its pitch `Raven Gill`, the grazing `Raven Gill Intake` beside it climbing the ridge to the west (the fold is the `rise` lines: a dip 3 m deep round the pitch, the ridge 13 m high 64 m west of the camp's point, a bank 5 m high to the north) | `moor-camp`, `ending-camp` |
| `The Quarry`, `The Shooting Box`, `Quarry Car Park`, `Keld Wood Gate` | `trig`, `folly`, `place`, `gate` | the summit of The Quarry (-1950, 250), 146 m; the shooting box on its south-west shoulder; the car park off Keld Lane (-2051, -310) on its `pitch` with the trust's board ("National Trust Me Bro"); the gate where Quarry Lane meets Keld Wood Path. The hill's paths: Quarry Lane, Keld Wood Path, Quarry Steps (from the col), Folly Path, Rigg Path (on over Blea Rigg past the mine). Its rock, gates, boards and the mine's traces are `town/quarry.rs`; the cap of cloud before rain is `weather.rs` (harness `cap`) | `quarry` |
| `Maureen's door`, `Number 14 Garth Road`, `Number 31 Garth Road` | `door` | front doors on Garth Road, the first two on the west side facing The Green and Back Green, the third on the east side south of The Green | `safe-houses` |
