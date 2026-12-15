# Backlog

Each task: what is wrong, the evidence (scenario and shot), and how to tell it is fixed. Run the
scenario before and after. Keep the list ordered by how much the fix improves what the player sees.
Mark finished tasks `[x]` with one line on what changed; add new findings at the bottom of a section.

One file per area in this folder, in the order of the old single list. Add a task to its
area's file; a new area gets a file of its own and a line here. An area that many agents work
on at once is a folder with a file per sub-area and a README listing them (`visual/`,
`playthrough/`, `performance/`, `building-site/`): there, **append a new task as a new file**
(or a new batch of them as one), with a line in the folder's README, so that parallel work
does not meet in one file; tick a task and write what was done in the file it is in. Task ids
(V1, P31, PF7, ...) never change when a file is split or a task moves.

| File | Area |
| --- | --- |
| [webgpu.md](webgpu.md) | WebGPU |
| [gpu.md](gpu.md) | GPU headroom: the WebGPU frame budget, quick wins to long-term bets (`harness/gpu/`, report in `harness/out/gpu/report.html`) |
| [performance/](performance/README.md) | Performance: stutter at speed (the far map and tiles built on the main thread), the frame budget, memory, load and the build loop; the report and tasks PF1–PF19, a file per group (`harness/gpu/drive.mjs`) |
| [player.md](player.md) | Player character |
| [characters.md](characters.md) | Other characters |
| [vehicles.md](vehicles.md) | Vehicles |
| [town.md](town.md) | Town |
| [harness.md](harness.md) | Harness |
| [terrain.md](terrain.md) | Terrain and countryside |
| [blender.md](blender.md) | Blender-built assets |
| [horses.md](horses.md) | Horses and traps |
| [horsemanship.md](horsemanship.md) | Horsemanship: trotting matches on the lanes, dealing at the fair, keeping the cob; questions for the author first, then tasks H6–H18 (nothing built yet) |
| [gameplay.md](gameplay.md) | Gameplay |
| [map.md](map.md) | The map |
| [story.md](story.md) | Story |
| [visual/](visual/README.md) | Visual bugs found by the map patrol (`patrol.mjs`): a file per batch and sub-area |
| [playthrough/](playthrough/README.md) | Bugs found by playing the story through (`playthrough.mjs`): a file per section |
| [mouth.md](mouth.md) | Lip sync: mouths when they speak (`mouth.mjs`, scenario `lips`) |
| [roseberry.md](roseberry.md) | Roseberry Topping: the replica hill on the west fields (research in `docs/ROSEBERRY.md`, scenario `topping`) |
| [native.md](native.md) | A stand-alone native build (macOS first) beside the web build: measure first, then the host trait, threads, a shared Rust shell, packaging (research in `docs/NATIVE.md`, tasks N1–N16) |
| [telemetry.md](telemetry.md) | The anonymous stats (`docs/TELEMETRY_PLAN.md`): the page's sender, the integration test against sentinalysis, what is left before `STATS` goes on (scenarios `telemetry`, `telemetry-down`, `telemetry-live`) |
| [beta.md](beta.md) | The first public beta: the checklist (B1–B16), browser support, the licence audit, the known issues for testers (`harness/browsers.mjs`) |
| [building-site/](building-site/README.md) | The building site: a fictional volume builder's new estate on Whinney Ings, east of Garth Road (research, plan, tasks NB1–NB13 a file per lane, scenario `newbuild`; scenery and ambient life only, no theft, no suspicion, no story: the author, 2026-11-30) |
| [eggs.md](eggs.md) | The eggs: the mushroom and the clock trees, the bag of dust and the Genie, the man by the yard (scenario `eggs`) |
| [animation.md](animation.md) | Animation: how the characters move, by measure (`anim-quality.mjs`, `harness/docs/animq.md`): the root and the camera, the gait, feet planted, transitions, actions; tasks AN1–AN18 (report in `docs/animation/report.html`) |
| [anim-audit.md](anim-audit.md) | The animation audit's findings (`harness/remote.sh anim`, `harness/docs/anim.md`): one task a group of the report's recommendations, by priority; AQ0 the audit's own housekeeping, AQ1–AQ105 (2026-12-14, b004ad35) |
| [fight.md](fight.md) | Fights: the fair fight and fighting in general, from research into boxing games (fist on target, footwork, input buffer, opponents that react, hit pause, ring camera); tasks F1–F18 (report in `docs/fight/report.html`) |
| [moor-ride.md](moor-ride.md) | The ride to the camp: the moor road's bugs, the cob's longer canter (rule `wind`), "ride on", the wayside scenery and the speed humps (scenarios `moor-ride`, `ride-on`, `humps`) |
| [visual/country-lanes.md](visual/country-lanes.md) | Country lanes: the moor roads and the lanes outside the town, their walls, hedge banks, verges and gates (research in `docs/lanes/report.html`; scenario `country-lanes`) |
| [visual/town-hall.md](visual/town-hall.md) | Skelby Town Hall: a Gothic town hall inspired by Middlesbrough's, at the head of Bank Top (research and siting in `docs/townhall/report.html`, the model brief in `docs/townhall/MODEL_BRIEF.md`; tasks TH1–TH7, nothing built yet) |
| [first-ten.md](first-ten.md) | The first ten minutes: onboarding, controls when first needed, the first goal, saves and the fail state (the audit of 01 and 02 as a new player meets them, questions for the author, tasks FT1–FT10) |
