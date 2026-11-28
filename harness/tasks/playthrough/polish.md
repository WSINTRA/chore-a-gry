# Playthrough: Polish pass (batch `polish`, 2026-11-25)

How these were found, where the runs' videos and frames are and how to re-run a scene: see
[README.md](README.md).

After the staging fixes (P13-P21), continuity (P49) and the closer conversation camera (mouth.md
M12): STORY.md section 8's ten key shots looked at one by one, and scenes 02 to 08 played again.
Paths under `harness/out/` (`webgpu/story-*`, `cutscenes/`, `playthrough/polish/`).

- [ ] **P53 The call (08) is not one shot through the glass.** STORY.md section 8: "One shot through
  the glass; Mallone only as a voice". The kiosk is solid (one 1 m collider), so the cut stands
  him outside it in the doorway (`mark box`, 0.85 m east of its middle) and the close-up from the
  north side frames the red door beside him. Tried here and taken out again: a hollow kiosk (back
  and kick panels as `Obb`s, the door side open) with him inside at the phone and a small lamp
  in its roof; he stood inside, but on WebGPU at night the panes read as near-opaque dark red and
  he could not be seen through them (`webgpu/story-08-the-ordeal` 12-13 of that try: an empty
  kiosk; a cap behind dark glass). Needs see-through kiosk glass at night (`webgpu/src/mats.rs`,
  the `glass` surface of `PropModel::PhoneBox`) before the hollow kiosk is worth having. Fixed
  when: story-08's call close-up shows his face through the panes.
- [ ] **P54 The Green (02) has none of its three images.** STORY.md section 8: "Hand on the
  wagon's paint; the empty tether; the newspaper". 02 has no cut scene: the tether is a bare stake
  in a wide (`webgpu/story-02-the-green` 03-04), nobody touches the varder, and no paper is in
  the scene (the Gazette board is 01's and 03's). A short cut at the `tether` stage (a `gesture`
  of a hand to the paint, a close on the stake) is scene writing, not staging. Fixed when: the
  lines sheet of 02 shows the hand on the paint and the empty tether close.
  Partly there (batch `gpu-2026-11-27`, 2026-11-27, the story actions): `02-the-green` 0:08-0:11
  the `door` act puts his hand flat on the varder's paint (`frames/t00011.jpg`). Still missing:
  the `tether` act (0:58-1:03, `frames/t00060.jpg`, `t00062.jpg`) kneels him on bare grass in the
  follow shot, with no stake or cut rope in sight and no close on it; no newspaper.
- [ ] **P55 The offer (03): Garbo stands by the trap, not leaning on it.** STORY.md section 8: "Garbo
  leans on the trap; cob shifts; Ladjo never looks at him". Since P15 he stands a step clear of it
  (`off_vehicles`), there is no lean pose (`gesture::POSES` `lean` has none of its own), and the
  cob stands still (`webgpu/story-03-graft` 08, 12). Ladjo's looking away holds. Likely a lean
  pose with hands on the trap's rail (`render/people.rs`), let through `off_vehicles` for it.
- [ ] **P56 07's decide talk loses Abraham on the wagon step.** Over his shoulder for Ladjo's
  lines the camera stands against the wagon and he is out of frame; his own lines are far and
  small (`webgpu/story-07-the-approach` 01; `cutscenes/07-the-approach`). The talk camera's
  shoulder places are for two people standing; a sat listener needs the camera lower and nearer
  his side. Likely `talk_camera` (`core/src/story/director/camera.rs`).
  Seen again in batch `gpu-2026-11-27`: `07-the-approach` 0:15-1:08, in Abraham's shots only the
  back of his cap shows at the bottom of the frame behind the wagon wheel. P55 too: `03-graft`
  6:33 and 7:03, Garbo stands by the trap.
