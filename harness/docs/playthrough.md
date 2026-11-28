# Playthrough: every story scene played, filmed and checked

`harness/playthrough.mjs` plays each story scene the way a player would, at real speed, films it
as an MP4 with the game's own subtitles and the recorded voice takes and score, logs the game
every few frames, finds bugs in the log, and writes an HTML report with the videos, a timeline
of each run and the findings, each tied to a time in the video and a frame. The findings become
tasks in `harness/tasks/playthrough/` (a file per section).

    cd harness
    node playthrough.mjs --batch gpu-1                       # every scene, a fresh page each -> out/playthrough/gpu-1/
    node playthrough.mjs --scene 01,02,08 --batch some
    node playthrough.mjs --continuous --batch gpu-1          # 01 straight into 02, 03 ... as far as it goes -> gpu-1/continuous/
    node playthrough.mjs --continuous --scene 05 --until 08  # a stretch of the story
    node playthrough.mjs --analyse gpu-1                     # re-run the checks on the logs, rebuild the report
    node playthrough.mjs --report gpu-1                      # rebuild report.html (after editing visual.json)
    node playthrough.mjs --sheets gpu-1                      # redo frames and contact sheets from the videos
    node playthrough.mjs --batch gpu-1 --clock --perf        # the time of day running as in play (under the
                                                             # harness it starts stopped); the frame-time overlay
                                                             # counting, hidden: its hitches are `hitch` events in
                                                             # log.jsonl (ms, why), its stats `perf` in meta.json

On the build machine (build first; the whole batch on WebGPU takes about two hours, the
continuous run about as long again):

    CAG_SLOT=playthrough harness/remote.sh build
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
  tried once the vehicle is rolling) and the speed is kept to what the road ahead allows: it
  slows for a bend it could not take (a sharper one sooner) and for every junction it passes
  (the road graph's nodes where three roads meet). A knock at the wheel (the speed gone at
  once, or the car hurt), or a crawl against something for 1.5 s, makes it back up a few
  metres at a crawl and ask the game for a way round (`ap_hit`, `ap_stuck`, `ap_way`); until a
  way comes back (or when there is none) it steers past at a crawl to one side of the route,
  the right first (the overtaking side), then the left. The
  stretches off the road graph (from where he stands to the road, out of a field, from the road
  to a mark behind racking) follow the game's way round what is solid (`way`,
  `core/src/sim/way.rs`: through a field's gate or a doorway, round a bench). When it is blocked
  it jumps, sidesteps or reverses and asks the game for a way round to a point further on
  (`ap_way`); when that fails, or it takes too long, or he stands
  on the target and the stage does not finish, it falls back to the scenario's jump and logs why
  (`travel_fallback`).
- A stage finished on foot (`go`, `fetch`, `deliver`, `talk`) whose target is off the road (a
  door, a garden path, the pavement; further from the nearest drivable road's middle than half
  its width), or with a `talk` next, is not driven up to: in a car it drives to the kerb of that
  road nearest the target (or stops where it is, when the target is within 70 m), gets out
  (`park_walk`) and walks the rest with the game's `way`. A talk is never shot through a car.
- Going down (knocked down, the car burnt out: `dead`) and the fade after it (`down_fade`, the
  story panel's `fade`), a stage set up again behind a fade, or a jump of over 25 m in one
  step: it takes its hands off (no keys, and no command is sent while he is down: a fallback
  or a scenario command waits until he is up), logs `down` and `woke` (where he came to, how
  far from where he went down), reads the stage again and plans the journey from there
  (`travel_replan`), taking a car again if the stage needs one.
- As a player would, it gets down from a vehicle when a stage will not finish
  with him on it (`dismount`), walks to the scene's vehicle and gets up on it (F) for the
  scenario's `story mount` (the stage's job points at the vehicle; `story mount` only if F does
  not take), mounts the scene's vehicle again for a `ride` stage, takes a car
  (`spawn hatch; mount`, as the scenarios do) for a `chase` or `drive` stage with none
  (`remount`), and goes after the new target when a stage's job fails and is set up again
  (`stage_retry`).
- A `passenger` stage is ridden to the end at real speed (the scenario jumps).
- As a sensible player would, it stands for a stop and search (the snapshot's `search` is
  `approach` or `search`: hands off until it is over, `search_stood`; walking on is "failing to
  stop", heat and the police after him), gets out of a car on fire (`car_hp` gone: `ap_bail`,
  `bail`, and on from there on foot) and, in the days before the fair, drives carefully (10 m/s
  at most instead of 12.5: errands about the estate, people on the pavements, and a knock calls
  the police).
