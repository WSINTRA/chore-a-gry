# Skelby Town Hall: the model brief

For whoever builds the model, a person or a modelling agent. The research behind it, with
sources and photographs linked, is `docs/townhall/report.html`; the tasks, in order, are
`harness/tasks/visual/town-hall.md`. Nothing here is built yet.

Skelby's town hall is a late-Victorian French Gothic hall in soot-dark sandstone under steep
green slate, with a clock tower on its corner. It is **inspired by** Middlesbrough Town Hall
(G. G. Hoskins, 1883 to 1889) and is not a copy of it: see "What makes it Skelby's" before
modelling anything from a photograph.

## 1. Where it stands and how it is seen

- A 60 m square site at the head of Bank Top, on the north side of the High Street. The front
  faces about 6 degrees west of south onto a signalled junction. The ground falls 1.9 m from the
  west side of the site to the east.
- The tower is on the front's east (downhill) corner. A street 312 m long runs straight at it;
  the High Street comes down to it for 560 m; it is seen from the pier 550 m off and from the
  moor 1.4 km off.
- Most players see it from 50 to 600 m, at walking or driving height, in August light. Close
  views are of the front, the porch, the tower's foot and the east side along the gardens. The
  court and the rear are seen only from the air.

**What must read at a distance** (get these right before any detail):

1. The tower's outline: a square shaft, four corner pinnacles, a stone spire, a ball on top.
2. Four pale clock dials on dark stone.
3. The steep slate roofs: one long hall roof, two truncated pavilion pyramids with a spiky iron
   crown each, and a thin pale flèche on the ridge.
4. The row of buttress caps along the eaves, like teeth.
5. The centre gable with its round window.
6. Dark stone. It must not read as a clean buff building.

## 2. Coordinates

The brief uses a plan frame of its own: **u** along the front, east positive, 0 at the middle
of the site's front; **v** into the site from the site's front edge, 0 to 60; **y** up from the
forecourt. All in metres.

- In Blender (z up), as `assets/prison_gate.py` does: the origin on the ground at the middle of
  the building's front face, the front looking to -y. So Blender x = u, Blender y = v - 6 (the
  front wall is at v = 6), Blender z = y.
- In the game's site frame (`map/src/town/places/kind.rs` `At::f`: x along the front, z into the
  site, the front at z = -30): **x = -u**, z = v - 30. The frame's +x points west when the front
  faces south. Check one corner in the game before trusting a mirror image.
