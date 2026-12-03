# Jobs and progression

`core/src/jobs.rs`. Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `job start <kind> [seed]` | start a job from where the player stands, whatever their name is worth. Kinds: `chippy scrap lift hay tarmac boot moor fetch gry stall match fair labour` (the last four are tied to places: market day on Skelby Market Place, a match-day fare to Beck Lane, a cob driven from Cob Close to the Fair Field, and a day's labouring on the building site, `core/src/jobs/labour.rs`: on one of the site's dumpers (the one he is on, the nearest standing free, or one stood on the road for him), blocks loaded on Meadow Way by the compound and run to three plots in any order against the clock; a knock shakes the `Load`, the skip tipped with the load aboard loses the job, and if the dumper is wrecked with the load on the plots left are reached on foot. It is the one job on the board at the site office, `job board duck pond`; scenario `job-labour`). The seed picks the destinations |
| `job goto` | put the player (and the vehicle they are in) on the nearest target still to do; beside it when the target is a vehicle to get into or a spot to walk to |
| `job cancel` | drop the current job |
| `job board [camp\|<name>]` | stand at the nearest work board, the wagon's, or the board of a named place (`job board drovers`) |
| `job approach [m]` | put the vehicle the player is in on the road `m` metres (130) short of the nearest target, in the lane that leads to it |
| `job timer <s>` | set the current job's clock |
| `rep <n>` | set the player's name (reputation points) |
| `own van\|jeep\|springs\|tune\|feed\|harness\|wheel\|paint\|cob` | give a vehicle or an upgrade, or a thing from the wagon's yard (`kit`) |
| `progress save\|reset` | write progress to localStorage now / wipe it |

## Snapshot fields

Jobs and progression (`Jobs::jobs_snapshot`, `core/src/jobs.rs`): `rep tier jobs_done owned upgrades`
(`owned` is a bit mask: 1 hot hatch, 2 van, 4 4x4; `upgrades`: 1 springs, 2 tune), `kit` (what he
has bought at the wagon's yard, G7, a bit mask: 1 feed, 2 harness, 4 trap wheel, 8 paint and
brass for the varder, 16 a second cob; the yard sells no motors), `at_board` and
`offers` (the list at the board the player stands at, e.g. `hay,scrap,moor*`; `*` = locked),
`job_last` (`done:scrap`, `failed:lift`, `cancelled:hay`) and `job_last_pay`. While a job is on:
`job` (its kind, `""` when none), `job_stage` / `job_stages`, `job_text`, `job_tx job_tz job_dist`
(nearest target still to do), `job_left` (targets left in the stage), `job_timer` (-1 = no clock),
`job_cond` (load / patience / stock / bodywork, -1 = none), `job_items`, `job_blocked` (police about:
cannot hand over), `job_lent` (van on hire), `job_in_car` (sat in the job's vehicle), `job_place`.

The boards' regulars (G8, `jobs::REGULARS`): the wagon's work is Maureen's, the town's boards are
Auld Tommy's, Mrs Akhtar's and Geordie Bill's (by board); the board's title names them, their jobs
carry their name, and each greets him once a day as he steps up (`story_bark`, the `barks` scene
`story/scenes/days-neighbours.txt`).

`cargo test -p chore_core --release jobs_overview -- --ignored --nocapture` prints the boards near home
and what each kind of job from the wagon looks like (targets, distance, clock, pay). `tp` now also
takes the player out of a vehicle properly; use `cartp` to move the vehicle with them.
