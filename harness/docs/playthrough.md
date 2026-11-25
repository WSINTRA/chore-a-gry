# Playthrough: every story scene played, filmed and checked

`harness/playthrough.mjs` plays each story scene the way a player would, at real speed, films it
as an MP4 with the game's own subtitles and the recorded voice takes and score, logs the game
every few frames, finds bugs in the log, and writes an HTML report with the videos, a timeline
of each run and the findings, each tied to a time in the video and a frame. The findings become
tasks in `harness/tasks/playthrough.md`.

    cd harness
    node playthrough.mjs --batch gpu-1                       # every scene, a fresh page each -> out/playthrough/gpu-1/
    node playthrough.mjs --scene 01,02,08 --client webgl --batch gl-1
    node playthrough.mjs --continuous --batch gpu-1          # 01 straight into 02, 03 ... as far as it goes -> gpu-1/continuous/
    node playthrough.mjs --continuous --scene 05 --until 08  # a stretch of the story
    node playthrough.mjs --analyse gpu-1                     # re-run the checks on the logs, rebuild the report
    node playthrough.mjs --report gpu-1                      # rebuild report.html (after editing visual.json)
    node playthrough.mjs --sheets gpu-1                      # redo frames and contact sheets from the videos

On the build machine (build first; the whole batch on WebGPU takes about two hours, the
continuous run about as long again):

    CAG_SLOT=playthrough harness/remote.sh build --client all
    CAG_SLOT=playthrough harness/remote.sh sh 'cd harness && node playthrough.mjs --batch gpu-1'
    CAG_SLOT=playthrough harness/remote.sh sh 'cd harness && node playthrough.mjs --continuous --batch gpu-1'
    rsync -az -e "ssh -p 2323 -o BatchMode=yes" --exclude video.mp4 --exclude .work \
      ws@192.168.1.120:eggbox/cag-work/playthrough/harness/out/playthrough/ harness/out/playthrough/

(`--exclude video.mp4` keeps the full-size videos on the build machine; the report falls back to
`video-small.mp4`, 854x480, which is what is worth keeping.)

## How it plays

The script of each scene is its generated scenario, `scenarios/story-<scene>.hw`, re-played
through `window.hwTest` as `hw.mjs` plays it, with these changes:

- Cut scenes and conversations play out: no `story seek`, `story play`, `story next` or Space.
  A choice stays on screen for 3 s before the scenario's option is taken.
- Every `story goto` and `job goto` (the scenario's jump to where the stage wants him) becomes a
  journey: a route over the town's road network (the page's map data, `town/graph.rs`
  `map_json`, edges joined at their ends), on the pavement on foot and on the left in a vehicle,
  steered with W/A/S/D, Shift and the mouse in real time. On foot the mouse turns the follow
  camera toward the next point of the route; at the wheel or the reins A/D steer (which way is
  tried once the vehicle is rolling) and the speed is kept to what the turns ahead allow. The
  stretches off the road graph (from where he stands to the road, out of a field, from the road
  to a mark behind racking) follow the game's way round what is solid (`way`,
  `core/src/sim/way.rs`: through a field's gate or a doorway, round a bench). When it is blocked
  it jumps, sidesteps or reverses and asks the game for a way round to a point further on
  (`ap_way`); when that fails, or it takes too long, or he stands
  on the target and the stage does not finish, it falls back to the scenario's jump and logs why
  (`travel_fallback`). As a player would, it gets down from a vehicle when a stage will not finish
  with him on it (`dismount`), mounts the scene's vehicle again for a `ride` stage, takes a car
  (`spawn hatch; mount`, as the scenarios do) for a `chase` or `drive` stage with none
  (`remount`), and goes after the new target when a stage's job fails and is set up again
  (`stage_retry`).
- A `passenger` stage is ridden to the end at real speed (the scenario jumps).
- `expect` and `until` that fail are logged and the run goes on; `until` waits up to four times
  as long (cut scenes up to 900 s).
- Kept as the scenarios have them: `box auto on` for fights, `story mount <vehicle>` onto a
  scene vehicle, `spawn hatch; mount` for the chases.

`--continuous` plays from the first scene asked for and lets each next scene begin by itself
when the last is done, with Ladjo where it left him; if it does not begin within 30 s the run
jumps with `story start` and the report says so. `--no-travel` keeps the scenarios' jumps (to
compare).

## Output (`out/playthrough/<batch>/`)

Per run (`<scene>/`, or `continuous/`):

- `video.mp4`: H.264, 1280x720, 30 fps, on the game clock (real speed whatever the frame rate
  was while filming), the HUD and subtitles as the page drew them; sound: the voice takes and the
  score as the page was told to play them (the synthesised engine and effects are not captured).
  `video-small.mp4`: the same at 854x480.
