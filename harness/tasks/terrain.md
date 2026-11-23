# Terrain and countryside (added with the hills)

- [x] **L1 Far terrain is one flat green.** Done with M3: distant land has each field in its own
  texture, lanes between, hedges, walls, hedgerow trees and woods. `far`, `terrain`
  (`fields-overview`, `moor-overview`), `map-aerial`.
- [ ] **L2 Big buildings on slopes stand on tall brick plinths.** `terrain` (`estate-slope-overview`):
  towers, parades and sheds take the highest corner as floor level. Fixed when: they step, or the
  ground is cut and filled so doors meet the pavement.
- [ ] **L3 Driving ignores gradient.** Cars tilt with the ground but hills do not slow or speed them.
- [ ] **L4 Crop field rows shimmer** at a distance (`terrain` `west-fields`).
