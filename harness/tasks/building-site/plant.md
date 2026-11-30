# The building site: the Blender lane: the plant, the dumper as a vehicle

Tasks of [the building-site plan](README.md) (the checks for every task and the order are there).

- [x] **NB7 Plant from Blender (done 11-28: the two needed, `assets/plant.py`; the excavator stands dug in by the plot at footings, `town/plant.rs`; not drivable, and no optional plant: open question 5) (about 1 day for the two needed, more for the optional ones;
  parallel from the start).** Scripts in `assets/` (`assets/props.py` or a new `plant.py`),
  baked, listed in `meshgen.rs`, then `tools/maps` re-run (a core test fails until you do). No
  maker's badges or names; colours from no maker:
  - **360 tracked excavator** (needed; high complexity, 5–6 h): tracks, slew house, boom,
    dipper, bucket and cab glazing, rigged as three parts so the arm can be posed (dug in,
    parked).
  - **Forward-tip dumper** (needed; medium, 3–4 h): skip, rear-steer chassis, roll bar, seat.
    Built as a vehicle (NB8), so it follows `assets/CARS.md`'s parts.
  - **Backhoe loader** (optional; high, 5–6 h).
  - **Telehandler** (optional; high, 5 h).
  - **Ready-mix lorry** (optional; high, 6 h; could later join the traffic).

  Fixed when the props stand in `newbuild-over-the-site` with their colliders, and the bake and
  `tools/maps` outputs are committed.

- [x] **NB8 The dumper as a vehicle (about 4 h, after NB7's dumper).** Done 11-28: `CarKind::Dumper`, `core/src/plant.rs`, `harness/docs/plant.md`; T tips the skip; the site keeps three (`newbuild::dumpers`: two in the plant pen, one by the plot whose slab is down). Taking a parked one raises no heat, as with any parked vehicle.
  - Add `CarKind::Dumper` last in `sim/cars.rs`, so nothing renumbers, as `Moto` was.
  - Slow (about 15 mph), heavy, and it tips the skip with a key.
  - It is never in the traffic: one or two parked in the plant pen, and one about the plots by
    day.
  - Stealing it raises heat as any vehicle does.
  - Add its harness `spawn` word in `harness/docs/`.

  Fixed when a `newbuild-dumper` steps scenario spawns and drives one round Meadow Way, and
  `feature_*.told` goldens move only by the new kind.
