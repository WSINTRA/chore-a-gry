# The run record

`core/src/record.rs`: what the player did with Ladjo's summer (people hurt and killed and by
what, police chases, arrests, cars wrecked, honest jobs and horse jobs done, stop-and-searches, things taken off the building site,
and from the story the fight on The Green, the fair, Mallone's van and the viaduct), saved with
the game, and the Skelby Gazette's front pages made from it for 12-the-papers (`gazette <n>`,
`answer <n>` in a cut: `docs/story/narrators.md`). Part of the harness's reference:
`harness/README.md`. Scenarios: `gazette-peaceful`, `gazette-chaotic`.

## Commands

| Command | Meaning |
| --- | --- |
| `record reset` / `record demo peaceful\|mixed\|chaotic` / `record set <key> <n>` | the run record (`core/src/record.rs`): forget it, put a whole run in its place (the story played through and the summer spent in honest work, a few chases and a wrecked car, or chases, arrests and people hurt and killed at the wheel), or set one field by its save key (`h0`-`h3` hurt and `k0`-`k3` killed by fists, motor, gun, blast; `pc` police among them, `ch` chases, `th` top heat, `ar` arrests, `wr` wrecks, `cw` police cars wrecked, `jb` jobs, `hs` horse jobs, `se` searches, `nk` things taken off the building site, `gf` the Green, `fw` the fair won, `fl` fair fights lost, `vn` the van, `vd` the viaduct) |

## Snapshot fields

The run record (`record::Record`, `core/src/record.rs`): `record` (the record as saved, `key:n`
joined by commas, the zeros left out), `gazette_n` (how many front pages the Gazette makes of it,
4-6), `gazette_pages` (their headlines, joined by ` / `), `gazette_answers` (the key of Abraham's
answer to each, space-separated).
