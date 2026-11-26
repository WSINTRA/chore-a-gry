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
