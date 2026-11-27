# Beck Lane Ground

Skelby's football ground (`core/src/town/stadium.rs`, the `football` place "Beck Lane Ground" in
`core/map/network.txt`) is a new all-seater ground of the mid-nineties on the works land between
Beckfoot Road and Skel Beck. It is modelled on the new grounds of that time built on old dock and
works land by a river, and the Riverside Stadium in Middlesbrough above all, without copying it.
Nothing of that club appears: no crest, name, lettering, sponsor or mascot.

## What the Riverside was like, 1995 to the late nineties

- **When and what.** It opened on 26 August 1995, against Chelsea, before 28,286 people. It was
  the first big English ground built to meet the Taylor Report, an all-seater bowl, and the
  largest new football stadium in England since the war. It cost about £16m and was built in
  under nine months. [W] [SG] [SDB] [OB]
- **The stands.** It had four stands round the pitch (North, East, West and South), with the
  corners open at first. In 1998 two corners were filled for about £5m, adding about 5,000 seats
  and taking it from about 30,000 to 35,100. Sources disagree on which corners. [W] [CC] [OB] [WM]
  - The West Stand was the main stand: the largest, with the executive boxes, the changing rooms
    and the players' tunnel. It is the only stand with a second tier; sources do not agree on how
    many tiers the others have. [W] [FGG] [SDB]
  - The pitch is about 105 by 69 m. [W]
- **The roof.** Cantilever roofs give every seat a clear view. Translucent panels between the
  roof and the back of the seats let light reach the pitch. [OB] [W] [FGG] No source says how the
  1995 floodlights were mounted; here they run along the roof edges, as on many grounds of the
  time, rather than on pylons.
- **Colours.** The seats are red, with lettering in white seats in the top tiers. The cladding's
  colour is not given in any source; one unverified note speaks of grey panels and opaque glass on
  the West Stand. [W]
- **Setting.** It stands at Middlehaven, on old dock land by the Tees, between the river and the
  railway, with the Transporter Bridge in view about a mile off. [SDB] [WM] [SG] [MH] [CC] The dock
  clock tower stands near it; it held water for the hydraulic cranes and gates. [CT] [HE]
- **Getting there.** It is a 10 to 20 minute walk from the station under the railway, with car
  parks on the surrounding land and the away coaches parked near the away end. [SG] [FGG]
  - These sources are modern. None describes the 1990s match day: the stewards, mounted police,
    burger vans and programme sellers here are what grounds of the time had, not things a source
    records.
- **Not of the nineties.** The old ground's gates at the entrance, the statues and the engraved
  brick path all came in 2005 or later, so they are left out. [W] [WM] [SG]
- **Who built it.** It was designed by the Miller Partnership, with Ove Arup & Partners as
  engineers and Taylor Woodrow as contractor. [SDB] [WM] [W]

Sources:
[W] https://en.wikipedia.org/wiki/Riverside_Stadium ·
[SDB] https://stadiumdb.com/stadiums/eng/riverside_stadium ·
[WM] https://waymarking.com/waymarks/wmNMMA_Riverside_Stadium_Middlesbrough_UK ·
[SG] https://www.stadiumguide.com/riversidestadium/ ·
[FGG] https://www.footballgroundguide.com/leagues/england/championship/riverside-stadium-middlesbrough.html ·
[OB] https://www.oneboro.co.uk/middlesbrough-fc/riverside-stadium ·
[CC] https://co-curate.ncl.ac.uk/riverside-stadium ·
[MH] https://en.wikipedia.org/wiki/Middlehaven ·
[CT] https://co-curate.ncl.ac.uk/dock-clock-tower and https://britishlistedbuildings.co.uk/101139871-dock-clock-tower-central-ward ·
[HE] https://historicengland.org.uk/images-books/photos/item/DP597238

## The club

**Skelby Town AFC** ("the Town") play in red and white. Their home shirt is red and white
stripes (the `person_redwhite` look), and away fans come in black and white stripes
(`person_stripes`).

The crest is a red shield with a white border. On it, a white coble under sail rides the beck's
blue waves, under a gold star (`stadium::CREST`).

The advertising boards round the pitch are for the town's own firms: the *Skelby Gazette*,
Savemore, Kwik Valu, Staithe Fisheries, Hartwell's, The Ship Launch and Beckfoot Works.

## The ground

The ground takes a 104 m square site (`stadium::HALF`), facing Beckfoot Road square on. Its back
is to Skel Beck, with a railed walk along the water. The land falls about 10 m from the road to
the beck. The ground is built level with the road at the main entrance. Its walls go down onto a
blockwork plinth, which is tallest by the water, so the beck side stands about 25 m high with
doors out onto the walk. The turnstiles and the huts stand on the land where they are.

- **Pitch.** 72 by 46 m, two thirds of the real size like the rest of the town. It is mown in
  stripes across (`T_PITCH`) and marked out, with goals, corner flags, the dugouts in front of the
  main stand and the advertising boards.
- **Stands.** Four single-tier stands rake up at 0.45 (`T_SEATS`: red tip-up seats, a row a
  repeat), with gangways and vomitories. SKELBY is spelt in white seats across the stand opposite
  the main stand, and TOWN across the west (home) end.
  - The main stand is 18 m deep, with a row of glazed executive boxes at the top of its seats.
  - The beck stand is 16 m deep; the ends are 9 m.
- **Roofs.** Cantilever roofs of silver profiled sheeting (`T_CLAD`) run from the back wall out
  over the seats. White steel trusses stand up over each roof: a mast at the back, a top chord
  down to the front edge, and braces in a W.
  - The front edge has a white fascia with a red band.
  - The floodlights are a line of lamps under each fascia, aimed at the pitch: ten lights for the
    whole ground, on after dark.
- **Corners.** The corners are open, each with a glazed eight-sided stair tower.
- **Outside.** A blockwork plinth with silver cladding above, a red band under a white cope, and
  stair cores standing out from the back walls.
- **Main stand front, on Beckfoot Road:**
  - the entrance block: three floors of reception glazing, SKELBY TOWN AFC on its fascia, the
    crest on a panel above, the doors under a canopy marked RECEPTION;
  - BECK LANE in big red letters on the cladding either side;
  - the ticket office, the players' and officials' entrance and the club shop;
  - turnstile blocks with numbered gates (1 to 10 and 11 to 16);
  - programme huts at the two front corners.
- **Ends.** Turnstiles on each end's outer face: gates 25 to 32 at the home (west) end, and 17 to
  24 at the away (east) end under its sign.
- **Car park.** The car park and coach park (`area carpark "Beck Lane Car Park"`) are beside the
  away end. They have marked bays, a few parked cars (keyed by the bay's position), yellow coach
  bays at the back, lamp columns, and the burger and hot-dog vans.
- **From a distance.** `stadium::far` (its kind's stand-in, `places/football.rs`) draws the stands, roofs and pitch as blocks, and the
  floodlights as specks after dark. The ground is on the skyline (`PlaceKind::skyline`).

## Match day

The match is in the afternoon, or in the evening under the floodlights (`crowd::ground_spots`,
`crowd::spots`):

- fans in red-and-white scarves (`Human::scarf`, `render::folk::scarf_geo`) walk up both
  pavements of Beckfoot Road;
- some wear the striped shirt, home or away;
- queues stand at the turnstiles, and fans gather round the programme huts;
- stewards in hi-vis stand at the gates and the doors;
- the "Match day" job's fare is put down in front of the main stand.

Police horses are not yet built: the game has no mounted rider apart from the player.

Scenario `stadium`.
