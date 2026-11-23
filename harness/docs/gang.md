# Mallone

`core/src/gang.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `gang threat <0-5>` / `gang known all\|<turf>` / `gang goto <beckfoot\|docks\|howe\|carr\|skip\|club>` / `gang chase <cars>` / `gang lookout` / `gang off` | Mallone's organisation (`core/src/gang.rs`): set the threat (on his ground it is his turf's), show his ground on the map, stand on a turf or in front of a front, send his motors after the player wherever he is, put a lookout 14 m in front of the player, call it all off |

## Snapshot fields

Mallone (`Sim::gang_snapshot`, `core/src/gang.rs`): `gang_threat` (0-5, its own, not police heat)
and `gang_threat_f`, `gang_turf` (whose ground he is on: `beckfoot docks howe carr`), `gang_known`,
`gang_cars gang_car_dist gang_lads gang_lookouts gang_seen` (a lookout has him and is on the phone),
`gang_backing` (they are letting him go), `gang_calls`, `gang_last`, `gang_front` (the front he is at).
