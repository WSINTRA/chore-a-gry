# Vehicles built in Blender (`assets/cars.py`)

Eight vehicles, each shipped as `game/assets/car_<kind>.hwm` (meshes), `car_<kind>.png` (base
colour, one baked atlas), `car_<kind>_n.png` and `car_<kind>_r.png` (normal map and occlusion /
roughness / metal, by the conventions in the head of `assets/hwm.py`) and `car_<kind>.json` (part
list, pivots, sizes, lamp positions; for the integrator, the game does not need to load it). No
badges, logos or model names anywhere.

| kind | what it is |
|---|---|
| `hatch` | rounded mid-90s three-door supermini |
| `mini` | boxy 80s city hatchback, three doors, plain steel wheels |
| `sedan` | early-90s four-door family saloon |
| `sports` | hot hatch: flared arches, body-coloured bumpers, fog lamps, bonnet vents, whale-tail spoiler, five-spoke alloys |
| `jeep` | big square luxury 4x4: split tailgate, roof rails, bonnet castellations, three-spoke alloys |
| `van` | panel van: ribbed sides, sliding-door outline, twin rear doors, optional roof rack and ladder (`rack`) |
| `police` | the saloon as a white panda car: orange stripe, POLICE on the doors, roof light bar (below) |
| `swat` | the van as a police carrier: stripe, POLICE on the sides, windscreen mesh guard, light bar |

Sizes, triangle counts and pivots per kind are in the table at the end (generated from the `.json`).

## The bus (`assets/bus.py`)

A ninth vehicle, `car_bus`, is built by its own script on the same kit (`carkit.CarKit.finish`,
the same files and conventions): the town's bus, the 12, run by **Arrayva** (an invented
operator). A late-90s British step-entrance midibus of no real make: 9.16 m over the bumpers,
2.40 m wide, 2.95 m to the roof, wheel radius 0.46, axles at x 2.55 and -2.25, half track 1.02.
5466 triangles, a 2048 atlas (`node harness/blender.mjs run assets/bus.py --port 9878`, or
`quick=1` for unbaked previews; views `near off rear side front open cabin top`).

- The livery is baked in its colours (no `_paint` part, nothing tinted): dark green skirt, green
  to the waist, cream above, a cream roof, the front's screen surround and the rear window's
  band black. The fleet name "Arrayva" is on both sides between the axles and across the back,
  in cream, in a plain bold sans drawn for it (stroke glyphs added to `carkit.GLYPHS` by the
  script: no real operator's lettering or logo). The destination blind (an opaque black panel
  set into the front, not glass) shows only the route number, 12, in amber; a small one at the
  back the same. Plates P412 NVT.
- The shell is flat bands round a rounded-rectangle plan with real holes: thirteen side windows,
  the split windscreen, the rear window and the doorway; each glazed hole has the glass pair the
  game splits off (`meshgen::split_glass`), so on WebGPU you see in. Behind them: a lined saloon
  (floor, ceiling, strip lights, yellow poles and rails), fifteen double seats in a moquette, a
  bench across the back, wheel boxes, the entrance steps, and the driver's cab on the offside
  (raised floor, dash and dials, a near-flat steering wheel, his seat, the screen with the
  ticket machine). The see-through bake paints the seats, poles and lining onto the glass, so
  the windows read on WebGL too.
- Parts: `body`, `wheel_fl` `wheel_fr` `wheel_rl` `wheel_rr` (as the cars'), and the entrance's
  two folding leaves on the nearside front: `door_fl` (front leaf, hinged at the front of the
  doorway) and `door_fl2` (rear leaf, hinged at its back). They fold **inwards**: the `.json`'s
  `door_open_deg` is -85, so the game's usual nearside turn (`-door_open * k`) turns `door_fl`
  in, and `door_fl2` turns by `+door_open * k` (`render/cars.rs`, `CarSurf::leaf`).
- `marks`: as the cars' (`headlamps`, `taillamps`, `exhaust`, `driver_seat`), plus `door` (where
  somebody stands to get in: outside the doorway, `sim::door_local`) and `passenger_seat` (the
  hip point of the first nearside seat behind the entrance, `sim::passenger_local`).
