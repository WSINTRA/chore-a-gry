# Visual bugs (patrol)

Visual bugs found by the map patrol (`node patrol.mjs`, `harness/docs/patrol.md`) and the close-in
scenarios, one file per batch and sub-area so that agents working on different things do not
edit the same file. Each high and medium task has a scenario that re-shoots just that spot:
`node hw.mjs run patrol-<name> --client webgpu`.

Find a task by its id: `grep -rn "\*\*V36 " harness/tasks/visual/`. A new task takes the next
free number (`grep -rhoE "\*\*V[0-9]+" harness/tasks/visual/ | sort -V | tail -1`) and goes at the
bottom of the file for its sub-area; a new batch gets files of its own and lines here.

| File | What |
| --- | --- |
| [patrol-gpu1.md](patrol-gpu1.md) | the first patrol, batches `gpu-1` and `gl-1` |
| [after-gpu1.md](after-gpu1.md) | found after the first patrol (the author, the scenarios) |
| [sweep1-roads.md](sweep1-roads.md) | sweep 1: roads, rail and street furniture |
| [sweep1-buildings.md](sweep1-buildings.md) | sweep 1: buildings and places |
| [sweep1-ground.md](sweep1-ground.md) | sweep 1: ground |
| [sweep1-vehicles-hud.md](sweep1-vehicles-hud.md) | sweep 1: vehicles and HUD |
| [sweep1-characters.md](sweep1-characters.md) | sweep 1: characters and animals |
| [sweep1-polish.md](sweep1-polish.md) | sweep 1: polish |
| [sweep1-harness.md](sweep1-harness.md) | sweep 1: harness |

## Sweep 1 (2026-11-26)

Found by a full WebGPU patrol (batch `sweep1`: 262 locations, 1243 shots, at `175c09a`) and the
close-in scenarios (`landmarks districts shopfronts stadium sitepave supermarket-doors veg night
townsfolk strays parked driving quarry map-aerial docks`; `story-01-out story-04-the-old-man
story-06-market-day story-09-the-exchange story-12-home days`), on the build machine in slot
`patrol`. Shots and the report are in `eggbox/cag-work/patrol/harness/out/patrol/sweep1/` there
(`report.html`, `sheets/`, `evidence/`); the summary is `harness/tasks/sweep1.md`. A patrol
repro: `node patrol.mjs --repro sweep1 <location> <view> > scenarios/patrol-<name>.hw`. Each task
has a size (S/M/L) and a priority (High: every player sees it; Med; Low: polish).
