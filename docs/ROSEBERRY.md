# Roseberry Topping: research and hand-off

Research for a replica of Roseberry Topping in Skelby's countryside. It covers the real hill, the
real hill turned into the game's map, and what to build, keep for later or leave out. The task
list for the map agent is `harness/tasks/roseberry.md`. Sources are numbered `[n]` and listed at
the end. Anything marked *(est.)* is my estimate from the open elevation model or from reading the
walk descriptions, not a published figure. Anything marked *(unverified)* is general knowledge that
I could not confirm from a source.

## 1. Summary

- **What it is.** A 320 m outlier of the North York Moors (OS grid NZ579126; 54.5054 N, 1.1074 W)
  [1]. It stands about 210 m above Newton-under-Roseberry and the Cleveland plain below it to the
  west and north. To the east a saddle at about 237 m joins it to Newton Moor (prominence 81 to
  82 m) [1][9][13].
- **Its shape.** Before 1912 it was a "sugar loaf" [1][8]. In May 1912 part of the sandstone cap
  slipped away [1][4][5]. That left today's lopsided half-cone: a jagged crag and scree on the
  west and north-west side, and a smoother cone and summit ridge to the south and east. Locals
  call it the "Yorkshire Matterhorn" [8].
- **Its rock.** A hard Middle Jurassic sandstone cap sits on soft shales, mudstones and thin
  ironstones, on a base of harder sandstone [1][3][8]. Old workings pit the hill: ironstone (the
  Roseberry Mine on the south side, 1870s to 1924), jet, possibly alum, and a small quarry by the
  summit [1][4][6][7].
- **What covers it.** Fields and dry-stone walls round the foot, and the bluebell woodland of
  Newton Wood on the lower western slopes [6][10]. Above those, bracken slopes, then heather and
  bare eroded sandstone at the top [6][10][12]. Heather moor runs on east over the saddle.
- **What people built on it.** A trig pillar on the summit [9][15]. A small, late-18th-century
  domed "shooting box" on a terrace on the south-west slope [11]. The Cleveland Way spur with its
  long flight of steps on the east side [6]. The stepped path up from Newton [6][7]. A car park
  at Newton on the A173 [7].
- **Proposed game version.** Build it at **0.55 scale**: the same scale for both height and
  distance, so the real gradients and the real "crooked cone" proportions are kept. Rotate it
  **+70°** so the town sees the famous profile.
  - The summit would be at about **(-1950, 250), 146 m**. That is the highest point in the
    heartland; Skelby Moor tops out at 98 m.
  - It would stand on the west fields between the bypass and Keld Lane, joined by a saddle
    (about 100 m) to a raised north end of Blea Rigg.
  - It would be 1.6 km from the Market Place and 1.9 km from The Green.
  - Its collapsed face would look north towards Moor Road. From the town it would read as a cone
    with a long slope on its left and a sheer drop on its right.
  - Section 6 gives the reasons and the alternatives.

## 2. The real hill: dimensions and profile

### 2.1 Key figures

| Figure | Value | Source |
| --- | --- | --- |
| Summit height | 320 m (1,049 to 1,050 ft) | [1][8][9] |
| Prominence (drop to its col) | 81 m [1], 82 m [9][13] | |
| Col (saddle) towards Newton Moor | about 237 m, about 500 m east of the summit | 320 − 81 [1]; the elevation model gives 236 m [14] |
| Newton Moor, beyond the col | about 290 to 300 m, about 950 m east | [14] *(est.)* |
| Newton-under-Roseberry car park (NZ570128) | about 105 m, about 920 m west (bearing 283°) | [7][14] |
| Shooting box (NZ577123) | about 220 m, about 335 m south-south-west (bearing 210°) | [11][14] |
| Plain to the north and west | 100 to 125 m within 700 m to 1 km | [14] |
| Long shoulder to the south (towards Airey Holme and Great Ayton Moor) | 180 to 220 m out to 1 km | [14] |
| Captain Cook's Monument, Easby Moor (NZ590100) | Easby Moor 324 m; obelisk 50 ft [16] or 60 ft (18 m) [17]; about 2.8 km at about 157° | [16][17][18] |
| Middlesbrough | about 11.4 km to the north-west (about 312°) | [13] |
| Great Ayton village green (NZ562106) | about 2.6 km at about 220° | [10] |
| Guisborough | about 5 km to the north-east *(est.)* | |
| Roseberry Mine | south side of the hill, "1.5 km south of Newton" | [4] |

**Footprint.**
- On the free (west and north) sides, the 150 m contour lies about 400 to 500 m from the summit
  and the 110 m plain about 700 m out.
- The steep cone (above about 230 m) is about 400 m across.
- Eastwards there is no free foot: the hill runs into the saddle and the moor. To the south a long
  shoulder runs out at about 200 m.
- Taken together, the part that reads as "the hill" is about 1.2 km west to east and 1 km north
  to south *(est. from [14])*.

### 2.2 Radial profiles (real metres)

These are heights along eight rays from the summit, in real metres. From 150 m outwards they are
read from the EU-DEM 25 m elevation model [14]. Inside 150 m they are corrected by hand: the model
flattens the summit to 285 to 291 m and does not show the crag at all, so I added the documented
320 m summit and the crag. The summit point is taken as [1]'s coordinate. **Use these for the
shape, not to the metre.**

