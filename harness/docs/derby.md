# The derby: seven vans on The Green

`core/src/derby.rs` (the feature), `core/src/derby/tally.rs` (the count), `round.rs` (the
round), `arena.rs` (the oval); drawn by `core/src/render/derby.rs` and the page's `drawDerby`
(`executor-wasm/main.js`); the PA's lines are the `barks` scene `story/scenes/derby.txt`.
Part of the harness's reference: `harness/README.md`. Scenario `derby`.

A hidden egg. He drives seven different panel vans (`CarKind::Van` only: not the farms' pickups,
not the police's carriers, not his own or a job's, not one held by another feature) onto The
Green. A van counts as soon as he drives it on and for as long as it stands there; driven off,
towed or tidied away, burnt or wrecked, it counts no more. The same van twice is one. The seventh
starts the round, him in it; the other six get drivers. Nothing on the page shows the count, and
it is the session's only (not saved).

The round: the line-up round the tyre oval (the PA's welcome and rules), a count of three, the
green flag, then the last van moving wins. A van is out when wrecked (its health gone) or stood
still (under 1 m/s) for 8 s (none in the first 2 s); he is also out if he gets out. If time runs
out (120 s, or 20 s after he is out) with more than one still going, the judges give it to the
best kept. The card, the chequered flag, and normal play: the drivers climb out, he is put out of his
van, the crowd goes, and every van of the field is a burnt-out shell where it stopped
(`Sim::burn_out`: the cold wreck a burnt-out car at the kerb is, blackened, no glass, down on its
rims, its numbers and dents charred; no banger's rules; nobody can get in; nothing paid for and
nothing the police mind). They stand until the next round starts, which clears them first; the
town lets go of them only when it lets go of The Green's tiles (he has gone far off), and they are
not saved. The tyres and bales come down once he is 220 m away. Police are stood down while it
runs.

## Commands

| Command | Meaning |
| --- | --- |
| `derby vans <n>` | `n` vans (0 to 6) stood on The Green in a row as if he had brought them, and counted (any counted before forgotten) |
| `derby van [dist]` | a van stood `dist` m (8) east of the green's edge, facing it, him by its door: `tap f`, `hold w 2.5` drives it on |
| `derby fire` | the round now: the counted vans and as many more as it needs, him put in the seventh |
| `derby off` | the round stopped now (drivers out, him out, the vans left burnt out) |
| `derby wreck` | him stood by the driver's door of one of the last round's wrecks (to try F) |
| `derby auto on\|off` | his van drives itself as the drivers do (for watching a round through; off gives him the pedals back) |

## Snapshot fields

| Field | Meaning |
| --- | --- |
| `derby` | `idle`, `lineup`, `count`, `run`, `finish` |
| `derby_vans` | vans counted on The Green now (0 while a round is on) |
| `derby_left` | vans still in |
| `derby_hp` | his van's health, 0 to 1 |
| `derby_out` | why he is out: `wrecked`, `stalled`, `left`, or empty |
| `derby_won` | the last round's result: `him`, `other`, `none`, `off` (stopped), or empty |
| `derby_played` | rounds started this session |
| `derby_bits` | bumpers, panels and hubcaps knocked off and lying in the arena |
| `derby_wrecks` | the last round's burnt-out vans still standing (0 while a round is on) |
| `derby_bangers` | vehicles in the town with a banger's rules (`Car::stripped`): 7 while a round is on, 0 otherwise |

The page's panel `derby` (only while a round is on): `on ph count card sub flag left field num hp in`.

Unit tests: `cargo test -p chore_core --release --lib derby` (the trigger's rules, normal driving
and crashes pinned against `main`, a banger's ends, a full round to a finish, the wrecks it leaves and the next round clearing them).