- Keep the numbers in one place in the script, named as the Rust builder names them, with the
  comment "keep the two in step" (the gatehouse's pattern).

## 3. The masses

| Mass | u | v | Eaves | Top | Notes |
| --- | --- | --- | --- | --- | --- |
| Hall, centre | -17 to 13 | 6 to 22 | 13.0 | ridge 22.6 | six bays of 5 m; roof pitch about 52 degrees, ridge parallel to the front |
| West pavilion | -25 to -17 | 5.4 to 22.6 | 14.0 | 21.5, cresting to 22.1 | projects 0.6 m front and back; truncated pyramid roof, flat top 4.8 x 14 m |
| East pavilion | 13 to 20.5 | 5.4 to 22.6 | 14.0 | 21.5, cresting to 22.1 | as the west one, 7.5 m wide; the tower stands against its east side |
| Tower | 20.5 to 29 | 2.5 to 11 | parapet 35.0 | finial 44.5 | 8.5 m square; stands 3.5 m forward of the hall's front wall |
| Porch | -6.5 to 1.5 | 2 to 6 | 4.6 | balustrade 5.5 | flat roof; a stair up each flank, 4.5 m long, rising 3.0 m |
| West office wing | -25 to -13 | 22 to 50 | 9.5 | ridge 14.0 | two storeys of 4.6 m over a 0.3 m plinth |
| East office wing | 9 to 20.5 | 22 to 50 | 9.5 | ridge 14.0 | faces the gardens; the carriage arch is in it at v = 34 to 38 |
| Rear range | -13 to 9 | 40 to 50 | 9.5 | ridge 14.0 | |
| Court | -13 to 9 | 22 to 40 | | | stone flags; closed, seen from the air only |
| Forecourt | -30 to 30 | 0 to 6 | | | the site's paving; the game lays it |
| Rear yard | -30 to 30 | 50 to 60 | | | tarmac, a low wall; the game lays it |

The ground falls to the east, so the building stands on a plinth that is 0.3 m high at the west
pavilion and about 2.0 m under the tower. The game levels the building's floor and builds the
plinth; the model's parts all hang from y = 0 at the floor's level, and nothing in the model
should reach below y = -2.2.

### The tower, stage by stage

| y | Stage | What |
| --- | --- | --- |
| 0 to 12 | Base | clasping octagonal buttresses 1.4 m across at each corner, full height of the tower; a pointed doorway 2.2 m wide and 4.4 m high in the south face, up five steps; a two-light window at 7 to 10.5 |
| 12 to 22 | Shaft | plain ashlar; one narrow lancet 0.7 x 3 m in each face at 15; a string course at 12 and at 22 |
| 22 to 29.2 | Belfry | two louvred lancets in each face, 1.3 m wide and 6 m high, their heads at 28.5, under hood moulds, a shaft between them |
| 29.2 to 30.4 | Band | a blind arcade of nine small pointed arches each face, standing 0.2 m proud |
| 30.4 to 35 | Clock | a dial 2.4 m across in each face, centre at 32.6, in a moulded stone ring with carved spandrels in a square frame |
| 35 to 36 | Parapet | pierced arcade 1 m high, a gargoyle spout at the middle of each face |
| 35 to 39.6 | Pinnacles | on each corner buttress an octagonal turret 1.2 m across to 37.2, then a slate-grey stone spirelet to 39.6 |
| 35 to 43.6 | Spire | stone, square on plan with broached corners to an octagon by 37; 6.7 m across at the foot; one gablet (lucarne) on each of the four main faces at 36.2 to 38.6; two raised bands at 39.5 and 41.5 |
| 43.6 to 44.5 | Finial | a stone ball 0.9 m across on a short neck; a lightning rod 1.2 m above it |

**As built after the second pass (2026-12-03), where it differs from the tables above.** The
tower's stages stand 3 m lower (belfry 20.1 to 26, band 26.8 to 27.9, dials' middles at 29.6,
parapet 32.2 to 33.1) so that the spire is longer for the same 44.5 m: an octagon 4.8 m across
its flats (apothem 2.4), from 32.0 to 43.6, bands at 37.2 and 40.3, a lucarne on each main face
from 32.5 to 36.7, and the corner pinnacles slimmed to 0.86 m across, their cones ending at 36.4
so that they no longer hide its foot. The hall, the pavilions, the offices, the porch and its
stairs stand 1.2 m up (`LIFT`) on a base course with a chamfered weathering, the ground climbing
from 0.2 m over the lowest ground at the tower's east side to 1.7 m at the west end (`GROUND`):
the stairs, railings, boards and box office stand on the paving, the tower rises from the street.
The plain walling is its own part, `ashlar`, mapped by box projection to a tiling stone
(`T_TOWNHALL_ASHLAR`, 6 m a repeat, about 170 texels to the metre).

## 4. The element list

Counts are for the whole building. "Kit part" is the mesh name in the exported file: a part
is modelled once about its own foot (its origin on the ground under it, at the wall face) and
set along the walls by the game, so anything high up carries its height in its geometry. Names
are 15 characters or fewer: the file format keeps 16 bytes for a name.