- `log.jsonl`: one JSON object a line. `{"k":"s"}` is the snapshot every `--every` frames (3):
  `vt` (seconds into the video), `c` (the game clock), `w` (wall time), position, speed, the
  vehicle, health, heat, cops, counts (`cars humans humans_in_walls props cells nodes`), `fps`,
  the camera, `story_*`, `job*`, `box_*`, `parked*` when there are such fields, the radio, `sub`
  (a line showing), `ap` (the driver: `go arrived stuck`) and `keys` held. `{"k":"e"}` is an
  event: `sub` (a line: who, text), `obj` (the objective), `choices`, `title`, `letterbox`,
  `fade`, `toast`, `big`, `voice` (a take), `music` (a cue, `""` to stop), `sfx`, `overlap` (the
  subtitle box over a HUD element), `field` (`story_flags` and the other long fields when they
  change), `console.error`, `console.warn`, `pageerror`, `http` (a 404 or a failed request),
  `cmd`, `stage_step`, `travel_start`, `dismount`, `remount`, `stage_retry` / `travel_end` / `travel_fallback`, `ap_stuck`, `ap_cal`,
  `ap_way` (a way round asked for: why, found), `timeout`, `check`, `scene`, `followed_on`, `continuity_jump`.
- `frames/tNNNNN.jpg`: a frame a second (640 wide; `t00042.jpg` is 0:42).
- `ev/eNNNNNN.jpg`: a full-size frame just after every line and every cut-scene shot begins
  (tenths of a second).
- `sheets/play-NNN.jpg` (a frame every 2 s, a minute a sheet, captioned with the time, stage,
  mode, shot, speed, place and line) and `sheets/lines-NNN.jpg` (the line and shot frames, 12 a
  sheet, with the line): look at these first.
- `meta.json` (times, sizes, chapters, the run's notes) and `findings.json`.

Per batch: `report.html`, `findings.json` (every finding, with counts), `tasks-draft.md` (the
high and medium findings worded as tasks) and `visual.json` (written by whoever looks at the
frames; merged into the report as findings marked *seen*):

```json
{ "findings": [ { "dir": "02-the-green", "vt": 84.0, "severity": "med", "category": "staging",
  "title": "Maureen talks with her back to him", "detail": "...", "frame": "ev/e000846.jpg",
  "stage": "neighbour", "code": "story/scenes/02-the-green.txt", "task": "P4" } ] }
```

## The checks (`--analyse`)

| Category | Finds |
| --- | --- |
| `timeout`, `check` | an `until` that ran out, a failed `expect` (the scene not finished is high) |
| `story_errors` | the director's error count rising |
| `console`, `http` | console errors and warnings, page errors, 404s and failed requests (grouped by message) |
| `travel` | a journey that could not get there (blocked, too long) or arrived without the stage finishing |
| `stuck` | not moving for 45 s while a stage waits; a stage that took over 5 minutes; a scene that did not follow on |
| `fps` | the frame rate under 60% of the run's median (and under 40) for 2 s, with where and what was on screen |
| `teleport`, `camera` | the player or the camera jumping further in one log step than he can move, with no command, cut, stage change, fade or getting in or out to explain it |
| `popin` | the horses or traps count changing at once with one within 60 m; four people or cars or six props at once with no cells loading |
| `walls` | `humans_in_walls` above 0 |
| `geometry` | in the air over 2.5 s, on the floor over 6 s outside a fight, in the water |
| `car` | on its side or roof, in the water, not moving with the throttle on |
| `joblost` | a job failing (twice or more is the old JOB LOST loop), a big WASTED/BUSTED message |
| `objective` | the distance to the target not going down for 60 s of travel; the objective text changing 6 times in 10 s |
| `overlap` | the subtitle box over a visible HUD element |
| `music` | a cue still playing 15 s after control came back (the score is for staged moments only) |
| `voice` | a take cut off by the next; more than 3 s of silence between lines of one conversation or cut |
| `police` | heat 2 or more for 3 s |

Repeats of the same finding (same category and subject) are grouped, with every time listed.

## Looking at the frames

The checks cannot see. After a batch, look at `sheets/lines-*.jpg` and `sheets/play-*.jpg` of
every run, then the single frames and the video at anything odd: z-fighting, floating or buried
things, see-through parts, missing textures; the cast facing away, people inside each other, the
camera inside a wall or a car, a subtitle naming someone who is not on screen; the time of day,
weather or place wrong for the scene; anything against `docs/STORY.md`. Write each one into
`visual.json` with its run, time and frame, run `--report`, and turn the batch into tasks.

## Known limits

- The driver follows the road graph's centre lines (offset to a pavement or lane by the road's
  class); off them, and when it is blocked, it follows the game's way round what is solid
  (`way`), which knows walls, hedges, fences and props with colliders but not moving traffic;
  a journey still blocked is logged and jumped, not counted as a game bug unless the frames show
  one.
- Box fights are fought by `box auto on`, scene vehicles are mounted with `story mount` and the
  chases start in a spawned hatch, as in the scenarios.
- Frame rates are measured while filming, so they are lower than in play; the `fps` check is
  relative to the run's median for that reason.
- The sound track is rebuilt from what the page was asked to play; the car radio and the
  synthesised effects are not on it.

## Commands

None of its own: the scenes' scenarios (`story`, `job`, `box`, `spawn`, `mount` ...) and the keys
and mouse of `window.hwTest`.

## Snapshot fields

None of its own. It logs the snapshot (see the other files here) every few frames.
