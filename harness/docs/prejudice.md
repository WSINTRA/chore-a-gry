# Prejudice

`core/src/prejudice.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `prej search` / `prej shop <name>` / `prej board [n]` / `prej mayhem <n>` / `prej estate <n>` / `prej flag released\|fought\|fair 0\|1` | prejudice (`core/src/prejudice.rs`): a stop and search now, stand a few steps from a shop's door, stand in front of a Gazette billboard, set the ordinary people he has hurt, his standing with the estate, what the Gazette knows |

## Snapshot fields

Prejudice (`Sim::prej_snapshot`, `core/src/prejudice.rs`): `search` (`approach search leave`),
`searches search_found heat_points heat_bias`, `shop shop_mode shop_standing shop_served
shop_refused`, `mayhem`, `gazette` (the headline on the billboards), `has_gun`.
