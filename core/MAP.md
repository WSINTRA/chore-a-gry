# The map plan

The middle of the map, 38 by 38 blocks (3040 m) with the sea on its east side, is designed. It is
six text files in `core/map/`, compiled into the core with `include_str!` and parsed once
(`core/src/plan.rs`). Edit a file, rebuild, and the map changes. A mistake stops the game with the
file and line (`cargo test -p chore_core --release plan` checks it in a few seconds).

    cargo test -p chore_core --release map_overview -- --ignored --nocapture

prints the map as it will be built (the plan and the procedural land round it), the landmarks with
their coordinates, and the named roads. In the game, `M` shows the same thing as a map.

## The grid

Roads run every 80 m: line `i` north-south at x = -240 + 80 i, line `j` east-west at
z = -240 + 80 j. Block (`ci`, `cj`) lies between lines `ci`, `ci + 1` and `cj`, `cj + 1`; its middle
is at (-200 + 80 ci, -200 + 80 cj). North is -z, east (the sea) is +x. The plan covers columns
`ci` -32..5 and rows `cj` -18..19: x from -2800 to 240, z from -1680 to 1360. Column 5 is the
promenade and sands, column 4 the blocks facing the sea. The start is in block (2, 3), the wagon
on the green in block (2, 2).

Every grid file has 38 rows (north first) of 38 entries (west first). Lines starting `#` are comments.

## `landuse.txt`: what each block is

One character per block.

| | Town | | Country |
| --- | --- | --- | --- |
| `S` | council semis | `,` | pasture |
| `O` | terraces | `"` | hay meadow |
| `T` | tower blocks or deck-access flats | `c` | crop |
| `M` | town centre: shop parades | `w` | broadleaf wood |
| `I` | works | `f` | pine plantation |
| `B` | guest houses facing the sea (column 4) | `^` | open moor |
| `p` | a green or park | `F` | farmyard (a `farm` label on it puts its name on a board at the gate) |
| `l` | supermarket and car park | `=` | the beck (flows west to east through the block) |
| `.` | promenade and sands (column 5, all of it) | `?` | left to the procedural rules |

`p` and `l` take the district of the town blocks round them. A run of `=` along a row is the
beck. Its channel winds from side to side of the row and widens into pools
(`world::beck_course`, a function of x alone, so it runs on from block to block); where
`roads.txt` leaves a road across it there is a stone road bridge at the block's edge, a `path`
or a `track` crosses on a narrow stone bridge, and where the road is left out (`none`) the water
simply runs through. Some blocks have stepping stones. The row may run on into the sea-front
column (one `=` in the `B` column): give that block a `harbour` landmark and it is the Coble
Landing, with the beck in a walled channel, and the block of sands beyond it gets the outfall.
The outer two rings (not the sea side) are `?` so that the procedural country comes a little
way in.

## `height.txt`: the lie of the land

One number per block: the height in metres of the ground at the middle of the block. The game
draws a smooth surface through them (Catmull-Rom), adds a metre or two of small-scale roll (more
on `^` moor) and flattens everything east of x = 150 to nothing, so the front is always level
whatever the last three columns say. Keep neighbouring town blocks within 10 m of each other
(streets steeper than 14% fail a test); moor can step 25 m.

## `areas.txt`: names

The same grid of one-character keys, then a blank line and one `key Name` line per key. The name
is what the screen shows as the district and what jobs call a place that has no landmark. `.`
means no name (use it only under `?`).

## `landmarks.txt`: named places

    kind  ci  cj  facing  Name of the place

`facing` is the way its front looks: `N`, `S`, `E` or `W`. One landmark per block; a landmark of
several blocks (the viaduct) is a line per block with the same name. Each name gets a point on
the map at the middle of its block (`M`, and the name shows on the round map when you are near).

