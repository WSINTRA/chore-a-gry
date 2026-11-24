# Town

- [x] **T1 Draw distance pop-in.** Beyond the loaded cells every block now has a low-detail
  stand-in out to 1.9 km (M3): what loads at 320 m replaces a box of the same size and colour
  rather than appearing against the sky. `far` (`town-from-above-the-viaduct`,
  `town-from-a-kilometre-nearer`, `town-on-arriving`).
- [ ] **T2 Streets are too wide and bare.** Partly done: roads have classes (`world::Road`,
  `core/MAP.md`): terraced streets are 10.4 m with wide flags and cars half on the pavement,
  estate roads 12.8 m with grass verges and the odd young tree, lanes 7.2 m with no markings,
  main roads keep 16 m with a hatched middle, bus-stop cages and shelters, and A-roads in the
  country have centre and edge lines; traffic keeps to a lane that suits each (`Road::lane`).
  `districts` (`semis`, `terraces`), `border`. Streets now have names and name plates (M10), and
  give-way lines are only painted where three roads meet and not across a main road that
  carries on. Still bare: no kerb drops, drains, road wear, speed bumps, parked-car rhythm
  outside houses; verges are plain strips.
- [ ] **T3 Houses are flat-fronted.** `districts` (`semis`, `terraces`): windows, doors and sills
  are paint on a plane. Fixed when: doors and windows are recessed, sills and lintels stand proud,
  semis have a bay or porch, gutters and downpipes are geometry.
- [ ] **T4 Texture repetition.** `districts`: every terrace bay is one of three tiles, and grass,
  tarmac and pebbledash tile visibly at distance. Fixed when: more variants and large-scale
  variation break up the repeats.
