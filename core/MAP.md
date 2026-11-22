# The map plan

The middle of the map, 38 by 38 blocks (3040 m) with the sea on its east side, is designed. It is
five text files in `core/map/`, compiled into the core with `include_str!` and parsed once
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
| `p` | a green or park | `F` | farmyard |
| `l` | supermarket and car park | `=` | the beck (flows west to east through the block) |
| `.` | promenade and sands (column 5, all of it) | `?` | left to the procedural rules |

`p` and `l` take the district of the town blocks round them. A run of `=` along a row is the
beck: each block gets a channel through its middle, and where the roads cross it at the block's
west and east edges there is a stone bridge face. The outer two rings (not the sea side) are `?`
so that the procedural country comes a little way in.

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
| `viaduct` | 80 m of the brick viaduct, running north-south through the block; its deck is level with the ground at the south end of the run | any country block |
| `mast` `trig` `enginehouse` | on the middle of the block | `^` |
| `fair` `coursing` `horses` | the horse-fair field; a coursing field; cobs turned out loose | `,` |
| `farm` `green` `camp` `bridge` `place` | nothing: a name and a point on the map | anything |

Work is posted (a noticeboard, a blue `W` on the map) at every `postoffice`, `pub`, `chippy`,
`market`, `shops`, `scrapyard`, `busstation`, `amusements` and `fair`, and at the wagon. Jobs send
you to landmarks by name: scrap is weighed in at the `scrapyard`, car-boot stock goes to the
`market` or the `fair`, lifts go to the pier, the church, the bus station and so on.

## `roads.txt`: road classes

A road's class is normally taken from what stands on either side of it: a street (16 m kerb to
kerb, parking) beside the centre, the works or the sea front; a terraced street (10.4 m, wide
flags, cars half on the pavement) in the terraces; an estate road (12.8 m, grass verges, the odd
tree) among semis and flats; a lane (7.2 m, no markings) between fields. `roads.txt` overrides
that for a stretch of one road line:

    class  ns|ew  line  from  to  Name

`main ns -8 -18 20 Langrigg Road` makes the north-south road on line i = -8 a main road from
cross line j = -18 to j = 20. Classes: `main` (hatched middle, bus stops, no parking; out of town
it becomes a two-lane country road with a centre line), `street`, `estate`, `terrace`, `lane`.
The grid itself never changes: only how much of the 16 m between blocks is carriageway, where
the traffic keeps to in it (`world::Road::lane`), and how it is marked and dressed.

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
well as its builder in `town/places.rs`, or it will pop in at 320 m.
