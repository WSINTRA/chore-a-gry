# The docks and the warehouse

`core/src/docks.rs`, `core/src/stealth.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `stealth captive` / `stealth patrols` / `stealth off` | the warehouse (`core/src/stealth.rs`): the captivity start (in the store room with nothing, the door locked, four guards on their rounds, the dogs penned, the van at the bays) / the guards and dogs without the captivity / take them away and forget it all |
| `stealth at <lx> <lz> [heading]` / `stealth cam <lx> <ly> <lz> <tx> <ty> <tz>` | stand him (the follow camera behind him, so W walks along the heading), or fix a camera, at a point of the warehouse's own frame (metres from the middle of its floor, x east, z south towards the quay; heights above the ground; `photo off` to stop). The plan is `core/src/docks.rs` (`NODES` are the guards' path points, `ROUNDS` their rounds, `SPOTS` what F does) |
| `stealth guard <lx> <lz> <heading> [round]` | one more guard at a point of that frame: standing at it facing `heading`, or walking round `0`-`3` (`docks::ROUNDS`: the floor, the back and store door, the quay, the gate and north yard) |
| `stealth give <item> [delay]` | what Sophi leaves him, `delay` seconds from now: `key` (the default: 1.2 s at the door, silent), `knife` (3 s, a little noise), `word` (2.2 s), or any other name (2 s); F at the store room's door with it opens it (`stealth::ITEMS`) |
| `stealth noise <kind> [lx lz]` / `stealth throw` / `stealth dogs` / `stealth fire` / `stealth drop` / `stealth lighter` / `stealth lights on\|off` / `stealth crouch on\|off` / `stealth unlock\|lock` / `stealth alert` | a noise (`step run land throw break fight gun dogs fire engine door`) where he is or at a point / throw a bolt as T does / let the dogs out / the heap at the back alight / the pallet pulled off the rack / the lighter from the office desk / the floor's strip lights / crouch / the store room's door / every guard on to him |

## Snapshot fields

Stealth (`Sim::stealth_snapshot`, `core/src/stealth.rs`): `stealth` (guards or the captivity are
on), `guards` (standing), `guard_states` and `guard_sus` (each guard's state, `patrol suspicious
investigating alert searching fighting down`, and his meter 0..1, comma separated), `g0_state ..
g3_state`, `g0_sus`, `g0_dist` (metres to him), `g0_lx g0_lz` (where he is in the warehouse's
frame), `g0_cause` (what he last saw or heard: `saw`, a noise's name), `detect` (the highest meter),
`seen_by` (guards seeing him now), `alerted`, `suspicious` (how many), `light` (the light on him,
0..1: `docks::light_at`), `crouch`, `swim`, `swum`, `room` (`floor store office`, `""` outside),
`indoor` (0..1), `door_locked`, `door_open` (0..1), `item` (what he has to open it with), `lighter`,
`lights_off`, `fires`, `dogs_free`, `dogs_on` (dogs on to him), `noise` (the last noise) and
`heard_by` (guards that heard it), `alarm`, `caught` (fights the guards started), `recaught`
(beaten and put back), `escape` (`vehicle`, `water`, `""`).