| Real ray | 0 m | 50 m | 100 m | 150 m | 200 m | 300 m | 400 m | 500 m | 700 m | 1000 m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| N (0°) | 320 | 305 | 280 | 244 | 227 | 200 | 171 | 154 | 125 | 120 |
| NE (45°) | 320 | 312 | 290 | 261 | 248 | 226 | 208 | 197 | 202 | 211 |
| E (90°) | 320 | 315 | 305 | 273 | 262 | 242 | 236 | 236 | 260 | 299 |
| SE (135°) | 320 | 308 | 285 | 263 | 252 | 233 | 219 | 208 | 190 | 187 |
| S (180°) | 320 | 305 | 275 | 249 | 238 | 227 | 220 | 211 | 197 | 182 |
| SW (225°) | 320 | 300 | 272 | 251 | 239 | 218 | 199 | 172 | 137 | 160 |
| W (270°) | 320 | 290 | 265 | 244 | 227 | 191 | 156 | 131 | 112 | 104 |
| NW (315°) | 320 | 292 | 266 | 248 | 224 | 181 | 152 | 131 | 111 | 102 |

What the rays show:
- **W and NW** are the steep free sides. They fall 190 to 210 m in 500 to 700 m, an average of
  about 35% (19°) between 100 and 400 m out.
- **N** is nearly as steep.
- **E** drops along the summit ridge to the 236 m col, then climbs to Newton Moor.
- **S and SE** fall gently over the long shoulder. The SW ray rises again at 1 km onto Cliff Rigg,
  the whinstone ridge of the Cleveland Dyke near Great Ayton [19].

### 2.3 Profiles by side (what each view looks like)

- **From the west (Newton, the A173).** A steep, nearly symmetrical cone rising out of the trees
  of Newton Wood. Just below the summit, on its right-hand (north-west) shoulder, is a pale scar:
  the crag and its scree. Sources disagree on which side failed. [4] says the northern slope
  slipped; the National Trust's walk says the western side changed shape [10]. The photographs
  of the crag [21] fit a face looking west to north-west.
- **From the north-west (Middlesbrough, Nunthorpe, Pinchinthorpe).** This is the "Matterhorn"
  that Teessiders know: a thumb with one sheer side, standing out from the moor edge behind it
  [8][21].
- **From the east (the Cleveland Way off Newton Moor).** The summit ridge rises over the saddle.
  The summit's left (south-west) end looks cut off. The stone steps climb the near slope [6][21].
- **From the south (Airey Holme, Great Ayton Moor).** The broad, gentler shoulder rises to the
  peak. The shooting box sits on its terrace partway up [11][12][21].

**The summit** is a short, narrow ridge running roughly east from the highest point.
- Sandstone slabs and outcrops ("summit rocks") [21].
- A white-painted OS trig pillar [15][21].
- On its edge, a sudden drop "into the old quarry" [6].
- The crag drops away on the west and north-west.
- Reaching the ridge from the west path takes "a brief scramble" [6].

### 2.4 The 1912 collapse

