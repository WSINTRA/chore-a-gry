# Horses and traps (user request; next round, after the player-model and gameplay agents finish)

- [x] **H1 Horse-and-trap as a vehicle.** `CarKind::Trap` in `sim.rs`: paces instead of a throttle
  (W trots at 20 km/h, Shift canters at 35 while the horse's wind lasts, Space holds a walk or pulls
  up, S backs), a turning circle about twice a car's, no burning or exploding (knocks cost the trap
  until it sheds a wheel and stops; gunfire and bangs make the horse bolt for a few seconds; the
  horse is never hurt). Drawn by `render.rs` `sync_trap` and `beasts.rs` `animate_horse`: walk, trot
  on diagonal pairs and canter from the real speed and distance, body riding on the hooves that are
  down, head nodding at the walk, tail carried, wheels turning with distance, the horse leading the
  cart into a turn, collar, pad and breeching, a seated driver (a pedestrian for NPCs, the player
  when he drives) with reins through the terrets to the bit. NPC traps are about one vehicle in
  fifteen in town and one in three on the lanes; cars sit behind one at its pace. Hooves (clip-clop
  following the gait) and iron tyres in `main.js` `hooves()`, no engine. Scenarios `trap`
  (`walk-side*`, `trot-side*`, `canter-side*`, `turning-*`), `traffic-traps`. Still wrong:
  - hooves slide a little at the trot and canter (the legs are rigid two-piece and swing less than
    the ground covered needs): `trap` `trot-side*`;
  - there are no traces, the shaft tips stand ahead of the shoulder, and the pad and breeching are
    plain bands that float a little off the barrel: `trap` `standing-side`, `driver-front`;
  - cars never overtake a trap, they follow it; on a long lane that makes a queue (which is true
    to life but nobody has checked how it plays);
  - the NPC driver is a pedestrian sat down: no whip hand, no looking about;
  - the broken trap tilts with a wheel laid beside it (`trap` `shed-a-wheel`), but the driver sits
    level and the horse stands as if nothing had happened.
- [x] **H2 More horses.** `world::HorseSpot` (coat, size, roam) placed in `town.rs`: a neighbour's
  mare on the home green, cobs tethered on about six greens in ten (always the one north of the
  camp) and on one lane verge in six, and two to four turned out loose in four pastures in ten.
  `animals.rs` makes the loose ones wander a few metres at a walk, graze, keep apart, trot away
  from a motor and stay inside their field; the player cannot walk through them. Coats: piebald,
  bay, skewbald and dapple grey, baked on the same unwrap by `assets/horse.py` (`horse_*.png`,
  1024 px). Scenarios `horses`, `home` (`mare`, `green-from-above`). Still wrong: a loose horse
  walks through a parked car or another animal's collider if one is in its field (the fields are
  kept clear, but a car driven in is not avoided once it stops); tethered horses have a peg but
  no rope; the bay and the grey have only been seen from a distance (`horses`
  `pasture-from-the-gate`, `traffic-traps` `lane-front`), nobody has looked at them close up.
- [x] **H3 Getting in and out.** `sim.rs` `Board` / `update_board`: round to the driver's door (the
  right; the other side if the door is against a wall; either step of a trap), a hand to the
  handle, duck and slide across (or a foot on the step, up and round onto the box), and the
  reverse on leaving: about a second, up to two when he has to go round the car. Being hurt or
  knocked down breaks it off, F again backs out, a vanished or burning vehicle ends it, and it is
  forced to finish after 3.2 s whatever happens. Leaving at over 4 m/s is still the old bail-out.
  Poses in `render.rs` `board_pose` (per-leg sit, reach with either hand, duck, rise). The cars are
  one mesh, so nothing swings: `CarGfx::door` is there for a door node and `Sim::door_open(car)`
  gives its angle (0..1). Scenarios `enter-car` (`round-and-in*`, `door-in*`, `door-out*`),
  `mount-trap` (`climb*`, `get-down*`). Still wrong: he passes through the door skin and is
  simply hidden once sat in a car (no interior yet, see V2/B4); pedestrians and police still
  appear beside a car when they bail out; the walk round the car is a fixed 6 m/s jog.
- [x] **H4 Coursing on the fields.** A quarter of pastures (`town::pasture_of`): three men by the
  south hedge, one holding a running dog on a slip. Every 12 to 22 s a hare breaks from a side
  hedge, crosses in front, and is given law; the dog is slipped, runs her up the field at about
  60 km/h in a double-suspension gallop and runs wide at each of her jinks; she goes through the
  far hedge, the dog casts about and trots back. The dog is held off her in the rules (never
  within a metre; `animals.rs` `the_hare_always_gets_away`). Scenario `coursing` (`the-course*`).
  Still wrong: the men are standing figures with no reaction (no shout, no walking up); the dog's
  back cannot flex, so the gallop is all legs and pitch; the hare is small and grey against the
  grass from any distance; the dog and hare pass through sheep-free grass only because coursing
  fields are kept empty.
- [x] **H5 Stray dogs on the terraces** (the author: "a couple of wild dogs that run around the
  terraces like we have sheep in the fields"). `core/src/strays.rs`: 23 haunts (a terraced
  street, an estate road or a back alley each, in Staithe Bank, Kiln Garth, Langrigg Rows and the
  estates; never the town centre, the front, the docks or the fields) each with a pack of one to
  three: a brindle lurcher-ish mongrel, a black-and-tan terrier cross (drawn short and stocky), a
  scruffy grey (`assets/hound.py` coats on the running dog's mesh, `hound_brindle.png`,
  `hound_blacktan.png`, `hound_grey.png`, at the end of the texture list). They trot the back half
  of the pavement or the middle of the alley, the others loosely on the leader's trail; sniff at
  bins and lamp posts, scratch, sit, lie out flat in a sunny spot; cross only when nothing is coming
  (sat at the kerb till it is), straight over and never back and forth; bark at Ladjo within 7 m
  (positional `bark`/`yap`, `Fx::SoundAt`) and keep 4.6 m off; scatter when he sprints at them and
  come back; run beside a passing horse and trap on the pavement, barking, and give it up (nothing
  is done to the horse). Traffic brakes for them, they hop out of the way and never go under a
  wheel. Own ids and dice: the told stream changed only by the new snapshot fields (TOLD_DUMP
  diff). Come on and go only out of sight (`stray_pops` 0); cut sets and roads kept clear by a
  scene lose them (`TownCue::Strays`); one mesh each beyond 55 m. Scenario `strays`
  (`trotting-*`, `close-sniffing`, `close-sitting`, `close-scratching`, `close-lying`,
  `crossing-car-coming`, `crossing-car-by`, `crossing-over*`, `far`, `chasing-*`, `barking*`,
  `scattering*`); `strays_off`, `strays_hit`, `stray_pops` stay 0. Core tests in
  `core/src/strays/tests.rs` (and `soak_every_haunt`, `--ignored`: every haunt two minutes, the
  longest on a road 1.6 s). Still wrong: the pose is the rigid running dog's, so the terrier is a
  small lurcher rather than a real terrier and lying on its side reads as a log from a distance;
  on estate roads they often walk the grass verge rather than the flags; nobody else (the
  townspeople, other dogs) reacts to them.

More for the horse (trotting matches, dealing at the fair, keeping the cob): `horsemanship.md`, tasks H6 onwards.
