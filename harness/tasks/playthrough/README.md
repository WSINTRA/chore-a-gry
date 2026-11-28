# Playthrough (bugs found by playing the story through)

Found by `node playthrough.mjs` (`harness/docs/playthrough.md`): every story scene played at real
speed (walked, driven, ridden over the road network; fights, choices and cut scenes as they play),
filmed and logged, the log checked and the frames looked at. Batch `gpu-1` (WebGPU, every scene
one by one, and `continuous`: 01 straight on into the next scenes; `continuous-try1` is an
earlier continuous run that stopped in 04) and `gl-1` (WebGL: 01, 02, 08), on main as of
2026-11-24 (before the parked-cars and road fixes). P64 and on are from batch `gpu-2026-11-27`
(main `0cf9068`, every scene and `continuous` 01 to 12 with the days, `--clock --perf`: the time
of day running as in play and the frame-time overlay's hitches logged) and
`gpu-2026-11-27-days` (04 to 06 with the days again, after the tool's fixes). Paths are under
`harness/out/playthrough/<batch>/<run>/` (not in the repository; re-run to get them):
`video-small.mp4` at the time given (m:ss), `frames/tNNNNN.jpg` (that second), `ev/eNNNNNN.jpg`
(a line or cut shot, tenths of a second). `report.html` in the batch has every finding with a
thumbnail and jump-to links; `findings.json` lists them.

Repro: `node playthrough.mjs --scene <scene> --batch <name>` plays the scene again the same way
(the run opens on the same seed); `--continuous --scene <from> --until <to>` for a hand-over.
Each task says when it is fixed; after a fix, re-run the scene and check the finding is gone
from `report.html` and from the frames.

One file per section, so that fixes to different things do not edit the same file. Find a task
by its id: `grep -rn "\*\*P31 " harness/tasks/playthrough/`. A new task takes the next free
number (`grep -rhoE "\*\*P[0-9]+" harness/tasks/playthrough/ | sort -V | tail -1`) and goes at the
bottom of its section's file; a new section gets a file of its own and a line here.

| File | Section |
| --- | --- |
| [scenes.md](scenes.md) | Scenes that cannot be finished or break as played |
| [popping.md](popping.md) | Things vanishing, popping and jumping in view |
| [staging.md](staging.md) | Cut scenes and conversations badly staged |
| [story-things.md](story-things.md) | The story's things missing |
| [town.md](town.md) | The town as he walks it |
| [light.md](light.md) | Light, materials and the WebGL client |
| [hud-sound.md](hud-sound.md) | HUD and sound |
| [road-back.md](road-back.md) | The road back, the viaduct and home (11, 12) |
| [polish.md](polish.md) | Polish pass (batch `polish`, 2026-11-25) |
| [hand-overs.md](hand-overs.md) | Hand-overs (only seen in `--continuous`) |
| [days-ptE.md](days-ptE.md) | Continuous run with the days played (batch `ptE`, 2026-11-26) |
| [tool-limits.md](tool-limits.md) | Notes on the tool's own limits (not game bugs) |