| Element | Kit part | Count | Size | Notes |
| --- | --- | --- | --- | --- |
| Hall window | `bay_hall` | 6 front, 6 court side | opening 2.8 x 7.6 m, sill at 3.6 | two lancet lights under a foiled circle 1.6 m across (geometric tracery); moulded jambs, hood mould with label stops; leaded glass set 0.35 m back; the panelled band under the sill and the corbel table over the head, each 5 m long, belong to this part |
| Hall buttress | `buttress` | 7 front | 0.9 m across, to 14.2, cap to 16.0 | octagonal, two offsets; the pyramidal cap stands above the parapet |
| Figure niche | `niche` | 4 | on the buttresses at u = -12, -7, 3, 8; plinth at 5.2 | gabled canopy with crockets, an empty corbelled plinth; the figure is its own part |
| Figures | `figure_a` to `figure_d` | 4 | 2.1 m tall | see "What makes it Skelby's" |
| Hall parapet | `parapet_hall` | 6 | 5 m long, 1.0 m high, at 13 | pierced with quatrefoils, between the buttress caps |
| Centre gable | `gable` | 1 | 10 m wide at 13, apex 21.5 | over bays 3 and 4; a wheel window 3 m across, centre at 15.6, eight plain spokes; crockets up both rakes; a stone cross finial; a small blind roundel either side |
| Roof dormer | `dormer_hall` | 2 front, 2 rear | 2 m wide, 3 m high | gabled, over bays 1 and 6, a single trefoiled light |
| Roof vent | `vent` | 4 | 1.2 m wide | small half-hipped louvred vents high on the hall roof |
| Flèche | `fleche` | 1 | 1.2 m across; ridge to 29.5 | at u = -2 on the hall ridge: an octagonal louvred lantern, pale, under a lead spirelet with an iron finial |
| Ridge and cresting | `cresting` | 2 pavilions | 0.6 m high | pierced iron cresting round each pavilion's flat top, a finial 1.4 m at each corner; a plain lead roll on the hall ridge |
| Pavilion window group | `bay_pav` | 2 per pavilion front, 2 per pavilion side | three sashes of 1.3 x 3.6 m, 2 m apart | each under a pointed arch on colonnettes; sills at 2.2 and 8.0; a carved band between the floors at 6.6 to 7.2 |
| Pavilion dormer | `dormer_pav` | 1 per pavilion face that shows (6) | 2.4 m wide, 14 to 17.6 | stone gabled dormer breaking the eaves, a two-light window, a frieze of small round arches either side along the eaves |
| Pavilion corner | `corner_pav` | 6 | 1.0 m across, to 14, pinnacle to 17 | octagonal clasping buttress with a pinnacle |
| Porch | `porch` | 1 | 8 x 4 m | four pointed arches on short columns across the front, two on each return; flat roof behind an arcaded balustrade; the twin stairs with arcaded balustrades and a newel pier at each foot; under each stair a round-headed opening with an iron grille |
| Main doors | `door_main` | 1 pair | 2.4 x 3.6 m | oak, two leaves, strap hinges, in the hall wall behind the porch at y = 3.0 |
| Tower top | `tower_top` | 1 | y 22 to 45.7 | everything from the belfry up, as one part: see the stage table |
| Tower foot | `tower_foot` | 1 | y 0 to 12 | the doorway with its steps and door, the window, the buttress offsets and string course |
| Clock hands | `hand_h`, `hand_m` | 4 pairs | 0.8 m, 1.1 m | parts of their own about the dial's centre, so the game can set the time; model them at twelve o'clock |
| Office window | `bay_office` | about 30 | 3.8 m bay; two sashes of 1.1 x 2.6 m under a shared pointed relieving arch | sills at 1.5 and 6.1; used along both wings and the rear range, street side |
| Office dormer | `dormer_off` | 8 | 1.6 m wide | small gabled timber dormers, slate cheeks |
| Carriage arch | `arch` | 1 | opening 3.6 m wide, 4.6 m to the apex | in the east wing; a pointed arch of three orders under a small gable with a blank shield |
| Carriage gates | `gate_l`, `gate_r` | 1 pair | 1.8 x 3.4 m each | iron, two leaves about their hinges, shut |
| Chimney stack | `stack` | 6 | 1.2 x 0.8 m, to 16.5 | stone, on the office ridges; four pots each |
| Area railings | `railing` | about 40 m | 1.1 m high panels of 2.5 m | iron spear railings on a stone kerb along the front between porch and pavilions; near view only |
| Lamp standards | `lamp` | 2 | 3.6 m | cast-iron standards with a globe, on the newel piers of the porch stairs |
| Notice board | `board` | 2 | 1.2 x 0.9 m | 1990s council notice boards on legs by the stair feet; blank |
| Sign | `sign` | 1 | 1.6 x 0.4 m | a blue enamel plate by the tower door; blank: the game writes names |
| Flagpole | `flagpole` | 1 | 6 m | on the east pavilion's flat roof, no flag |