- **Date.** May 1912 [4]. (Wikipedia's article on the hill gives only the year [1].)
- **Causes given.**
  - Ironstone mining, restarted beneath the hill in 1907 [4].
  - Exploratory workings and old jet workings on the northern slope [4].
  - A geological fault [1][8][10].
  - Heavy rain or "extreme weather events" [4][5].
- **The modern view.** The soft beds under the cap would probably have failed anyway, and mining
  "has probably had some effect" [4]. One geology guide describes the slip as part of the massive
  sandstone cap moving downhill, carrying the beds below it with it as a scree [3]. That guide also
  notes a large rotational landslide on the south side [3].
- **Its legacy.** The new shape drew sightseers from then on [5].

## 3. Geology and surface

| Height band (real) | Rock and surface | Vegetation |
| --- | --- | --- |
| 300 to 320 m | Massive Jurassic sandstone cap: slabs, outcrops, the crag edge, the summit quarry pit, bare trampled sandstone and peaty soil [1][3][6] | Heather, bilberry and grass in patches; the paths bare; sheep graze up here [21] |
| 270 to 300 m, west and north-west | The crag: vertical to overhanging sandstone, perhaps 15 to 25 m high *(est.)*, with blocky scree and slipped ground below it [3][21] | Almost bare; odd birch and rowan in the scree *(est.)* |
| 230 to 300 m, other sides | Shales and mudstones of the Saltwick Formation (grey mudstone and siltstone with plant fossils, channel sandstones) under the cap [2][3]; jet and ironstone workings, pits and spoil, mostly on the north-east, east and south [4][10] | Bracken (chest-high and green in August), grass, some heather [12] |
| 150 to 230 m | Lower shales and ironstones; the mine's spoil, drift mouths and the ruined powder magazine on the south and south-east [4][10][21] | Bracken and grazing on the south shoulder (Summerhouse Field, Roseberry Common) [10][12]; Newton Wood on the west and north-west |
| 110 to 220 m, west and north-west | | **Newton Wood**: broadleaved bluebell woodland [10]. Oak and birch are the likely trees *(unverified)*. Bluebells flower in late April and May, so they are not out in the game's August. Roe deer [20] |
| Below 150 m all round | Boulder clay on the plain | Pasture and arable land in walled and hedged fields; Newton village; the A173 |
| East, beyond the col | Sandstone moor top | Heather moor (Newton Moor, Great Ayton Moor), purple in August |

Other notes on the ground:
- **Mining.** The Roseberry Mine was a drift mine on the south side, opened in 1870. It worked
  1874 to 1883 and 1907 to 1924, with its best output (204,000 tonnes) in 1917. It closed in 1924,
  and its machinery was cleared in 1931 [4]. A tramway ran from the mine to the railway north of
  Great Ayton station [4]. Today there are the remains of the mine [10], the powder magazine
  ruin [21], and mining subsidence hollows in the fields [4]. The Cleveland Way, coming down off
  Newton Moor, passes the mine remnants on its left (south) and surface jet workings on its right
  (north) [10].
- **Alum.** Alum workings are named only as a possible cause of the 1912 slip [1]. I found no
  source placing alum workings on the hill itself. Leave them out.
- **Cliff Rigg Quarry.** A disused whinstone (basaltic andesite) quarry on the Cleveland Dyke,
  just south-west of the hill [19]. Its stone was used for road setts [19].

## 4. Features, with positions from the summit

Bearings are true; distances and heights are real. The positions come from the sources' grid
references where they give one, and are estimated otherwise.

| Feature | Bearing | Distance | Height | Notes |
| --- | --- | --- | --- | --- |
| Trig pillar | at the summit | 0 | 320 m | OS triangulation pillar, painted white [15][21] |
| Summit quarry pit | about 45° | about 40 m | 315 m | "very sudden drop into the old quarry" [6] *(position est.)* |
| Top of the crag | about 290° | 20 to 60 m | 300 to 315 m | The 1912 scar [1][4][10][21] |
| Scree and slipped ground | 270 to 330° | 60 to 250 m | 200 to 290 m | [3] |
| East end of the summit ridge / top of the steps | about 90° | about 250 m | about 290 m | NZ583126 [6] |
| Col; the Cleveland Way meets the paths round the north | 90° | about 500 m | about 237 m | "several paths meet" [6][14] |
| Roseberry Well (Oswy's well) | north | just below the summit | | Spring of the legend; down to a trickle by 1808 [22] |
| Newton Wood (middle) | about 295° | about 450 m | 130 to 220 m | [6][10] |
| Gate at the end of Roseberry Lane, into the wood | about 304° | about 360 m | about 150 m | NZ576128 [6] |
| Newton car park (A173 at Roseberry Lane) | about 283° | about 920 m | about 105 m | NZ570128 [6][7] |
| Shooting box | 210° | about 335 m | about 220 m | NZ577123; Grade II, listed 22 Dec 1995 [11] |
| Jet workings | about 60° | about 600 m | about 230 m | North of the Cleveland Way below the col [10] *(est.)* |
| Roseberry Mine remains | about 130° | about 700 m | about 195 m | South of the Cleveland Way [4][10] *(est.)* |
| Newton Moor edge | 90° | about 950 m | about 290 m | [14] |
| Airey Holme Farm (Cook's boyhood farm) | about 200° | about 1.1 km | about 170 m | Cook's family moved here in 1736 [1][10] *(position est.)* |
| Cliff Rigg Quarry | about 225° | about 1.2 to 1.5 km | | [19] *(position est.)* |
| Gribdale Gate car park | about 150° | about 2 km | | On the Cleveland Way between the Topping and the monument [10] *(position est.)* |
| Captain Cook's Monument | about 157° | about 2.8 km | 324 m (the moor) | Obelisk of 1827, built by Robert Campion [16][17] |
| Eston Nab beacon | about 349° | about 5.8 km | | In view from the summit [1] *(bearing and distance est.)* |
| Little Roseberry, Hanging Stone | east, on Newton Moor | about 1 to 2.5 km | | The Way passes Little Roseberry onto Newton Moor [7]; Hanging Stone is a large sandstone block looking back at the Topping [23] *(positions unverified)* |

**The shooting box** [11][12]:
- Late 18th century, built for a Captain (or Commodore) Wilson of Ayton Hall. It may be a folly
  or prospect house rather than a shooting box [12].
- Square plan, single storey, in coursed dressed stone on a plinth, with a moulded eaves cornice.
- A square stone ogee dome with a ball finial on top.
- A doorway in the west front and one window opening in each of the other three. No fittings
  inside.
- It stands on a man-made terrace below the south path, in "Summerhouse Field". Today the doors
  and shutters are gone and the weather vane is damaged.
- Its size is not published. About 4 to 5 m square and 5 to 6 m to the finial looks right from
  photos *(est.)*.

**Paths** [6][7][10][12]:
- **From Newton (the west).**
  - From the car park along Roseberry Lane, a stony track between walls, to a gate into Newton
    Wood. The direct line straight up through the wood is "steep and badly eroded".
  - Out of the trees onto the open west flank. The path climbs "just left of the cliff face", then
    a brief scramble to the summit ridge.
  - The first route rebuilt in the current repairs is the one from Newton Woods to the summit,
    stone-pitched by hand [24].
- **The Cleveland Way spur (the east).**
  - From the main Way at the col, "a long flight of stairs" up the east flank to the end of the
    summit ridge.
  - The main Way comes over the moor from Gribdale and through a gate in a dry-stone wall, then
    takes a pitched path down to the col.
- **The south path.** Down past the shooting box to Summerhouse Field, then on through fields to
  Newton Wood. It is slippery, and walkers dodging the steps onto the grass have widened its scar.
- **Round the north.** Paths circle the northern slopes (Brand Gate, Rye Banks) back to the edge of
  the wood.
- **How many.** The National Trust and the National Park count ten paths on the hill [24].

**Other things on the ground.** Kissing gates, stiles, the wall and gate on the moor, and a fence
line on the south descent [10]. National Trust signs [20]. There is a car park at Gribdale [10].
I found no source mentioning power lines or masts on or beside the hill, so build none.

**The views from the top** [1][8][10]:
- A full circle: "the sea, housing estates, heavy industry, and the National Park" [10].
- The Cleveland plain and the Teesside towns. Middlesbrough is 11.4 km away and Hartlepool 21 km
  [13].
- Eston Nab, and Captain Cook's Monument on Easby Moor [1][8].
- On clear days the Pennines, 40 to 50 miles off [1].
- The Transporter Bridge and the steelworks are often named. I did not find a source saying the
  Transporter Bridge can be seen from the top, so treat that as plausible but unchecked
  *(unverified)*.
- In the late 1990s the Redcar blast furnace and the Wilton chemical works were working and would
  have been the "heavy industry" *(unverified)*.
- In the game, Skelby's works play this part: the power station's cooling towers, the gas works,
  Beckfoot Works and the pier. So does the sea.

**How it reads from the town.** Seen from the plain it is the skyline mark. It is the one hill
people name, picked out by the sheer side on its crooked cone. Sailors used it as a sea-mark [8].

## 5. The late 1990s

- **Eroded paths.**
  - The south path from Summerhouse Field was only flagged and pitched in **1999** [12]. Before
    that, the routes were bare, braided scars, gullied and muddy, with walkers widening them onto
    the grass.
  - The major stone-pitching and helicopter lifts of stone came in 2024 to 2026 [24][25]. They are
    after the game's time and should **not** be built.
  - The Newton Wood direct line was already "badly eroded" [6].
  - For the game: wide, pale, worn path scars, bare peat and sandstone at the top, rough old steps
    on the east side, and no neat new pitching.
- **The shooting box** was listed Grade II in December 1995 [11]. It would have looked shabby:
  no doors, peeling paint [12].
- **Ownership.** The National Trust manages the hill [1], with National Trust signs [20]. I could
  not confirm the year it was acquired *(unverified)*. If you show signs, an oak-leaf "Roseberry
  Topping, National Trust" board at the car park and the gate fits the time; if the game avoids
  real organisations, use a generic estate board.
- **Parking.** The small public car park at Newton on the A173 [7]. Make it plain: gravel or
  patched tarmac, a stone wall, a bin, maybe an ice-cream van on a summer evening *(design guess)*.
- **Teesside below.** Heavy industry still running. Seen from the top in the game: smoke from the
  works and the red aircraft lights on the cooling towers after dark.
- **Time of year.** The game is set in mid-August, so the heather on the moor beyond the col is
  in flower (purple), the bracken is high and green, and the bluebells are over.

## 6. Where it goes in Skelby

### 6.1 The game's map, in brief (from `core/MAP.md` and `core/map/*`)

- **Coordinates.** Metres, x east (towards the sea), z south, north is −z.
- **The plan.**
  - 38 × 38 blocks of 80 m, x from −2800 to 240 and z from −1680 to 1360.
  - `height.txt` gives one height per block. The ground is a Catmull-Rom surface through those
    heights, on a 4 m lattice (`roads/ground.rs`).
  - Moor blocks may step 25 m, town blocks 10 m.
  - Beyond 400 m of the west, north and south edges, the plan fades into procedural hills
    (`plan::weight`). Those hills are held down for the first 1.6 km (`world::CALM`) and reach
    about 100 to 130 m at most (`world::terrain_proc`).
- **Today's high ground.**
  - **Skelby Moor** to the north-west tops out at **98 m** (`height.txt` rows 2 to 6). On it are
    Raven Howe and its mast (`place mast` at (−1880, −1320)), the trig on Howe Top
    (−1560, −1240, about 85 m), and the camp lane to Raven Gill (`moor-camp`, story beats 7 and
    12). Leave that whole area alone.
  - **Blea Rigg** to the south-west is moor rows 28 to 34, about **89 m** at the top. It has a trig
    (−1500, 780) and the ruined engine house of Blea Rigg Mine (−1640, 840).
  - Between the two moors lie the west fields at **25 to 32 m**, crossed by:
    - Moor Road (the A-road, z about −600);
    - the bypass (x −1575 to −1290);
    - Keld Lane (from Moor Road at (−2000, −590) south-west to the village of Cold Keld at
      about (−2450, 450));
    - High Rigg Farm (−1960, 40) and Rigg Foot Farm (−1800, 440).
- **How far you can see.** The far map (`render/far.rs`, `FAR_R` = 24 cells) is drawn about
  1.9 km out from the middle of the player's 320 m tile, and the camera's far plane is 2.4 km
  (`webgpu/src/sky.rs`). The far ground is sampled every 40 m (`graph::far_ground_graph`): a cone
  shows up at that spacing, a 25 m crag does not. A new kind of place needs a line in
  `graph::place_far`.
- **No `rise` lines yet.** There are no `rise` lines in `core/map/network.txt` or `core/MAP.md` on
  this branch or on `main`. A hill has to be made either by adding a new terrain feature or through
  `height.txt`, and `height.txt` cannot make it (see 6.4).

### 6.2 Proposal: the west fields, at 0.55 scale, turned +70°

| | Value |
| --- | --- |
| Summit | **(−1950, 250)**, 146 m |
| Scale | 0.55 for both distance and height, above a base of 30 m: game height = 30 + 0.55 × (real height − 110); game distance = 0.55 × real distance |
| Turn | +70°: game bearing = real bearing + 70° (real north points east-north-east, at the town) |
| Col | (−1856, 508), about 100 m, joining it to the north end of Blea Rigg, which is raised to about 120 to 130 m |
| The collapsed face | Looks game N to NNE (real W to NW, turned), at Moor Road and the drive into town from the west |
| Footprint | Steep cone about 220 m across; the free foot about 350 to 400 m out on the north and west; the shoulders run 500 m south-west and south-east |
| From the Market Place (−600, −560) | 1.57 km away at a bearing of 239°; stands about 125 m above the viewer (about 4.5° up) |
| From The Green (−40, −40) | 1.93 km at 261° (at the edge of the far map: see R13) |
| From the bypass | 0.5 km: the drive-by view |
| From Moor Road at (−1800, −585) | 0.85 km, looking south at the face |

**Why here.**
1. **It is the only free ground of the right size** that can be seen from the town. North of the
   town is Howe Bank and the works; east is the sea. Skelby Moor holds the mast, Howe Top, the
   viaduct's hillside and the camp lane.
2. **It repeats the real layout without forcing it.**
   - Keld Lane plays the A173 past the foot of the steep side.
   - Cold Keld stands in for Newton-under-Roseberry or Great Ayton.
   - Blea Rigg plays Newton Moor or Easby Moor across the saddle. Its old mine stands in for the
     Roseberry Mine, which is likewise on the moor side.
   - The fields and the bypass play the Cleveland plain.
3. **It is in the plan proper.** The plan's weight is 1 here, 850 m in from its west edge, so the
   procedural hills do not interfere.
4. **The turn shows the town the right silhouette.** Looking west-south-west from the town, the
   left-hand slope is the long, gentler real south and east side, and the right-hand side is the
   real west and north-west scar seen edge-on. That is the half-cone with a sheer side. Drivers
   coming in on Moor Road see the face full on, as drivers on the A173 do.
5. **0.55 keeps the hill right.** At that scale:
   - the real gradients are kept: 35% average on the steep sides, the crag nearly vertical;
   - the col comes out at about 100 m, level with the game's moor tops, as the real col sits a
     little below the moors;
   - the summit is about 50 m above anything else, as the real Topping stands proud of its
     neighbours;
   - the walk up from the car park is about 500 m with 120 m of climbing, five to eight minutes
     on foot.

**What it costs.**
- Two farms have to move. High Rigg Farm would stand in Newton Wood, 210 m north of the summit.
  Rigg Foot Farm would stand on the col.
- The north end of Blea Rigg has to rise by about 35 to 45 m in `height.txt` (rows 28 to 30,
  columns 9 to 13) so that the col is a col.
- No generated lane or farm track may cross the hill.
- The 25 m crag cannot be a plain heightfield (see 6.4).
- From the east estates and the pier, at 1.9 to 2.3 km, it lies at or beyond the far map's
  range, so it needs a skyline stand-in that is always drawn (R13).

### 6.3 Alternatives considered

| Option | For | Against |
| --- | --- | --- |
| **True scale** (320 m, 1.2 km footprint) on the same site | Exact | 3.3 times higher than the moor. It would fill the gap from Moor Road to Blea Rigg, swallow Keld Lane and Cold Keld, and stand above the far map's mist and range. The rest of Skelby is compressed, so it would look out of place. |
| **0.35 scale** (fits the game's moor relief: about 105 m summit, 400 m footprint) | Easy; touches nothing else | A knoll, not the Topping. The climb is a minute long, and the crag shrinks to about 8 m. |
| **Off Skelby Moor's north-east edge** (summit about (−1500, −1750), outside the plan) | The col runs straight onto Skelby Moor at 98 m | Procedural ground, with no plan heights or fields. It crowds the Beckfoot Branch, Howe Lane and Hagg Beck's source. It is 2.25 km from home and would be seen across the works. |
| **Beyond the west edge** (x < −2800) | Room to spare | 2.5 to 3 km from the town, so it needs a skyline stand-in and could not be seen properly from anywhere in town |

### 6.4 The shape in the game (the profile to build)

These are the same rays as 2.2, scaled and turned. They are heights in game metres above sea
level, at game distances from (−1950, 250).

| Game ray (bearing) | 0 m | 28 m | 55 m | 82 m | 110 m | 165 m | 220 m | 275 m | 385 m | 550 m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| real N → 70° (towards the town) | 146 | 137 | 124 | 104 | 94 | 80 | 64 | 54 | 38 | 36 |
| real NE → 115° | 146 | 141 | 129 | 113 | 106 | 94 | 84 | 78 | 81 | 86 |
| real E → 160° (summit ridge, steps, col, Blea Rigg) | 146 | 143 | 137 | 120 | 114 | 103 | 99 | 99 | 112 | 134 |
| real SE → 205° | 146 | 139 | 126 | 114 | 108 | 98 | 90 | 84 | 74 | 72 |
| real S → 250° (the shoulder, shooting box) | 146 | 137 | 121 | 106 | 100 | 94 | 90 | 86 | 78 | 70 |
| real SW → 295° (towards Keld Lane) | 146 | 134 | 119 | 108 | 101 | 89 | 79 | 64 | 45 | 58 |
| real W → 340° (Newton Wood, the face) | 146 | 129 | 115 | 104 | 94 | 75 | 55 | 42 | 31 | 27 |
| real NW → 25° (the face, Moor Road) | 146 | 130 | 116 | 106 | 93 | 69 | 53 | 42 | 31 | 26 |

How to build the shape:
- **Blend it into the land.** Take the larger of the land's own height and the hill profile:
  `max(land, hill)`. Fade the hill's influence to nothing just past the last column where the land
  is higher.
- **Use the rays as a starting point.** Interpolate between them on a smooth curve in both angle
  and distance. Add a little roll (as `terrain_plan` does on the moor) so the cone is not
  machined.
- **The crag.** It runs from game bearing 330° to 40°, 15 to 35 m from the summit, falling from
  about 140 to 125 m. The lattice is 4 m, so build it like this:
  1. Limit the heightfield to about 50° there: a slope of 1.2, or 5 m per 4 m cell.
  2. Stand separate rock meshes along the line (solid boxes, `world::Obb`) for the nearly vertical
     band.
  3. Put a scree apron below at about 35°.
  4. **No overhangs.** A heightfield cannot make one, and rock meshes leaning out would need their
     own collision.
- **Why `height.txt` cannot do it.** Its 80 m blocks would turn a 146 m cone of radius about
  220 m into a soft dome. Its 25 m step limit per block for moor would also be broken, and the
  plan tests would fail. So the hill needs its own feature, added on top of `terrain_base` in
  `roads/ground.rs`:
  - a `rise` line in `network.txt` if that work lands first; or
  - a new line such as `hill "<name>" x,z bearing=70 scale=0.55` that reads this ray table from a
    data file.
- **Use for what reads, not to the metre.** The game positions in the tables are computed from
  the scale and the turn. They are meant to be adjusted to fit, not copied exactly.

Real features at their game positions (from the summit (−1950, 250), turned +70° and scaled 0.55):

| Feature | Game bearing, distance | Game x, z | Height |
| --- | --- | --- | --- |
| Trig pillar | at the summit | −1950, 250 | 146 |
| Summit quarry pit | 115°, 22 m | −1930, 259 | 143 |
| Top of the crag | 0°, 22 m (spread 330° to 40°) | −1950, 228 | 140 |
| Foot of the scree | 10°, 138 m | −1926, 115 | 80 |
| East end of the ridge / top of the steps | 160°, 138 m | −1903, 379 | 129 |
| Col | 160°, 275 m | −1856, 508 | 100 |
| Shooting box | 280°, 184 m | −2131, 218 | 90 |
| Newton Wood (middle) | 5°, 248 m | −1928, 3 | 63 |
| Gate into the wood | 14°, 198 m | −1902, 58 | 52 |
| Car park (on or off Keld Lane) | 353°, 506 m | about −2012, −252 (put it on Keld Lane near (−2080, −290)) | 27 |
| Jet workings | 130°, 330 m | −1697, 462 | 96 |
| Mine | use the existing Blea Rigg Mine at (−1640, 840) | | |
| Airey Holme analogue (the moved Rigg Foot Farm) | about 270°, 450 to 600 m | about −2450, 300 (clear of Cold Keld) | 55 to 65 |
| Monument (optional) | on Blea Rigg's top, not at its scaled spot | near (−1500, 780) | |

## 7. Features list

### Must have

| Feature | Why |
| --- | --- |
| The crooked cone and the collapsed face, at 0.55 scale and turned +70° | This is the whole point. The face is what makes it Roseberry and not just another hill. |
| The saddle to a raised north end of Blea Rigg | Without it the hill reads as a cartoon volcano. The real one is joined to the moor. |
| The sandstone cap: crag, summit slabs and outcrops, scree | It shows up in every photograph [21] and carries the silhouette. |
| The trig pillar on the summit (`place trig`) | It marks the top. The builder exists (`places::moor_top`); it needs a path within 260 m (`every_named_place_can_be_reached`). |
| Vegetation zones: fields, wood, bracken, heather and bare top | The hill reads from the town by its colour bands. |
| Newton Wood on the lower west and north-west slopes | Part of the profile from the car park and the road. The path goes through it. |
| Paths: the west path through the wood, the east steps from the col, the south path past the shooting box; worn 1990s scars | They make it walkable and show up as pale lines from far off. |
| The car park on Keld Lane and the lane to the wood gate | Somewhere to arrive. It ties the hill into the road network so the tests pass. |
| A skyline stand-in always drawn from the town (`place_far` plus a long-range silhouette) | It has to be visible from The Green and the pier at 1.9 to 2.3 km. |
| Room made for it: farms moved, no generated lanes or tracks over it, land use set | Otherwise the generators will run walls and lanes up the cliff. |

### Nice to have

| Feature | Why |
| --- | --- |
| The shooting box: a small domed stone folly on its terrace | A strong, cheap silhouette and a meeting place. One new place kind plus its `place_far` line. |
| Walls, gates, stiles, the intake wall at the top of the fields, kissing gates | Detail for walking it. Fields and walls already come from the generator; this adds the intake line and the gates on the paths. |
| A cap cloud on the summit before rain, tied to the rhyme | The best-known piece of folklore, and it fits the sky work (`gfx rain`, fog). |
| The summit view, framed for the works and the sea, with the lights at night | It pays off the climb. It reuses what is already there. |
| Mine traces: Blea Rigg Mine reused; a trace of the tramway trackbed; jet pits near the col | Ties it to the real history at little cost. |
| A walk-up job or story beat, and lines of dialogue (the rhyme, "Odin's hill") | Gives the player a reason to climb. Needs STORY.md's rules and the author's say. |
| An obelisk on Blea Rigg (the Cook's Monument echo) | Recognisable from the top. A real person's memorial, so it needs the author's decision (see R15). |
| Roseberry Well (the spring of the Oswy legend) as a stone-lined seep on the north slope | Flavour for one line of dialogue. |

### Skip

| Feature | Why |
| --- | --- |
| Overhanging rock and caves under the cap | A heightfield cannot make them, and solid overhangs need collision work. Fake them with leaning rock meshes only where you cannot walk under. |
| The mine's underground workings and drift interiors | Out of scope. A blocked drift mouth is enough. |
| The 2024 to 2026 stone pitching and helicopter work | After the game's time [24][25]. |
| Bluebells | August setting. |
| Alum workings | No source places them on the hill. |
| The monument at its true scaled place (off the plan at about (−3076, 1300)) | Procedural ground, beyond the far map from town. Use Blea Rigg instead or leave it out. |
| Power lines or masts at the hill | None found. Raven Howe already has the mast. |
| The Pennines, Hartlepool and the real Teesside skyline | Skelby is the town in view. |

### Risks for the procedural terrain

1. **Steep faces on a 4 m lattice.**
   - Grading, tiling, `ground_y` probes for people and animals, and far-ground stand-ins sinking
     (`FAR_SINK`) all assume gentle land.
   - People and animals should not be spawned or walk on more than about 35%: check
     `crowd::spots` and the sheep in `animals.rs`.
   - Vehicles: the bypass toe is about 40 m from the hill's foot. Keep its embankment clear.
2. **The far ground at 40 m** turns the crag into mush. The stand-in silhouette (R13) has to carry
   the shape beyond about 320 m.
3. **Path grading.** Roads are "graded level across ... and a few metres beyond". A `road path`
   on a 35% side slope will cut a shelf. That is fine and looks like a terrace, but check that the
   town-street gradient test does not take in `path`, and check `Class::min_radius` on the
   zig-zags.
4. **The generators.**
   - The lane mesh (one point every 560 m) and farm tracks must not cross the hill. Use an `area`
     or a new exclusion; R2 checks whether areas stop lanes.
   - Field seeds: no walls or hedges above the intake line. Use land use `^` there.
5. **Moor roll.** `terrain_plan`'s moor roll (± 3.5 m) must not dent the crag or the cap. Turn it
   off inside the hill's core.
6. **Fog.** The morning fog thins to nothing 75 m up (`sky.rs` `fog_h`), so at dawn the summit
   stands clear of the fog. That is good. Check that the haze does not wash it out at 1.9 km at
   noon.
7. **Plan tests.** Raising Blea Rigg's north end must keep blocks within 25 m of their
   neighbours, and must not make any town street steeper than 16%.
8. **The freeze.** The memory notes say features are frozen while the AGILE.md refactor epics run.
   These tasks need the author's go-ahead.

## 8. Culture (for signs, dialogue and flavour)

- **The name.**
  - First written as *Othenesberg* in 1119 [1][26]. The second part is Old Norse *bjarg*, "rock".
  - The first part is either the personal name Authunn or *Óthinn* (Odin): "Odin's rock" or
    "Odin's hill" [1]. The English Place-Name Society treats the Odin reading as possible, not
    settled [26].
  - The name drifted through Ounsberry and Ouesberry to Roseberry. *Topping* is Yorkshire
    dialect for a hilltop, from Old English *topp* [1].
- **The weather rhyme.** "When Roseberry Topping wears a cap, let Cleveland then beware of a
  clap!" [1] (from Northall, *English Folk Rhymes*, 1892). That is, cloud on the top means a storm
  is coming.
- **The legend.** The hill's legend is Prince Oswy's. A prophecy said the infant prince would
  drown, so his mother took him up the hill to be safe. He wandered off and drowned in the spring
  near the summit, Roseberry Well, on the north side [22]. In Grainge's version the prince is
  Oswald [22]. One local writer argues it is a 17th- or 18th-century invention [22]. **I found no
  Wilfrid legend attached to the hill.** The legend is Oswy's, so use that or nothing.
- **Captain Cook.** As a boy he climbed it from Airey Holme Farm, and it is said to have given him
  his first taste for adventure [1][8].
- **The beacon.** A beacon stood here in the Napoleonic Wars. A false alarm spread to the
  Wensleydale volunteers when burning heather on the Topping was taken for the beacon [1].
- **What it means locally.** It is the Teesside skyline mark people point to, the "Yorkshire
  Matterhorn" [8]. Sailors steered by it [8], and people climb it on summer evenings and New
  Year's Day *(unverified)*.
- **In the game.** Keep it light, and in voice per `docs/STORY.md`:
  - a shopkeeper's "It's wearing its cap, you'll want your coat";
  - the old man naming it for its Norse god.
- **The name in the game.** The town is fictional while the hill is a deliberate replica, so the
  name is the author's call. You could keep "Roseberry Topping", or give a Skelby-flavoured name
  that keeps "Topping" (for example "Othen Topping", from Othenesberg). The tasks say "the
  Topping".

## 9. Reference images (openly licensed)

Geograph photographs are **CC BY-SA 2.0**. Credit the photographer named on each page, and do
not copy them into the repository. Most are also on Wikimedia Commons under the same licence:
<https://commons.wikimedia.org/wiki/Category:Roseberry_Topping> (215 files; subcategories
"Shooting box at Roseberry Topping" and "Views from Roseberry Topping") [21].

| View | Geograph photo |
| --- | --- |
| From the east (summit ridge, steps) | <https://www.geograph.org.uk/photo/2083122> |
| From the A173 (west) | <https://www.geograph.org.uk/photo/2005803> |
| Above Newton Wood | <https://www.geograph.org.uk/photo/1628761> |
| From Pinchinthorpe Hall garden (north) | <https://www.geograph.org.uk/photo/1229236> |
| From Eston Moor beacon (north-north-west, far) | <https://www.geograph.org.uk/photo/2387046> |
| From near Aireyholme Farm (south) | <https://www.geograph.org.uk/photo/233570> |
| From Great Ayton Moor (south-east) | <https://www.geograph.org.uk/photo/2088180> |
| From the Cleveland Way | <https://www.geograph.org.uk/photo/582889> |
| From the folly (shooting box) | <https://www.geograph.org.uk/photo/2083085> |
| Roseberry crag (the face) | <https://www.geograph.org.uk/photo/6290481> |
| Looking over the edge | <https://www.geograph.org.uk/photo/2083118> |
| Summit rocks | <https://www.geograph.org.uk/photo/1548142> |
| Trig pillar | <https://www.geograph.org.uk/photo/2083110> |
| Paved path to the summit | <https://www.geograph.org.uk/photo/865320> |
| Old shooting hut | <https://www.geograph.org.uk/photo/30728> |
| Ruined powder magazine, Roseberry Mine | <https://www.geograph.org.uk/photo/95057> |

## 10. Sources

1. Wikipedia, "Roseberry Topping": <https://en.wikipedia.org/wiki/Roseberry_Topping>
2. British Geological Survey Lexicon, Saltwick Formation: <https://www.bgs.ac.uk/lexicon/lexicon.cfm?pub=SWK>
3. Scottish Geology Trust GeoGuide, Roseberry Topping entries, via search summary (the page needs
   a log-in to read): <https://geoguide.scottishgeologytrust.org/page/1889>,
   <https://geoguide.scottishgeologytrust.org/page/3543>
4. Wikipedia, "Roseberry Mine": <https://en.wikipedia.org/wiki/Roseberry_Mine>
5. Cleveland and Teesside Local History Society, "The collapse of Roseberry Topping 1912", via
   search summary (its certificate failed when fetched):
   <https://ctlhs.co.uk/golden-jubilee/fifty-interesting-events/the-collapse-of-roseberry-topping-1912/>
6. Rickard, J., "Roseberry Topping from Newton under Roseberry" (NZ5712/01):
   <https://www.yorkshiremoors.historyofwar.org/walks/roseberry_topping_west.html>
7. Tees Valley Combined Authority, Roseberry Topping walking route:
   <https://teesvalley-ca.gov.uk/visit/things-to-see-and-do/activities/roseberry-topping-walking-route>
8. Geographical, "Discovering Britain: the Yorkshire Matterhorn":
   <https://geographical.co.uk/uk/discovering-britain/item/4348-discovering-britain-the-yorkshire-matterhorn>
9. The Mountain Guide, Roseberry Topping: <https://www.themountainguide.co.uk/england/roseberry-topping.htm>
10. National Trust, "Roseberry Topping and Captain Cook's Monument" walk:
    <https://www.nationaltrust.org.uk/visit/yorkshire/roseberry-topping/roseberry-topping-captain-cooks-monument-walk>
11. British Listed Buildings / Historic England 1272603, "The Shooting Box at Roseberry Topping":
    <https://britishlistedbuildings.co.uk/101272603-the-shooting-box-at-roseberry-topping-great-ayton>
12. fhithich.uk, "Slippery paths and Roseberry's summerhouse" (2025):
    <https://www.fhithich.uk/2025/01/27/slippery-paths-and-roseberrys-summerhouse/>
13. Hilltop Views, Roseberry Topping: <https://hilltopviews.org.uk/hill.php?id=5611>
14. EU-DEM v1.1, 25 m elevation model, sampled through the OpenTopoData API
    (<https://www.opentopodata.org/datasets/eudem/>) on 2026-11-25: profiles every 25 m and every
    100 m along eight rays from 54.50542 N, 1.10736 W, and spot heights. The model smooths the
    summit to about 290 m; the heights near the top in the tables are corrected to the
    documented 320 m.
15. National Trust, Roseberry Topping walking route (trig point at the summit), GPS Routes:
    <https://gps-routes.co.uk/routes/home.nsf/RoutesLinksWalks/roseberry-topping-walking-route>
16. Captain Cook Society, "Obelisk to Cook at Easby Moor":
    <https://www.captaincooksociety.com/home/detail/easby-moor-great-ayton-yorkshire>; Historic
    England listing via <https://britishlistedbuildings.co.uk/101150667-captain-cook-monument-easby>
    ("about 50 feet")
17. Wikipedia, "Easby Moor": <https://en.wikipedia.org/wiki/Easby_Moor> (60 ft, 18 m; struck by
    lightning in 1960)
18. British Place Names, Easby Moor NZ590100:
    <https://britishplacenames.uk/easby-moor-north-yorkshire-nz590100/photos/69072>
19. Wikipedia, "Cleveland Hills" (the Cleveland Dyke and Cliff Rigg Quarry):
    <https://en.wikipedia.org/wiki/Cleveland_Hills>; fhithich.uk, Cliff Rigg:
    <https://www.fhithich.uk/category/cliff-rigg/>
20. National Trust, "Things to see and do at Roseberry Topping" (Newton Wood, Cliff Rigg Quarry,
    roe deer), via search summary:
    <https://www.nationaltrust.org.uk/visit/yorkshire/roseberry-topping/things-to-see-and-do-at-roseberry-topping>
21. Wikimedia Commons, Category:Roseberry Topping (Geograph photographs, CC BY-SA 2.0):
    <https://commons.wikimedia.org/wiki/Category:Roseberry_Topping>
22. The Modern Antiquarian, Roseberry Topping folklore:
    <https://www.themodernantiquarian.com/post/5968/folklore/roseberry_topping.html>;
    fhithich.uk, "The legend of Oswy's well":
    <https://www.fhithich.uk/2026/08/16/the-legend-of-oswys-well/>
23. Komoot, Hanging Stone: <https://www.komoot.com/highlight/6026657>
24. North York Moors National Park, "First path repairs are completed at Roseberry Topping":
    <https://www.northyorkmoors.org.uk/about-us/press-office/press-releases/first-path-repairs-are-completed-a-roseberry-topping-as-further-funding-is-secured>
25. ITV Tyne Tees, "Helicopters to airlift 100 tonnes of stone" (2024):
    <https://itv.com/news/tyne-tees/2024-07-02/helicopters-to-carry-100-tonnes-of-stone-to-summit-of-roseberry-topping>
26. English Place-Name Society, Roseberry Topping:
    <https://epns.nottingham.ac.uk/browse/North+Riding+of+Yorkshire/Newton/53286b0ab47fc40bc6000221-Roseberry+Topping>

The National Trust's own property and path pages, the National Park's place page and the BMC page
refused automated fetches (a browser check, or HTTP 403). The figures taken from them above came
through search summaries.
