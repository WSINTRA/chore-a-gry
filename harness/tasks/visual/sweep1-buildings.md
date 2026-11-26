# Visual, sweep 1: Buildings and places

Sweep 1 (2026-11-26): how the tasks were found, and the size and priority each carries, are
in [README.md](README.md); the summary is `harness/tasks/sweep1.md`.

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