- In the game it is `CarKind::Bus` (after the trap, so nothing renumbers), the last model file
  and the texture slot `tex::T_BUS` after every other. The 12 Circular's buses (`core/src/sim/bus.rs`)
  and a story scene's `bus` are this model.

## The scrambler (`assets/moto.py`)

`car_moto`, a late-90s two-stroke motocross bike of no real make, on the same kit and files
(`carkit.CarKit.finish`): tall seat (0.93 m), conventional long-travel forks raked 26 degrees,
knobbly tyres on spoked wheels (radius 0.345 front, 0.335 back, axles at x +-0.738), a high front
mudguard, a fat expansion chamber down the right-hand side into an alloy silencer, a yellow front
number board and white side boards with "23" painted on (`number=`), and the plastics (tank and
shrouds, side covers, both mudguards) in `_paint` parts, tinted the bike's colour by the game
(`scramblers::MOTO_COLORS`: yellow, red, blue, green, orange, white). No maker's name, logo or
badge anywhere. 9980 triangles, a 1024 atlas, about a minute to bake (`harness/remote.sh blender
run assets/moto.py`, or `quick=1`; views `side off near rear front steer top engine`).

- Parts: `body` (frame, engine, pipe, seat, swing arm, boards), `body_paint`, `fork` and
  `fork_paint` (stanchions, sliders, clamps, bars, the front board; the front mudguard tinted),
  pivoted on the steering axis at the head stock, and `wheel_f`, `wheel_r` (spun about the file z
  axis as the cars' wheels are). The game draws `wheel_f` under the fork, so it steers with it
  (`core/src/render/motos.rs`).
- `.json`: `steer_axis` (the steering axis in file coordinates, pointing down the forks), and
  `marks`: `driver_seat` (the rider's hip point), `bars` (the middles of the grips, left first),
  `pegs` (the tops of the foot pegs, left first), `exhaust`; no lamps.
- In the game it is `CarKind::Moto` (after the bus, so nothing renumbers), `tex::T_MOTO`.

## The farm's vehicles (`assets/tractor.py`, `quad.py`, `trailer.py`, `cars.py kind=pickup`)

Four vehicles that stand in the farms' yards (`core/src/farmyard.rs`, `harness/docs/farm.md`),
on the same kit and files (`carkit.CarKit.finish`), none with a maker's name, badge or anybody's
grille. The tractor, quad and trailer are built from plain pieces (`assets/farm_parts.py`: the
lugged tyre on a dished wheel, the tapered pipe, a plate, an arc); the pickup is a ninth
specification of `cars.py`. Bake each with `harness/remote.sh blender run assets/<script>.py`
(`quick=1` for unbaked previews in seconds; about a minute each, the pickup five), then
`tools/maps`. In the game they are `CarKind::Tractor`, `Quad`, `Pickup`, `Trailer`, after the
scrambler (so nothing renumbers), `tex::T_TRACTOR`, `T_QUAD`, `T_PICKUP`, `T_TRAILER`.

A part whose name starts `opt_` is one the game fits or leaves off a particular vehicle
(`Car::trim`, `core/src/render/farmgfx.rs` `part_shown`); any part the car renderer does not know
by name (`steer`, `handlebar`, the `opt_` ones) is drawn where its pivot puts it and posed by
`farmgfx.rs`. Do not name a part after a key of the `.json` (`bars`, `pegs`, `hitch`): the game
finds a key by its first mention, and the part list comes first.

- **`car_tractor`**, an old two-wheel-drive tractor of the sixties or seventies: lugged back
  wheels (radius 0.66, twenty chevron bars a side) under flat-topped mudguards, ribbed front
  wheels (0.36) on a beam axle, a long arched bonnet over a cast engine, a plain mesh radiator
  panel in a painted surround, a lamp on a stalk each side, the pan seat and a big wheel in the
  open, footplates, pedals and levers, an exhaust stack with its rain cap (2.17 m up) and an air
  cleaner, the drawbar and its pin, the three-point linkage (lower links, lift arms and rods, top
  link) and the PTO stub. 9526 triangles, a 1024 atlas; 3.24 m long, 1.82 wide, axles at x 1.15
  and -0.80, half tracks 0.62 and 0.74.
  - Parts: `body`, `body_paint` (bonnet, nose surround, side panels, cowl, mudguards: worn paint,
    tinted the farm's colour, `town/farm.rs` `TRACTORS`), `wheel_fl` `wheel_fr` (steered)
    `wheel_rl` `wheel_rr` (the game rolls each by its own radius: its hub's height), `steer` (the
    steering wheel, turned about the column: `steer_axis` points down it), and one of `opt_rops`
    (a roll bar behind the seat) or `opt_cab` (a square safety frame with a white roof, no glass:
    one farm in three).
  - `marks`: `driver_seat` (the hip point), `bars` (where the hands go on the wheel's rim, left
    first), `pegs` (the footplates under the feet), `hitch` (the drawbar's pin), `exhaust` (the
    top of the stack), `headlamps`, `taillamps`. `wheel_radius` is the front wheels',
    `wheel_radius_rear` the back.
- **`car_quad`**, a late-90s utility quad: four fat low-pressure tyres (radius 0.29, chunky
  chevron knobs) on small steel wheels, wishbones and shocks, an air-cooled single with its belt
  cover and a silencer down the right, a long straddle seat (0.80 m), footwells with pegs, wide
  mudguards, a front cowl with two lamps, a tank cover, tubular racks fore and aft, a hoop
  bumper, a tow ball; a season's mud up its plastics and on its tyres (`dirt=0.85`). 7996
  triangles, a 1024 atlas; 2.06 m long, 1.06 wide, axles at x +-0.60.
  - Parts: `body`, `body_paint` (the plastics, tinted: `QUADS`), the four wheels, and `handlebar`
    (stem, bars, grips, levers, the pod), turned about the stem (`steer_axis`).
  - `marks`: `driver_seat`, `bars` (the grips), `pegs` (the foot rests), `hitch` (the tow ball),
    `exhaust`, `headlamps`, `taillamps`.
- **`car_trailer`**, a single-axle tipping trailer: a plank deck (0.95 m up, 3.6 by 1.9) on a
  steel chassis, low drop sides and a taller headboard in worn paint, an A-frame drawbar to a ring
  3.05 m ahead of the middle of the bed, the tipping ram, lugged wheels (0.42) under the bed on an
  axle 0.30 m behind its middle. 3662 triangles with every optional part, a 1024 atlas.
  - Parts: `body`, `body_paint` (the sides, tinted), `wheel_rl` `wheel_rr`, `opt_jack` (the
    drawbar's leg: down while it stands unhitched), `opt_load` (two round bales lying across the
    deck: every farm's but the sheep farms'), `opt_stock` (a slatted aluminium stock box with a
    roof and a ramp door, stood on the deck: the sheep farms' second trailer).
  - `marks`: `hitch` (the ring), `taillamps`, and a `driver_seat` nobody uses (the notes want
    one). `axle_rear` is the axle. The game tows it about the ring on that axle
    (`core/src/sim/trailer.rs`).
- **`car_pickup`**, a small late-90s single-cab pickup (`carspec.py` `pickup`, the extras
  `x_pickup`): a square two-seat cab with doors that open like any car's, a flat deck behind it
  with a ribbed load floor, drop sides and a tailboard (painted), a ladder frame behind the cab
  and a dark back window; steel wheels on tall tyres (0.34). 16036 triangles; parts, pivots,
  marks and paint exactly as the eight cars' (it is in the table below).

## The building site's plant (`assets/plant.py`)

Two machines of no real make for Duck Pond Meadow (`harness/tasks/building-site/`, NB7), on the
same kit (`carkit.CarKit.finish`) and the farm's pieces (`farm_parts.py`). No maker's name, badge,
decal or livery, and nobody's colours: each is one faded colour all over, baked in (no `_paint`
part, nothing tinted), site-worn and muddy. Bake each with `harness/remote.sh blender run
assets/plant.py kind=dumper|excavator` (`quick=1` for unbaked previews; under a minute each), then
`tools/maps`.

- **`car_dumper`**, a forward-tip site dumper, a vehicle (`CarKind::Dumper`, after the farm's, so
  nothing renumbers; `core/src/sim/dumper.rs`, `core/src/plant.rs`, `harness/docs/plant.md`): a
  ladder chassis on four chunky lugged wheels the same (radius 0.42, axles at x 0.60 and -1.00,
  half track 0.62), a tapered skip over the front axle, the engine under a cover at the back with
  its exhaust stack, an open seat and a wheel on a pedestal between them, a hoop roll bar behind
  the seat with an amber beacon on its corner, steps, pedals, the tip and gear levers. Faded
  orange-red; the chassis and the bar dark grey. 6844 triangles, a 1024 atlas; 3.63 m long, 1.54
  wide, 2.23 to the top of the bar.
  - Parts: `body`, the four wheels (the game steers the **back** pair, the other way to a car's
    front ones: `render/farmgfx.rs` `steers_behind`), `steer` (the steering wheel, about the
    column: `steer_axis`), and `skip`, pivoted on the cross tube under its front (1.12, 0.74, 0):
    it tips forward about the file z axis with a negative angle, as a wheel rolls forward, by
    `tip_deg` (62) at the most.
  - `marks`: `driver_seat`, `bars` (the hands on the wheel's rim), `pegs` (the footplate under the
    feet), `exhaust`; no lamps.
- **`prop_excavator`**, a 360 tracked excavator, scenery (`PropModel::Excavator`, placed and posed
  by `map/src/town/plant.rs` `excavator`): steel tracks with their pads, rollers and end wheels
  (2.98 m long, 2.15 over the tracks), a blade on the ground in front, the slew ring; the house
  with its engine cover, grilles, counterweight, tank, handrail, exhaust and air intake, and a
  glazed cab at the front left with its seat and levers; a cranked boom 3.6 m between its pins, a
  dipper 1.9 m, a toothed bucket. Blue-grey; the undercarriage and the bucket dark grey. 4768
  triangles, a 1024 atlas.
  - Parts, each hung on the one before by its pivot: `body` (the undercarriage), `house` and
    `glass` (the cab's panes: see-through in the game) slewing about +y through (0, 0.9, 0),
    `boom` pitching about the file z axis through its foot pin (0.70, 1.45, 0.15), `dipper` about
    the pin at the boom's end (4.30, 1.45, 0.15), `bucket` about the pin at the dipper's end
    (6.20, 1.45, 0.15). It is built with the arm stretched out level (the three pins on one
    line), so a part's angle is its turn from that, positive upwards.
  - The `.json` (not read by the game: `plant.rs` has the numbers) gives `poses`, the two the
    game uses, in degrees, the boom's found by the script so that the bucket's lowest point is
    on the ground (`parked`: 17, -135, 94) or half a metre into it (`dug_in`: 8.3, -80, 9.7), and
    `rams`: the lugs the three hydraulic rams run between, each in its own part's frame. The
    rams are not in the model (their length is the pose's): the game draws them.

## The horsebox (`assets/horsebox.py`)

**`car_horsebox`**, a late-90s British rigid horsebox of about 7.5 tonnes and of no real make (no
badge, maker's name or livery; the plate is made up), a vehicle (`CarKind::Horsebox`, after the
dumper, so nothing renumbers; `core/src/sim/horsebox.rs`, story scene 09). A flat-fronted day
cab, `_paint` tinted (`Car::color`), on a ladder chassis with twin rear wheels; behind it a tall
coachbuilt box, cream with a painted band (tinted), a rounded Luton over the cab, barred windows
for the two stalls, a groom's door on the nearside, roof vents, rear posts and lamps, an underrun
bar. Inside: lining, kick boards, a padded partition down the middle and a breast bar, the floor
matted. 7.9 m long, 2.44 wide, 3.32 high; the box floor 0.95 up. 14016 triangles, a 2048 atlas.
Bake with `harness/remote.sh blender run assets/horsebox.py` (`quick=1` for unbaked previews),
then `tools/maps`.

- Parts: `body` and `body_paint`, the wheels (`wheel_rl`, `wheel_rr` are the twin pairs, pivoted
  on the inner wheel), the cab doors (`door_fl`, `door_fr` and their `_paint`, hinged at the
  front), and `ramp` and `ramp_paint`: the full-width ramp at the back, built shut (standing up
  with its walking face, the battens, towards the inside), pivoted at its hinge (`-3.875, 0.95,
  0`) at the floor's level. Let down it turns about the file z axis with a **positive** angle
  (its top swings back) by `ramp_deg` (113.18, solved so that its end is on the ground: a 23
  degree slope), by `Car::tip` from 0 shut to 1 down (`render/farmgfx.rs`).
- The `.json` adds `floor`, `ramp_deg`, `ramp_len` (2.25), `ramp_width` (2.20), `batten` (how
  far the battens stand proud of the face, 0.03) and `box` (its back, the front wall of the box
  and its half width); `sim/horsebox.rs` has the same numbers (its test checks the ramp against
  the ground). `marks`: `driver_seat` (right-hand drive), `headlamps`, `taillamps`, `exhaust`.

## The mobility scooter (`assets/scooter.py`)

**`car_scooter`**, a British Class 3 pavement scooter of no real make (no badge, maker's name,
decal or livery), a vehicle (`CarKind::Scooter`, after the horsebox, so nothing renumbers;
`core/src/sim/scooter.rs`, `harness/docs/scooters.md`). Four small wheels (front radius 0.125,
back 0.145; axles at x 0.42 and -0.42, half track 0.235 and 0.245) with spoked hubs; a rounded
front shroud and a rear shroud over the transaxle, `_paint` tinted (`Car::color`), on a low deck
with a ribbed rubber mat, bumpers, anti-tip wheels; a padded swivel captain's seat with a
headrest and flip-up armrests on a chrome post; the tiller with its loop handle, grips and thumb
levers, a dash with a gauge and key, a headlamp, a mirror on a stalk and a wire basket; tail
lamps, indicators and reflectors, a tartan bag and a walking stick in its cup at the back.
Burgundy in the previews. 1.54 m long, 0.59 wide, 1.36 high (the mirror). 8516
triangles (body 3288, body_paint 544, handlebar 1468, each wheel 804), a 1024 atlas. Bake with
`harness/remote.sh blender run assets/scooter.py` (`quick=1` for unbaked previews), then
`tools/maps`.

- Parts: `body`, `body_paint`, the four wheels (the front pair steer), and `handlebar` (the
  tiller, its dash, lamp, mirror and basket), turned about the tiller's column through (0.20,
  0.86, 0) along `steer_axis`.
- `marks`: `driver_seat`, `bars` (the grips), `pegs` (the feet on the deck), `headlamps`,
  `taillamps`.

## File format

`HWM2`, exactly as written by `hwm.Kit.finish()` and read by `map/src/meshgen.rs` `parse_hwm`: u32 mesh
count, then per mesh a 16-byte name, u32 vertex count, u32 triangle count, 3 f32 pivot, vertices as
8 f32 (position relative to the pivot, normal, uv), u32 indices. All parts of a vehicle share its
one atlas (1024 x 1024). The three textures share the one unwrap:

- `car_<kind>.png` - base colour, sRGB, ambient occlusion multiplied in. This is all the Fyrox
  client needs.
- `car_<kind>_n.png` - tangent-space normal map (linear data, +Y up). Mostly flat: the bodywork's
  shape is in the vertex normals; this carries cloth weave, rubber and plastic grain, rounded edges.
- `car_<kind>_r.png` - linear data: R ambient occlusion, G roughness (paint 0.4, glass 0.1, tyres
  and trim rough), B metallic (chrome, alloy wheels, lamp bowls).

## Axes (as stored in the file)

The exporter turns Blender's (x, y, z) into (x, z, -y), so in the `.hwm` and `.json`:

- **+x is forward**, **+y is up**, **+z is the car's right-hand side** (the driver's side; -z is the
  nearside / passenger side / kerb side).
- The origin is on the ground under the middle of the car; the wheels touch y = 0.
- Note that `map/src/models.rs` `car_parts` builds the old cars with z forward and x across; the
  Blender cars have x forward, so they need a quarter turn about y when placed.
- Surfaces are single-sided with outward normals; the model is built to be drawn with back-face
  culling (the insides of the cabin, doors and glass have their own inward-facing faces).
- The normals in the file on the body panels are the exact normals of the body surface, not
  averages of the triangles' normals, which is what makes the paint shade smoothly on a mesh this
  coarse. Use them as they are; do not recompute normals on import.

## Parts

Every vertex position is relative to its part's pivot; a part is placed at
`car transform * translate(pivot) * (the part's own rotation)`.

| part | pivot | moves how |
|---|---|---|
| `body` | origin | fixed. Everything that is not paint: glass, seals, bumpers (except the sports), lamps, plates, interior, arch liners, grille, wipers, exhaust, mudflaps, aerial |
| `body_paint` | origin | fixed. Painted panels: shell, bonnet, tailgate / boot lid, rear doors, nose and tail panels, fuel flap, arch lips (sports: bumpers, spoiler, skirts, mirrors) |
| `wheel_fl`, `wheel_fr`, `wheel_rl`, `wheel_rr` | wheel centre | spin about the file z axis (the axle); rolling forward moves the top of the wheel towards +x. Fronts steer about +y through the same pivot. `l` = left (file z < 0), `r` = right |
| `door_fl`, `door_fl_paint` | front hinge line of the nearside front door (same pivot for both) | swing about +y. **`door_fl` opens with a negative angle** (right-hand rule about +y), up to about -62 degrees |
| `door_fr`, `door_fr_paint` | front hinge line of the driver's door | swing about +y. **`door_fr` opens with a positive angle**, up to about +62 degrees (70 starts to bury the front edge in the wing) |
| `light_l`, `light_r` | centre of each blue lens | police kinds only: the two lenses of the roof bar, separate so they can flash (swap material / scale / hide). The bar itself is in `body` |

The roof bar (`x_cop`) is a late-90s British one: long, low and straight across the roof, 0.25 m
fore and aft and 0.095 m from its base to the top of the lenses; a black base 15 mm clear of the
highest point of the roof under it, on two rubber feet that stand on the roof (taller towards its
crowned edges) with a strap from each down to the door frame; a blue lens over each half, a white
box in the middle with POLICE in dark blue ahead and behind, and rounded black end caps.
| `rack` | on the roof, at the origin in x and z | van only, optional: roof rack and ladder. Simply leave it out to get a bare van |

The door parts carry: the outer skin (paint), window glass, rubber seal, handle, mirror, rubbing
strip, and an inner card with armrest, winder, release and pocket. With a door open the body shows
the aperture with a dark seal rim, the sill, the B-pillar, the seat and the dashboard. Rear doors
(saloon, 4x4) and the van's sliding and rear doors are fixed panels with real shut lines.

The interior (in `body`): two front seats with headrests, rear bench (not in the vans), dashboard
with instrument binnacle and dials, **steering wheel on the right** (file +z), column stalks, centre
console, gear lever, handbrake, parcel shelf, door cards, headlining, carpet.

## Paint and tinting

- Parts whose names end in `_paint` are baked in neutral light grey (albedo 0.8 linear, about 231 in
  the PNG) with only ambient occlusion, a little mottle and road dirt along the sills. **Multiply
  their texture colour by the car colour** (times 1.25 if you want the colour at full strength:
  the previews use `tint / 0.8`).
- Everything else must not be tinted.
- `police` and `swat` have **no `_paint` parts**: their white paint and orange stripe are baked in
  their real colours into `body`, `door_fl`, `door_fr`. The rule "tint exactly the parts whose names
  end in `_paint`" therefore works for all eight.
- Shut lines are real gaps, about 10 mm wide, with dark walls (in the untinted parts); the front
  doors carry a rubber lip behind the gap so you cannot see through it.

## Glass and lamps (the pipeline is opaque)

- Glass is an opaque dark surface. What you would see through it is **painted onto it**: the bake
  looks straight through each pane (along its normal) at the real interior and mixes that half and
  half with a dark blue-grey gradient. So the dashboard top, steering wheel, seat backs and
  headrests show faintly through the windscreen and side windows, with no parallax. From inside
  (through an open door) the far windows are pale grey-blue panels.
- If the game later gets real transparency: the glass faces are the ones with the darkest texture
  in `body` / `door_*`; the interior behind them is fully modelled.
- Headlamps are real recesses: a bright reflector bowl and bulb behind a ribbed lens. The lens is
  opaque too, painted the same way (it shows the bowl behind it).
- Tail lamp clusters have separate amber / red / white lens faces. Front indicators are amber.
- `marks` in the `.json` gives, in file coordinates, `headlamps` (2), `taillamps` (2), `exhaust`,
  and `driver_seat` (hip point of the driver, for seating a figure), for placing glows and smoke.
- Number plates are painted into the texture: white at the front, yellow at the rear, a different
  invented registration on each vehicle.

## Rebuilding

    node harness/blender.mjs serve 9878                                           # if no bridge is up
    node harness/blender.mjs run assets/cars.py --port 9878 kind=hatch            # bake one (4-10 min)
    for k in hatch mini sedan sports jeep van police swat pickup; do node harness/blender.mjs run assets/cars.py --port 9878 kind=$k views=front,rear; done
    node harness/blender.mjs run assets/cars.py --port 9878 kind=hatch quick=1 views=front,open   # unbaked look, ~20 s

Run the kinds one per command: all eight in one call outlasts `blender.mjs`'s ten-minute socket
timeout. Arguments: `kind=`, `quick=1` (no bake; previews are `assets/out/car_<kind>_q_*.png`),
`views=front,side,rear,left,open,cabin,top,nose,tail,wheel` (default all ten), `tex=512|1024|2048`,
`cam=x,y,z,tx,ty,tz,lens[,open]` (one custom view, Blender coordinates), `dump=1` (list objects),
`debug=1`.

- `assets/carspec.py` - the eight specifications and the farm pickup's: profiles, door and window positions, lamps,
  wheels, registration. Change a car here.
- `assets/cars.py` - the builder: shell, doors, cabin, wheels, nose and tail, details, and the
  per-vehicle extras (`x_cop`, `x_sports`, `x_jeep`, `x_van`, `x_rack`, `x_swat`, `x_pickup`).
- `assets/carkit.py` - the kit (`CarKit`, a subclass of `hwm.Kit`): the body surface, regions
  triangulated with a constrained Delaunay triangulation, boundary strips, the bake (colour,
  occlusion with the wheels moved clear, see-through pass, position-mapped decals), posed previews.
  `hwm.py` is used unchanged (its materials and primitives; the finishing step is the kit's own,
  following hwm's file conventions).

Previews (`assets/out/car_<kind>_<view>.png`) are rendered with the baked texture, back faces
culled and the paint parts tinted, which is what the game should show. Each view is lit from the
camera's side: at grazing light Cycles draws shadow-terminator blotches on coarse smooth meshes
that a rasteriser does not. `open` and `cabin` have the
driver's door at +62 degrees, the nearside door at -35 and the front wheels steered 24 degrees.

## Per-vehicle numbers

Lengths in metres, file coordinates. `half track` is the distance of each wheel centre from the
centre line; `axles` are the x of the front and rear wheel centres. Lengths match `Spec.len` to
within 2 cm. Width is measured over everything but the mirrors (door handles, rubbing strips, arch
lips, bumper ends), so it is 4-10 cm more than `Spec.w`, which the body shells themselves match;
the mirrors stick out about 0.13 more each side. Heights are `shape()`'s roof heights (the 4x4's
1.83 includes its roof rails; its roof is at 1.78; the van's rack and the light bars are extra).

<!-- numbers -->
| kind | triangles | length x width x height | wheel radius | half track | axles (front, rear) | front door hinge (x, y, |z|) | reg |
|---|---|---|---|---|---|---|---|
| `hatch` | 17592 | 3.76 x 1.68 x 1.43 | 0.28 | 0.710 | 1.240, -1.200 | 0.870, 0.60, 0.798 | P417 KVN |
| `mini` | 17344 | 3.42 x 1.63 x 1.36 | 0.26 | 0.680 | 1.120, -1.100 | 0.760, 0.60, 0.768 | E862 TBR |
| `sedan` | 19770 | 4.42 x 1.79 x 1.39 | 0.30 | 0.750 | 1.320, -1.300 | 0.930, 0.60, 0.848 | L253 HPY |
| `sports` | 19090 | 4.06 x 1.84 x 1.37 | 0.31 | 0.765 | 1.300, -1.220 | 0.890, 0.60, 0.848 | N908 JDC |
| `jeep` | 19544 | 4.46 x 1.92 x 1.83 | 0.39 | 0.765 | 1.320, -1.250 | 0.800, 0.60, 0.896 | M64 RFT |
| `van` | 19370 | 4.82 x 2.04 x 1.96 | 0.33 | 0.865 | 1.500, -1.450 | 1.080, 0.60, 0.968 | K731 WAJ |
| `police` | 20658 | 4.22 x 1.77 x 1.39 | 0.30 | 0.741 | 1.260, -1.241 | 0.888, 0.60, 0.838 | R552 GNL |
| `swat` | 20580 | 5.22 x 2.15 x 1.96 | 0.36 | 0.909 | 1.625, -1.571 | 1.170, 0.60, 1.021 | N193 UBB |
| `pickup` | 16036 | 4.42 x 1.73 x 1.65 | 0.34 | 0.720 | 1.300, -1.250 | 0.860, 0.60, 0.808 | R318 DVN |

Triangles per part, and lamp positions (file coordinates):

- `hatch`: body 9118, body_paint 3140, door_fl 1477, door_fl_paint 262, door_fr 1477, door_fr_paint 262, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[1.755, 0.609, -0.428], [1.755, 0.609, 0.428]], tail lamps [[-1.763, 0.7, -0.587], [-1.763, 0.7, 0.587]]
- `mini`: body 9094, body_paint 3100, door_fl 1406, door_fl_paint 241, door_fr 1406, door_fr_paint 241, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[1.622, 0.635, -0.485], [1.622, 0.635, 0.485]], tail lamps [[-1.635, 0.673, -0.562], [-1.635, 0.673, 0.562]]
- `sedan`: body 10874, body_paint 3928, door_fl 1333, door_fl_paint 223, door_fr 1333, door_fr_paint 223, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[2.106, 0.632, -0.507], [2.106, 0.632, 0.507]], tail lamps [[-2.133, 0.723, -0.5], [-2.133, 0.723, 0.5]]
- `sports`: body 9156, body_paint 4794, door_fl 1273, door_fl_paint 369, door_fr 1273, door_fr_paint 369, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[1.834, 0.59, -0.465], [1.834, 0.59, 0.465]], tail lamps [[-1.925, 0.7, -0.592], [-1.925, 0.7, 0.592]]
- `jeep`: body 10736, body_paint 4156, door_fl 1220, door_fl_paint 178, door_fr 1220, door_fr_paint 178, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[2.166, 0.895, -0.65], [2.166, 0.895, 0.65]], tail lamps [[-2.164, 0.88, -0.757], [-2.164, 0.88, 0.757]]
- `van`: body 9330, body_paint 4880, door_fl 1236, door_fl_paint 194, door_fr 1236, door_fr_paint 194, rack 444, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[2.299, 0.785, -0.62], [2.299, 0.785, 0.62]], tail lamps [[-2.36, 0.8, -0.842], [-2.36, 0.8, 0.842]]
- `police`: body 15346, door_fl 1540, door_fr 1540, light_l 188, light_r 188, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - light bar lenses: `light_l` at [0.0477, 1.4535, -0.299], `light_r` at [0.0477, 1.4535, 0.299]
  - headlamps [[2.01, 0.632, -0.502], [2.01, 0.632, 0.502]], tail lamps [[-2.036, 0.723, -0.494], [-2.036, 0.723, 0.494]]
- `swat`: body 15488, door_fl 1430, door_fr 1430, light_l 188, light_r 188, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - light bar lenses: `light_l` at [1.0292, 2.0109, -0.381], `light_r` at [1.0292, 2.0109, 0.381]
  - headlamps [[2.49, 0.785, -0.652], [2.49, 0.785, 0.652]], tail lamps [[-2.557, 0.8, -0.885], [-2.557, 0.8, 0.885]]
- `pickup`: body 7284, body_paint 3570, door_fl 1419, door_fl_paint 244, door_fr 1419, door_fr_paint 244, wheel_fl 464, wheel_fr 464, wheel_rl 464, wheel_rr 464
  - headlamps [[2.083, 0.81, -0.58], [2.083, 0.81, 0.58]], tail lamps [[-2.2, 0.79, -0.71], [-2.2, 0.79, 0.71]]
