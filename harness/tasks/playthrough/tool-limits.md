# Playthrough: Notes on the tool's own limits (not game bugs)

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- The driver follows the road graph and can be blocked where a player would steer round; a
  blocked journey falls back to the scenario's jump and shows as a `travel` finding. Those in this
  batch that are game bugs are tasks above (P26, P31, P46, P47); the rest are the driver.
- `story mount` (as the scenarios do) puts him on a scene vehicle wherever he is: the 190 m jump of
  P8 and the jump back onto the trap at 07's `camp` stage come from that, not from the game alone.
- `02-the-green-try1` and `11-the-road-back-try1` are runs where the tool itself went wrong (it
  stopped short of the trap; it took a failed stage for a finished one) and fell a stage behind;
  their videos still show the game bugs cited, but their timeouts and "stage took" findings are
  the tool's. `continuous-try1` stopped in 04 on P3 before the tool learned to get down.
- Fixed in the tool (batch `fix-tool`): in `int5`/`int5b` 11-the-road-back the tool sent its
  `story goto` while he was down after the School Lane crashes (P52), which did nothing, and
  never travelled again; it drove onto the garden paths of the door stages (n31, n14, door) and
  up to Maureen's door, so the hide talk was shot through the car. It now waits out going down
  and plans again from where he wakes, sends nothing while he is down, slows for bends and
  junctions and backs up and steers past what it hits, parks at the kerb and walks to a target
  off the road or a talk, and logs `tool_fallback`; the report counts the tool's findings apart
  from the game's (`harness/docs/playthrough.md`).
- Fixed in the tool (batch `ptE`): the days before the fair stopped the continuous run after
  `days-2` in `intD` (the hay job failed, the bed was never offered, 06 never began). The causes
  were the tool's: it walked on through stop and searches (heat, then flogged or nicked), drove
  up to the bed in a car (no offer from a vehicle) and kept driving a burning car, the
  scenario's `tp` to his motor and its exact `job_items == 1` waits did not fit real play, and
  nothing tried a failed block again. The days are now played a block at a time with goals,
  retries, a diagnosis of the game's fault or the tool's, and fallbacks (`harness/docs/playthrough.md`).
  The same run found two more of the tool's: a stall's fourth sale had no `job goto` in 06's
  scenario (the tool now goes on with a job while its end is waited for), and 12-the-papers'
  `gz6` and `gzend` waits time out because the tool does not play the scenario's `record demo
  chaotic` (the player's own record decides the sixth page): neither is a game bug.
- Fixed in the tool (batch `gpu-2026-11-27`, 2026-11-27): `--clock` (the time of day runs as in
  play; it starts stopped under the harness) and `--perf` (the frame-time overlay counts, hidden,
  its hitches logged as `hitch` events and its stats in `meta.json`); the stages with an `act`
  (02's door, tether, fire, hay, feed) no longer wait 40 s for an `act` that was over before the
  journey ended; the scenarios that are not scenes (`story-actions.hw`) are not played as scenes;
  the days' night blocks take the day's change as their goal, not the new `story_control ==
  false` (getting up), which held at once and skipped Monday's night in `continuous` (P64 still
  stands: the tool then took the hay job at midnight, as a player may). Still the tool's: its
  `way` requests freeze the game for 1.3-1.7 s (`07-the-approach` 9:51, `10-the-warehouse` 0:33:
  `hitch` "the game's frame"); if the game's own walkers use the same search far off, it would
  stutter in play too. The `popin` check's car pops in `06-market-day` 0:34 and
  `11-the-road-back` 0:42 show nothing in the frames. The 06 one comes at the same spot in every
  run (a car "in 2-3 m" at (-85, 47) on Garth Road as Sophi's van passes with him in it:
  `continuous` 80:03, `gpu-2026-11-27-days/continuous` 27:21), so it is likely Sophi's van or a
  parked car changing under the camera, unseen.
- In batch `gpu-2026-11-27-days` (04 to 06 again with the days, after the tool's fixes: every
  night, errand and evening reached its goal at the first try but the hay job) the hay block
  failed on the tool: its driver set the motor on fire on Ings Lane (flogged), and on the retry
  `story want board` sent it to the nearest board, on Garth Road (-90, 13), not Maureen's at the
  wagon, where F took the chippy run; the diagnosis "at the board and `at_board` is false"
  (marked the game's) is that job being on, not a game bug.
