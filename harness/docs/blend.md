# Pose blending and the snap measure

`core/src/render/blend.rs`: how one pose becomes the next without jumping (easing, tweens,
springs, masks of joints, crossfades, and inertialization: whatever jumps in one frame after
all the posing goes on from where it was and the difference dies away over 0.12 to 0.42 s), and
the measure of what is left. As a last guard, a joint not moving fast on purpose turns at most
22 degrees in a frame; what is left over is made up over the next frames. Part of the harness's reference: `harness/README.md`. Scenario
`transitions`.

The measure: each major joint of a figure (the root, pelvis, back, thighs, shins, upper arms,
forearms, head; not the feet, toes, collarbones or hands) compared with the frame before, as the
angle it turned in that frame scaled to 60 frames a second (so `speed` does not change it). A
turn of 25 degrees or more in one frame is a snap. Punches, slips and blows taken (the arms,
trunk and head) and the rolls (the whole figure) are fast on purpose and not counted; frames
drawn as a ragdoll are not counted, and the first frame stood up again is measured against the
ragdoll's pose.

## Commands

| Command | Meaning |
| --- | --- |
| `snap reset` | start the snap measure again (the `snap_*` fields) |

## Snapshot fields

`snap_max` (the worst turn of one of the player's major joints in a frame since `snap reset`,
degrees at 60 frames a second), `snap_joint` (which: `root pelvis spine spine2 chest chest2
thigh_l shin_l upper_l fore_l ... head`), `snap_over` (frames with a turn over 25 degrees),
`snap_frames` (frames measured), `snap_now` (this frame's worst); `snap_npc`, `snap_npc_joint`,
`snap_npc_over` (the same over everyone on foot within 30 m of the camera); `blends` (inertial
blends the player's figure has started since the game began) and `blend_cause` (the joint that
started the last: a joint's name, or `root_at` for where the root is), `blend_held` (joint-frames
of the player's held to 22 degrees in a frame: a joint asked to turn quicker than that, not on
purpose, is made to catch up over the next frames).
