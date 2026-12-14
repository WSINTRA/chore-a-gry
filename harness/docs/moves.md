# The moveset on foot

`core/src/sim/moves.rs`, posed by `core/src/render/moves.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `goto wall [height] [back]` | stand `back` m (3.4) out from the face of the nearest wall (within 150 m) about `height` m high (0.95: a garden wall; 1.35 a hedge), square to it with open ground between, the follow camera behind him so that W walks at it (scenario `moves`; walls move when the town is re-laid, so find them this way) |
| `goto open [r]` | the nearest flat open ground with nothing solid and no vehicle within `r` m (8) |
| `goto alongside [out]` | stand `out` m (1.2) from the face of the nearest building's wall (within 200 m) that has a clear run of 14 m beside it, near one end of it and facing along it, the follow camera behind him (the movement-quality harness's `wall-run`) |
| `goto slope [fall]` | stand at the top of the nearest open slope (within 300 m) that falls `fall` m (2.5) evenly over 16 m, facing down it, the follow camera behind him (`slope-run`) |
| `rush <dist> <speed>` | a driverless hatchback `dist` m in front of the player coming straight at him at `speed` m/s, a touch of throttle on (for dodging it; scenario `moves`) |
| `way <x0> <z0> <x1> <z1> [r]` | the way from one point to the other for something `r` m wide (0.45; 1.0 for a horse and trap) round what is solid: hedges, fences, walls, racking, benches, through a field's gate or a doorway (`core/src/sim/way.rs`, `Sim::clear_way`; within 60 m of the straight line, on ground that is built); the answer is the snapshot's `way` (the playthrough's driver asks it off the road graph and when it is stuck) |

## Snapshot fields

The moveset on foot (`core/src/sim/moves.rs`, posed by `core/src/render/moves.rs`; scenario
`moves`): `move` (`ground crouch air land roll rollout climb`; `climb`: the half second getting up onto a wall or a car he jumped at, `on` changing at its end; `""` in a vehicle, getting in, or a
ragdoll), `stamina` (0..1, breath for sprinting) and `blown` (ran it out: a slower sprint until a
third is back), `air_h` (feet above the ground under him), `jump_peak` (the last jump's highest
point above where he took off), `land` (how the last landing went: `land rollout fall`), `on`
(`ground built vehicle`: what he stands on), `dodge` (in the part of a roll that shots tend to
miss), `roll_dist` (metres the last roll covered), `roll_side` (`left right forward`), `fov` (the
follow camera's field of view as a multiple of the usual), `ahead` (metres to the nearest solid
thing or vehicle straight in front of him at knee height, 10 if nothing is that close: `until ahead
< 1.0` jumps at a wall or a car wherever it is), `way` (the last `way` asked for: its points, `x,z;x,z;...`, the first and last the two asked; `none` when there is none; `""` before any). Keys: Shift sprint (8.6 m/s for 5.5 s of
breath, back in 3.2 s; walking pace is 4.2), Space jump (2.2 m standing, 2.9 m from a sprint; onto
a wall, a shed or a car he jumps at, and along it; a drop of 7.5 m or more still ends in the
ragdoll), Z rolls: left with A held, right with D, forward otherwise (or a double tap of A or D; 3.4 m in 0.62 s, a fifth
of the usual chance of being shot for the first 0.45 s). Left and right are the camera's.