| Kind | What is built | Stands on |
| --- | --- | --- |
| `church` `market` `busstation` `scrapyard` `football` `allotments` `cemetery` `school` `field` `pub` `postoffice` `chippy` `shops` | takes the whole block inside its pavement (`core/src/town/places.rs`) | any town block |
| `amusements` | the sea-front block with arcades and bingo all along | `B` |
| `power` `gasworks` | cooling towers and a stack; a gas holder | `I` |
| `pier` | the pier | `.` |
| `viaduct` | 80 m of the brick viaduct, running north-south through the block; its deck is level with the ground at the south end of the run, and carries the branch line's rails | any country block |
| `rail` `station` | plain track of the branch line north-south through the block (a level crossing where a road is left across it at the block's north or south edge), and its terminus: platform, station house, a two-car unit standing in, the yard on the east side (`core/src/town/rail.rs`) | any country block but the beck |
| `harbour` | the Coble Landing (`core/src/town/water.rs`) | `=` in the sea-front column |
| `mast` `trig` `enginehouse` | on the middle of the block | `^` |
| `fair` `coursing` `horses` | the horse-fair field; a coursing field; cobs turned out loose | `,` |
| `farm` `green` `camp` `bridge` `place` | nothing: a name and a point on the map | anything |

Work is posted (a noticeboard, a blue `W` on the map) at every `postoffice`, `pub`, `chippy`,
`market`, `shops`, `scrapyard`, `busstation`, `amusements` and `fair`, and at the wagon. Jobs send
you to landmarks by name: scrap is weighed in at the `scrapyard`, car-boot stock goes to the
`market` or the `fair`, lifts go to the pier, the church, the bus station and so on; market day
is worked on the `market`, a match-day fare goes to the `football` ground, and a cob is driven
from the nearest `horses` field to the `fair`.

A landmark also has its people (`core/src/crowd.rs`, `place_spots`): traders and browsers at
the `market`'s stalls, queues at the `busstation`, drinkers at a `pub`, the crowd (afternoons)
and a kick-about (evenings) at the `football` ground, dealers at the `fair`, holders on the
`allotments`, anglers on the `pier`, and so on, by the part of the day. Its name is written up
on it: a fascia on a `pub`, a board at the `market`, `shops`, `chippy`, the farms and the works
gates, the running-in boards of the `station`.

## `roads.txt`: road classes, and the roads that are not there

A road's class is normally taken from what stands on either side of it: a street (16 m kerb to
kerb, parking) beside the centre, the works or the sea front; a terraced street (10.4 m, wide
flags, cars half on the pavement) in the terraces; an estate road (12.8 m, grass verges, the odd
tree) among semis and flats; a lane (7.2 m, no markings) between fields. `roads.txt` overrides
that for a stretch of one road line:

    class  ns|ew  line  from  to  Name

`main ns -8 -18 20 Langrigg Road` makes the north-south road on line i = -8 a main road from
cross line j = -18 to j = 20. Later lines win. Classes:

| Class | What it is |
| --- | --- |
| `main` | hatched middle, bus stops, no parking; out of town a two-lane country road with a centre line |
| `street` `estate` `terrace` `lane` | as above, chosen rather than left to the rule |
| `road` | whatever the rule gives, but kept (the drafting tool will not close it) and named |
| `track` | a farm track or drive: two ruts between the hedges. It can be driven, but no traffic is sent down it |
| `path` | a footpath, a ginnel between yard walls in the old town, a snicket on an estate: people only |
| `none` | no road at all: the fields, the wood, the green or the yards run straight across |

    merge  ci0  cj0  ci1  cj1

leaves out every road *between* the blocks of that rectangle, making one holding of them: a
field of several blocks (cut by a hedge or two of its own on no grid, `town::inner_lines`), a
wood, a stretch of open moor.

What follows from a road being left out (`world::Road::drivable`, `exists`):

- **Traffic** only ever uses roads that are there (`world::neighbors`), and ordinary traffic
  keeps to the *through* network, what is left when every dead end is trimmed back to the
  junction it leaves (`world::through_node`), so nobody has to turn round in a lane. The
  police will follow you up a dead end. Tests: `the_roads_that_are_left_still_join_up`
  (`world.rs`), `traffic_keeps_to_the_roads_that_are_there` (`sim.rs`).
- **Pedestrians** still walk from block corner to block corner and so cross a missing road as
  they would a real one; walls and hedges built across a closed gap stop 3.5 m short of the
  corners to let them through.
- **The ground**: fields lose the hedge on that side and run to the block's edge; a wood's
  trees carry on; in the town the gap is back yards and outhouses behind a brick wall (the
  terraces and the centre), a strip of green with trees and a hedge (the estates) or a fenced
  yard of skips (the works) (`town/lanes.rs`, `infill`).
- **Jobs** pull up on a side of a block that has a road (`world::road_side`).
- **The map** (`M`) draws the land across a missing road and a dashed line for a track or path.

The head of the file is written by hand (the main roads, the beck's bridges, the branch line,
a few through lanes). Below the marker line it is a draft made by `tools/townplan.py`, which
merges country blocks into holdings, turns some lanes into tracks and paths or leaves them out,
and closes streets in the town, checking as it goes that every junction left with a road can
still be reached and every block people are sent to keeps a road. It is seeded: run it again
and it writes the same thing. Edit the head and re-run, or edit the draft and do not.