Not in the kit, because the game builds them in its own tiling textures: the plain ashlar of
every wall, the plinth, the string courses, the roof slopes, the court's flags, the rear yard.
Build them in the Blender scene all the same, as untextured reference masses on a collection
that is not exported, so that every part can be checked in place.

## 5. Materials and colour

One atlas for the kit. Colours are sRGB hex; the photographs they are taken from are linked in
the report.

| Material | Hex | Roughness | Notes |
| --- | --- | --- | --- |
| Stone, general | `#4a4038` | 0.85 | sooted sandstone ashlar, fine joints; the base everything starts from |
| Stone, crusted | `#2b2623` | 0.9 | where rain never reaches |
| Stone, washed | `#7a6a55` | 0.8 | where it runs |
| Stone, new | `#a08a66` | 0.8 | a few replaced stones only |
| Slate | `#5c6660` | 0.5 | green-grey, diminishing courses (the game's slopes are its own slate; this is for dormers, spirelets and the pavilion tops' edges) |
| Lead | `#7d8286` | 0.45 | ridges, valleys, the flèche's spirelet, dormer cheeks |
| Iron | `#1f2420` | 0.6 | cresting, gates, railings, lamps; rust `#6a3a22` |
| Dial | `#e9e4d2` | 0.35 | opal glass; numerals and hands `#1b1a18` |
| Flèche lantern | `#d8d2bd` | 0.6 | pale paint, peeling to lead |
| Sash frames | `#d9d4c4` | 0.55 | |
| Glass | `#1c2226` | 0.1 | opaque and dark; no real glass, no interior |
| Leaded glass | `#3a4448` | 0.2 | the hall windows: a diamond lattice in the normal map |
| Oak | `#3b2a1e` | 0.6 | doors |
| Pigeon streaks | `#cfcabb` | | under ledges, canopies and the belfry sills |

**The grime of the 1990s** (this is most of the building's character; paint it, do not rely on
ambient occlusion alone):

- Soot gathers under every projection: cornice, sill, hood mould, canopy, string course. Darken
  downward from the underside for 0.3 to 0.8 m.
- Rain washes the tops of projections and the weather (west and south-west) corners of the
  tower pale, in vertical streaks 0.2 to 0.5 m wide.
- The tower above the roofs is the darkest stone on the building.
- Green algae on the plinth and under the downpipes; white lime runs under the parapet's spouts.
- Pigeons: streaks under the canopies and belfry sills, netting over the belfry louvres
  (a fine grid in the normal and roughness maps), spikes on the porch balustrade.
- Rust runs down the stone under every iron fixing.
- No graffiti, no posters.

## 6. What to simplify

- Tracery is flat-fronted with one chamfer: no roll mouldings. A hall window's stonework is
  about 300 triangles.
- Crockets are a notched strip, not leaves. Pinnacles are an octagonal prism and a cone of
  eight sides.
- Capitals, label stops, spandrel carving, the corbel table and the panelled bands are in the
  normal map on plain geometry.
- Figures are about 400 triangles each: a draped standing shape with a head and one attribute.
  They are seen from below at 8 m and more.
