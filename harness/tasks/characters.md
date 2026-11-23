# Other characters

- [x] **C1 Pedestrians and police are the Blender people** (`assets/people.py`, `PEOPLE.md`):
  ten townspeople (`look % 10` is the model, in the order the looks always had; the tens of the
  look pick one of eight heights, 0.965-1.035; the two women are drawn at 0.93), two bobbies and
  the armed officer, on the player's parts and pivots, so `pose_human`, the ragdoll, the trap
  driver, the coursing men and getting in and out drive them unchanged. `vehicles` (`people*`),
  `people` (`crowd-*`, `four-close`, `police-*`). Still wrong: ten models is few in a crowd (two
  the same turn up side by side; a tint or a second texture per model would help); the people
  are skinned now (G11; `joints` `people-walking*`, `people` `four-close`) and the two women's faces
  were filled out (they were gaunt), though they are still plain work at 1,400 triangles a head;
  a ragdoll is always full size, so a woman grows 7% as she falls.
- [ ] **C2 Ragdoll joints.** `ragdoll` (`fall*`): limbs are straight rods because the ragdoll has no
  knees or elbows. Fixed when: knees and elbows bend during the fall and the pose on the ground
  looks slumped, with the get-up not snapping.