## `streets.txt`: street names

    ns|ew  line  from  to  Name

Every stretch of road, track or path has a name (a test fails if one has not). The names in
`roads.txt` are copied here; the rest are drafted by `tools/townplan.py` in the register of the
place: *Alma Terrace* and *Balaclava Terrace* in the terraces, *Coble Row* and *Scaur Steps* by
the front, *Whinney Garth* and *Westerdale Avenue* on the estates, *Rolling Mill Lane* in the works,
*Intake Lane* and *Sandy Lonnen* in the country, *Kirkgate* and *Finkle Street* in the centre.
To change one, add a line under the "kept by hand" marker at the foot of the file: it wins, and
a re-run of the tool keeps it.

The names show in the world: a name plate at each town junction for each street leaving it,
and for a lane where it leaves a main road; a fingerpost wherever a main road meets other roads
and at some country junctions, an arm for each road with one or two places and the miles to
them (`town/signs.rs`, `fingerpost_arms`); "SKELBY welcomes careful drivers" on each main road
in; the route on each bus stop's flag. The screen shows the street under the district
(`world::street_at`).

## The edge

Outside the plan, and in its `?` blocks, the old procedural rules apply (`world.rs`). The join:

- **Height.** Within 400 m of the west, north and south edges (`plan::BLEND`) the ground is a mix
  of the plan's surface and the procedural one, all plan at 400 m in and all procedural at the
  edge itself (`plan::weight`), so there is no step. The procedural hills are also held to 30% of
  their height at the edge and grow back over the next mile (`world::CALM`).
- **Land use.** The plan's outer two rings are `?`, and the first three blocks outside the plan
  are always open country (`world::GREEN_BELT`), so fields meet fields; procedural towns start
  beyond that. The sea-front column is `B` to the top and bottom and carries straight on.