- The clock's numerals are in the texture. The hands are geometry.
- Louvres are four slats a lancet, dark behind.
- Glass is a dark plane set back in the opening. Nothing is modelled behind it.
- The court side of the hall repeats `bay_hall`; the court sides of the offices have no kit
  parts at all (the game's plain walling and dark window boxes).
- No gutters or downpipes as geometry, but for two on the tower's north face.

## 7. Budget and levels of detail

- **Triangles:** 25,000 in the file at most; about 60,000 as placed, bays repeated. For scale,
  the shipped files: the phone box 2,900, the gatehouse's dressings 5,700, the bus 5,500, the
  dock crane 26,200, the wagon 47,700.
- **Rough split:** `tower_top` 6,000; `porch` 2,500; `bay_hall` 900; `bay_pav` 700;
  `bay_office` 350; `gable` 1,200; `fleche` 600; figures and niches 2,800 together; the rest
  under 500 each.
- **Atlas:** one 2048 square, with the normal and the occlusion / roughness / metallic maps in
  the same unwrap (`assets/MAPS.md`). Give `tower_top`, `bay_hall` and `porch` about half of it
  between them. Aim for 60 texels to the metre on what is seen close (porch, doors, tower
  foot), 25 on the tower's top.
- **Near only:** `railing`, `lamp`, `board`, `sign`, `cresting`, the figures, `vent` and
  `flagpole` are drawn near by only. Each must be able to vanish without leaving a hole: no
  other part may depend on them to close a gap.
- **Far stand-in:** not modelled. The game draws boxes beyond 320 m (the hall, the pavilions,
  the wings, the tower's shaft, a four-sided spire, four pale dials). The model's masses must
  therefore enclose the boxes given in the task file: do not thin the tower or lower a ridge.
- **Interior:** none. Every door and gate is shut.
- **Collision:** not from the model. The game makes the masses of section 3 solid as boxes; the
  porch stairs are not climbed.

## 8. Conventions of this repository

Follow `assets/prison_gate.py`, the nearest thing already built, and read `assets/MAPS.md` and
the "File format" section of `assets/CARS.md`.

- One script, `assets/town_hall.py`, built on `assets/hwm.py` (`hwm.Kit`, `Kit.finish()`),
  with `person_kit`'s `paint` and `zband` helpers for procedural grime. All our own geometry:
  no imported meshes, no photographs as textures.
- Exports `game/assets/prop_townhall.hwm`, `.json` (parts and pivots), `.png` (base colour,
  sRGB, ambient occlusion multiplied in), `_n.png` (tangent-space normals, +Y up) and `_r.png`
  (R occlusion, G roughness, B metallic).
- The file is "HWM2": rigid parts, each with a 16-byte name and a pivot. Moving parts
  (`gate_l`, `gate_r`, `hand_h`, `hand_m`, `door_main`) are about their own pivots.
- Blender z up; the front looks to -y; metres; the game turns the model to face the road.
- Bake on the build machine, never on the laptop, and never on port 9876:
  `CAG_SLOT=townhall harness/remote.sh blender run assets/town_hall.py` (and `quick=1` for
  unbaked previews, as the gatehouse's script has).
- After a bake, `tools/maps` must be re-run for the compressed meshes and maps in
  `game/assets-webgpu/` (a core test fails until it is).
- The game lists the model in `map/src/meshgen.rs` (`PropModel`, `PROP_FILES`, in step) and
  places parts with `Gen::model0_part`.
- A header comment in the script lists the parts and says what the Rust builder builds
  instead, as the gatehouse's does.

## 9. What makes it Skelby's

Nothing on the building names, quotes or reproduces the real one.

- **No real names, arms, mottoes, dates or inscriptions.** Every shield and cartouche is blank.
  No foundation stone text, no plaques. The sign and the notice boards are blank plates; if a
  name is wanted the game writes "Skelby Town Hall" with its own sign font.
- **No St George, no dragons.** The real hall's saint and its roof dragons are particular to it.
- **The figures are Skelby's.** Four allegories that belong to a fictional Teesside port, not
  the real four (Music, Painting, Literature, Commerce). Proposed, for the author to confirm:
  the Sea (a figure with a net), Iron (a figure with a hammer), the Land (a figure with a
  sheaf) and Learning (a figure with a book). Generic draped figures: nobody's likeness.
- **A different composition.** Six bays, not eight; the tower on the front corner, standing
  forward, not rising from a side roof; a U of offices, not a quadrangle with four corner
  pavilions and an oriel; a four-arch porch; one tier of gablets on the spire.
- **A different wheel window.** Eight plain spokes round a hub. Do not trace the real rose.
- **Its own proportions.** Use the dimensions in this brief, not measurements taken off
  photographs of the real building.
- **Photographs are for character only:** how dark the stone is, how the roofs sit, how the
  tracery reads. Do not project them, sample them or trace them.
- **No modern additions.** No 1970s annexe or bridge, no 2018 glazing. The 1990s shows only in
  the boards, the netting, the grime and the lamp heads.

## 10. Done when

- The exported parts, placed on the reference masses, show the six things of section 1 in an
  untextured render from 300 m at eye height, from the south and the south-west.
- A turnaround of the baked model at 20 m shows no clean buff stone bigger than a replaced
  block.
- The triangle count and atlas size are within section 7, and the `.json` lists every part
  named in section 4.
- Nobody who knows the real building could point to a name, a carving or an inscription taken
  from it.