- Whatever it does that a player could not, it logs as `tool_fallback` (`what`: `jump`, a
  `story goto`; `mount`, a `story mount`; `spawn`, a car spawned for a drive or chase stage;
  `start`, a `story start` when a scene did not follow on; in the days, `home`, `skip-day`,
  `skip-errand`, `cancel-job` (below); `why`, `cmd`, the stage and `story_n`), so that the checks
  can tell the tool's findings from the game's.
- `expect` and `until` that fail are logged and the run goes on; `until` waits up to four times
  as long (cut scenes up to 900 s). Waiting for a job to be done (`until job_last == done:<job>`)
  with the job still on and its next target away from him, it goes on with the job (a scenario
  has as many `job goto` as its own seed needed: a stall's sales are three to five). A scenario
  step it does not play (`record demo`, the scenario's made-up record) is logged as
  `step_skipped`.
- Kept as the scenarios have them: `box auto on` for fights, `spawn hatch; mount` for the
  chases. `story mount <vehicle>` is a walk to the vehicle and F (above).

`--continuous` plays from the first scene asked for and lets each next scene begin by itself
when the last is done, with Ladjo where it left him; if it does not begin within 30 s the run
jumps with `story start` and the report says so. A scene that does not finish is the game's
finding and the run carries on into the next (started by that fallback); `--stop-on-fail` stops
there instead. `--no-travel` keeps the scenarios' jumps (to
compare). The week before the fair (`core/src/story/director/days.rs`), lived with no scene
playing, is played as chapters of its own where the run covers it: `days-1` after 04 (Monday
evening to Wednesday's lesson, which 05 follows) and `days-2` after 05 (Wednesday night to the
last night, which 06 follows), the parts of `scenarios/days.hw` marked `#@ part 1` and
`#@ part 2`. A part is finished once the scene after it has begun. There, `story want <spot>` and
`story goto` are a walk to an errand's start, the bed or the board (`story_want_x/z`; never driven
up to: from a car it parks at the kerb, or gets out where it is, and walks), the scenario's `tap f`
is the player's F, and its `tp` to his own motor by the estate (for the hay job) is a walk there
and F (a `point` journey; the `tp` if that does not get him in, a tool fallback):
`node playthrough.mjs --continuous --scene 03 --until 06-the-horse-fair --batch days` plays 03 to
06 with the days between.

A part is played a block at a time, the scenario's `# --- ` sections: a night (to the bed at the
back of the varder, F: the next morning), the morning's chores, a day's graft (the hay job off the
wagon's board), an evening with Abraham. Each block's goal is its last `until` (the day after, the
errand done, `job_last == done:hay`, the next scene begun); a wait inside a block that runs out
ends the block there (`days_wait`, not a `timeout` finding). When the goal is not met the block is
diagnosed (`days_diag`) and played again (`days_retry`, up to three tries) after he is on his feet,
out of any vehicle, with no job in the bed's way, and back at the varder (`home`) when he woke far
from it (the General, the station) and the block is there. A block that still fails is given up
(`days_finding`, then a fallback): a night is slept where he stands (`skip-day`, `story sleep`),
an errand or the job is left (`skip-errand`, with `story stop` or `job cancel` if it is still on).
When a part's blocks are done and the scene after it has not begun, he goes to bed (Wednesday's
night brings 05; the last night, 06).

The diagnosis says whose fault it was. The game's: the game's own way round what is solid finds no
way to the target (a path blocked); he stands on the bed's or an errand's mark, on foot, with no job
and no scene on, and F is not offered (a prompt never shown), or the errand is not offered on its
day; he stands on a job's item and it is not picked up; an errand began and did not finish with
none of the tool's troubles; the board's regular never greets him (low). The tool's: he went down on
the way (flogged or nicked), its journey failed with a way to be had, its driver hit things again
and again, it did not reach the mark, or anything it cannot tell.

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
  `cmd`, `stage_step`, `travel_start` (`leg`: `kerb` or `goal`), `dismount`, `remount`, `park_walk`, `stage_retry`, `travel_end`, `travel_replan`,
  `travel_fallback`, `tool_fallback`, `down`, `woke`, `ap_hit`, `ap_stuck`, `ap_cal`,
  `ap_way` (a way round asked for: why, found), `ap_bail` and `bail` (out of a car on fire),
  `search_stood` (stood for a stop and search), `timeout`, `check`, `scene`, `followed_on`,
  `continuity_jump`; the days: `days_block` (a block begun, its try and goal), `days_wait` (a
  wait in it that ran out, with the state then), `days_diag` (why its goal was not met: `source`
  `game` or `tool`, `title`, `detail`), `days_retry`, `days_done`, `days_finding` (a block given up).