- **Roads.** The class rule is the same both sides, and main roads on lines i = 4 + 12 n and
  j = 8 + 12 n continue as main roads outside (the plan's own three are on such lines).

## From a distance

`core/src/town/far.rs` gives, for any block, a cheap stand-in for what will be built there from
the same plan and rules: its ground texture, buildings as boxes, woods and hedges. The renderer
draws these out to 1.9 km (`render.rs`, `Far`). A new landmark kind wants a few lines there as
well as its builder in `town/places.rs`, or it will pop in at 320 m. It follows the roads that
are left out too: no carriageway, no hedge on that side, the holding's inner hedges
(`inner_lines`), and the beck's trough where the channel winds. Things that are chosen at
random and show from a distance are chosen by hash so that the two agree: hedgerow trees
(`town::hedge_trees`), the trees on a green (`park_trees`) and the beck's banks (`beck_trees`),
which market stalls are up (`crowd::market_stall`).

## What is still on the grid

Roads still only run along the 80 m lines and meet at its crossings: leaving roads out makes
T-junctions, dead ends and big irregular holdings, but no road bends. A free-form road network
is to replace the lattice. The parts written to survive that are the ones that work from "a
place with a position and a facing" or "a named stretch of road": `crowd::place_spots`, the
sign builders of `town/signs.rs` (`name_plate`, `fingerpost`, `town_sign`, `bus_flag`), the
jobs at places, and the bus, whose route is a list of junctions in one function
(`bus::route`). The parts that go by block or by line number, and will need a new source, are
`crowd::spots`, `signs::cell_signs`, `signs::street`, `signs::fingerpost_arms`,
`signs::town_sign_at`, `world::street_at` and the `streets.txt` numbering itself.

## The road network (the town off the lattice: `?roads=new`)

Everything above describes the town on its 80 m lattice, which is still what the game builds by
default. `core/map/network.txt` is a second design of the same town in which roads go where they
are drawn: A-roads in long curves with roundabouts, a dual-carriageway bypass with slip roads,
old main roads that bend and meet at angles, terraces in small grids each at its own angle,
council estates of loops and banjos, private closes, a beck that meanders, a coast that curves.
`core/src/roads.rs` and `core/src/roads/*.rs` turn it into a graph (junctions and curved edges
with a class each), `core/src/town/graph.rs` builds the world on it tile by tile, and
`core/src/sim/graph.rs` runs traffic and people on it. Open the game with `?roads=new` (harness:
`--roads new`, or any scenario named `new-*`) to see it; native tools and tests take
`CAG_ROADS=new` in the environment.

    CAG_SLOT=<yours> harness/roads-picture.sh      # the map as PNGs -> harness/out/roads/
    cargo test -p chore_core --release roads::                       # the graph's own tests
    CAG_ROADS=new cargo test -p chore_core --release graph_          # the town built on it

Look at `harness/out/roads/town.png` (and `overview.png`, `close-*.png` at 2 px to the metre)
after every change to the file: the picture is how the layout is judged.

### `network.txt`

Coordinates are metres, `x,z` with x east and z south (the game's own). One thing per line; a
line that starts with white space continues the one before; `#` starts a comment.

| Line | Meaning |
| --- | --- |
| `road <class> "<name>" [oneway] [straight] : x,z x,z ...` | a road as a smooth curve through the points (`straight`: a polyline). Classes: `dual a main street estate terrace alley lane track path` (widths, pavements, speeds and parking are `roads::Class`) |
| `junction roundabout\|mini\|signals x,z [radius]` | the kind of the junction nearest the point (others are plain give-ways) |
| `bridge x,z` | the roads that cross here do not meet |
| `water <width> "<name>" : points` | a beck; 6 m and wider stops generated streets |
| `rail "<name>" : points` | railway: nothing generated crosses it; authored roads cross on the level |
| `coast : points` | the shore, north to south |
| `district <pattern> "<name>" [key=value ...] : outline` | local streets are generated inside the outline. Draw it along the roads that bound it |
| `area <kind> "<name>" : outline` | open space or one big site, no streets or plots: `park green field pasture fair docks quay prison basin` |
| `place <kind> "<name>" x,z` | a landmark. Kinds with a builder (`church market pub school ...` as in `landmarks.txt`, and `supermarket power gasworks warehouse station`) take a 64 m site beside the nearest authored road; `farm camp mast trig hide ...` stand at the point |

Roads need no junction list: wherever two cross, or one ends on another (within 9 m), there is
a junction, and junctions within 13 m of each other are one. End a road exactly on a point of
another's list to be sure of it. A stretch under 14 m that leads nowhere is dropped as an
overshoot. `cargo test roads::` fails with the place if roads cross without meeting, a bend is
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
to the nearest road. Street names come from `streets.txt` (those ending as that kind of street
does), then from word lists.

Plots are laid along both sides of every edge by its district's kind (`layout::plots`): terraced
houses, pairs of semis, shops on main roads and in the centre, guest houses on the front, works
units, flats; anything that would stand in a road, water, an open space or another plot is left
out, so houses follow the curve of their street and stop for junctions.

### How the world is built on it

- **Ground** (`roads/ground.rs`): the plan's heights (`height.txt`, moved with the coast) with
  the becks cut in, graded level across every road and for a few metres beyond, on a 4 m lattice.
  `world::ground_y`, `terrain` and `surface_y` answer from it when the graph is on.
- **Tiles** (`town/graph.rs`): 80 m tiles are still the unit of streaming, but only as buckets.
  A tile draws the ground in it, the stretches of road and the junctions whose middle is in it
  (carriageway, kerbs, pavements, verges, centre lines, give-way lines, zebras, bus stops,
  roundabout islands, turning heads, lamps every 30 m, parked cars), the buildings of the plots
  and sites whose middle is in it, the open spaces' railings and trees, and the fields: fields
  are the cells of a jittered lattice of seeds (no two the same shape) with hedges or walls
  between them, taking their crop from `landuse.txt` at the seed.
- **Buildings**: the lattice town's own builders (`terrace_row`, `semi_pair`, `parade`, `shed`,
  `tower` ...) given a frame at any angle (`F::free`); what they make solid is an oriented box
  (`world::Obb`). Landmarks keep their square 64 m sites, turned to the nearest of N, S, E, W.
- **Traffic and people** (`sim/graph.rs`): the AI's three junctions are node numbers; a car
  steers for a point ahead on the left-hand lane of its edge (`Net::lane`), follows the turn
  path through a junction (`Net::turn`, clockwise round a roundabout), and waits at the mouth
  when it is on the lesser road or entering a roundabout and something is moving through.
  People walk the pavements edge by edge and cross at junctions.
- **The page's map** gets every road as a line with its class and name (`town::map_json`).

Not yet on the graph (they still do lattice arithmetic, so the lattice town stays the default):
the jobs and their boards, the bus, street signs and fingerposts, the people of ordinary blocks,
the viaduct's approach, and the bypass bridge over Langrigg Road, which the graph has (no
junction, slip roads, two roundabouts) but the ground does not: both roads are at one height.
