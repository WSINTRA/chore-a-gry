# Playthrough: Hand-overs (only seen in `--continuous`)

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

- [x] **P51 What one scene leaves behind shows in the next.** `continuous` 31:39-31:46: market day
  to the horse fair, Sophi still stands in her van's door seven hours later with a passer-by
  inside her (`frames/t01900.jpg`); 54:37: her van still parked at the market as 08 says she is
  gone (`t03277.jpg`); 07 to 08 (`start pitch teleport`) is a 2 km jump and an hour change on a
  plain camera cut with no fade (`t03276.jpg`); 08 to 09 the camera stays jammed against the phone
  box for 40 s (`t03725.jpg`); 09's last narration is cut 9.6 s into its take by 10's first line
  (`t04146.jpg`); 10 opens with him standing while the narration says he sat (`t04164.jpg`). With
  P3, P5, P7, P8 and P9. Likely `core/src/story/director.rs` (follow-on start: clear the last
  scene's cast and vehicles out of sight, fade a teleport, wait for the last take),
  `director/sight.rs`. Fixed when: `--continuous` shows none of these.

  Done: at the dip's black the last scene's leftovers, what jobs left and cars still burning go;
  a teleport follow-on happens at black; the dip waits for a take still playing.
  `fix-handover/continuous` 32:04-32:08 market day into the fair: Sophi and her van gone
  (`frames/t01924.jpg`, `t01928.jpg`); 63:33-63:38 07 into 08's 2 km move under the fade
  (`t03813.jpg`, `t03818.jpg`). Not changed: 08's van is 08's own ("Her van's still here"); the
  camera in the phone box at 08 into 09 is the follow camera inside a prop (P29); 10 opening on
  him standing is 10's staging.