- `frames/tNNNNN.jpg`: a frame a second (640 wide; `t00042.jpg` is 0:42).
- `ev/eNNNNNN.jpg`: a full-size frame just after every line and every cut-scene shot begins
  (tenths of a second).
- `sheets/play-NNN.jpg` (a frame every 2 s, a minute a sheet, captioned with the time, stage,
  mode, shot, speed, place and line) and `sheets/lines-NNN.jpg` (the line and shot frames, 12 a
  sheet, with the line): look at these first.
- `meta.json` (times, sizes, chapters, the run's notes, `toolFallbacks` and
  `toolFallbackKinds`, `daysRetries`, `searchesStood`) and `findings.json`
  (each finding has `source`, `game` or `tool`, and for the tool's `sourceWhy`).

Per batch: `report.html`, `findings.json` (every finding; `counts` and `byCategory` are the
game's, `tool` the tool's), `tasks-draft.md` (the game's high and medium findings worded as tasks) and `visual.json` (written by whoever looks at the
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
| `popin` | the game's `pops` rising (med): a car, prop, horse, sheep or stray dog coming, going or jumping in one step within 80 m of the camera and in sight (`core/src/sim/pops.rs`, `pop_last` says which); `people_pops` rising (low), the same for a person; a horse and trap coming or going anywhere in sight (`trap_pops`). (Logs from before `pops`: the horses or traps count changing at once with one within 60 m; four people or cars or six props at once with no cells loading. Those counts are of the whole loaded town and change with every tile made or dropped 240 to 480 m off.) |
| `walls` | `humans_in_walls` above 0 |
| `geometry` | in the air over 2.5 s, on the floor over 6 s outside a fight, in the water |
| `car` | on its side or roof, in the water, not moving with the throttle on |
| `joblost` | a job failing (twice or more is the old JOB LOST loop), a big WASTED/BUSTED message |
| `objective` | the distance to the target not going down for 60 s of travel; the objective text changing 6 times in 10 s |
| `overlap` | the subtitle box over a visible HUD element |
| `music` | a cue still playing 15 s after control came back (the score is for staged moments only) |
| `voice` | a take cut off by the next; more than 3 s of silence between lines of one conversation or cut |
| `police` | heat 2 or more for 3 s |
| `days` | a block of the days before the fair given up after its tries, with the diagnosis's source (above) |
| `tool` | each `tool_fallback` (a journey's jump is the `travel` finding) |

Repeats of the same finding (same category and subject) are grouped, with every time listed.

Each finding is the game's or the tool's (`source`). A `days` finding is what its diagnosis
said. The tool's: every `tool` finding; `travel`
findings (a journey that failed, the driver blocked at one spot: look at the frames, it may be
a game obstacle), except a journey that arrived without the stage finishing and a scene vehicle
missing for a ride, which are the game's; a `teleport`, `camera` or `popin` within 5 s of a
fallback; a `timeout`, `check`, `stuck` or `objective` finding in a stage the tool jumped, or
after a scenario step it did not play (`step_skipped`), or (with `joblost`) in a stage where it
stood idle for 20 s with a job on and its target away from him; a
`death`, `joblost`, `car` or `geometry` finding after the driver hit things twice in the 45 s
before. The report lists the tool's apart under each run, keeps them out of the worst five and
out of `tasks-draft.md`, and counts them apart. A batch should be judged on the game's.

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
  (`way`), which knows walls, hedges, fences and props with colliders but not vehicles; it cannot
  see other cars (the snapshot's `ahead` is 0 at the wheel), so it steers round one only after
  it has hit it. A journey still blocked is logged and jumped, and counted as the tool's unless
  the frames show a game obstacle.
- Box fights are fought by `box auto on` and the chases start in a spawned hatch, as in the
  scenarios; scene vehicles are walked to and mounted with F.
- Frame rates are measured while filming, so they are lower than in play; the `fps` check is
  relative to the run's median for that reason.
- The sound track is rebuilt from what the page was asked to play; the car radio and the
  synthesised effects are not on it.

## Commands

None of its own: the scenes' scenarios (`story`, `job`, `box`, `spawn`, `mount` ...) and the keys
and mouse of `window.hwTest`.

## Snapshot fields

None of its own. It logs the snapshot (see the other files here) every few frames.
