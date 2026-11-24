# The story

The story director (`core/src/story/director.rs`, `docs/STORY_PIPELINE.md`) and the figures the harness makes act (`core/src/gesture.rs`). Part of the harness's reference: `harness/README.md`.

## Commands

| Command | Meaning |
| --- | --- |
| `act <who> <what> ...` | make a figure perform, for close-ups (`core/src/gesture.rs`, `Puppets`). `who`: `player`, `ped` (the townsperson nearest the player, who then stands still), `all` (everyone made to act so far), `off` (let them all go). `what`: `face <expression>`, `gesture <g>` (again from its start), `hand <pose> [left\|right]`, `pose <pose>`, `look player\|cam\|ped\|left\|right\|up\|down\|ahead\|off`, `say "<text>" [secs]` (the mouth to the line's rhythm), `open <0-1>` / `shut` (the mouth), `eyes shut\|open`, `cam <deg> <dist> [height] [x z]` (a camera on them: 0 in front, 90 their left; height above their feet, 1.62 the eyes; `x z` moves what it looks at off their middle, x to their left and z ahead, for a hand; `cam off`). Names as in `docs/STORY_PIPELINE.md`, "Performance" |
| `story start\|reset\|stop\|skip\|seek <s>\|play\|next\|choose <n>\|goto\|mount <vehicle>\|flag <f> [0]\|learn <word>\|book on\|off` | the story director (`docs/STORY_PIPELINE.md`, "Harness"): jump to a scene, skip a stage, hold a cut scene at a time, answer, go where the stage wants |

## Snapshot fields

The story (`core/src/story/director.rs`): `story_scene story_stage story_stage_id story_n story_mode
story_cut story_shot story_line story_text story_flags story_known story_words story_done
story_control story_errors` (see `docs/STORY_PIPELINE.md`). Scenarios `story-<scene>` are made by
the story pipeline (`node harness/story.mjs`); edit the scene file, not the scenario.

`node cutscenes.mjs [scene...]` films those scenarios as videos for voice auditions (cut scenes and
conversations at real speed, the rest fast-forwarded, subtitles burned in, recorded takes on the
sound track) and writes `out/cutscenes/index.html` with every line under its video; `--page`
only rebuilds the page. Run it on the build machine: `CAG_SLOT=cutscenes harness/remote.sh sh
'cd harness && node cutscenes.mjs'`, then fetch `harness/out/cutscenes/`.
