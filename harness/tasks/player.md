# Player character (the user's top priority)

- [x] **P1 Arm swing and idle pose.** `pose_human` rewritten: arms swing against the same-side leg
  with a relaxed elbow that folds as the arm comes forward, hang close to the torso, and the pistol
  hangs barrel-down at the thigh at idle. Speed and aim are eased in the renderer so poses do not snap.
- [x] **P2 Stride is too long.** Thigh swing is about 24 degrees at the player's walk and about 20
  at a pedestrian stroll; sprinting (speed passed through, not just `moving`) has a longer stride,
  forward lean, high knee and pumping bent arms. Body height comes from the lowest heel or toe, so
  feet stay on the pavement and the body bobs. Cadence is `sim::gait_rate(speed)`.
- [x] **P3 Aim pose.** Two-bone reach puts both hands on the pistol in front of the chest, pushed
  out along the line of fire; elevation follows the camera pitch (`aim-side`, `aim-down`, `aim-up`:
  the tracer leaves along the barrel). The body turns to the aim; the head is part of the torso mesh,
  so it faces the same heading but does not tilt with the pitch (see P9).
- [x] **P4 Body proportions and build.** Torso is a sculpted form (seat, belt line, belly, chest,
  trapezius slope, thicker neck); the shoulder cap is part of the upper arm and sits inside the
  shoulder line; fingertips reach mid-thigh; hip, knee and elbow joints are rounded so they stay
  closed when bent. Still slimmer in the arm than "stocky" suggests (see P8).
- [x] **P5 Head and face.** Head is one sculpted form with brow, sockets, cheekbones and chin; eyes
  with iris and upper lid, brows, nose with bridge and tip, two lips, ears, short back and sides with
  sideburns, gold hoop, and a flat cap with a full crown pulled down onto a short curved peak. It
  reads as a face now but is not handsome work yet (see P8).
- [x] **P6 Clothing detail.** Waistcoat is a separate shell with a V front, edge thickness, satin
  back with strap, welt pockets, four buttons and a watch chain; shirt collar, sleeves rolled above
  the elbow, belt and brass buckle; knotted neckerchief with two tails; boots have ankle, welt, sole,
  heel, toe-cap seam and laces. Not done: trouser crease.
- [x] **P7 Hands.** Open hand is a palm, curled fingers and a thumb (with a watch and ring on the
  left); the gun hand is a closed fist round the grip, and the pistol has a slide, frame, trigger
  guard, sight and grip, barrel in line with the forearm (down at idle, forward when aiming).
- [x] **P8 Face and build polish.** Superseded by the Blender-built player (B3): sculpted head with
  brow ridge, sockets, eyes with lids and lashes, nose with bridge, wings and nostrils, lips, strong
  chin, ears; stubble, brows and short back and sides painted into the baked texture. Compare
  `out/before-blender-player/player/` with `out/player/` (`head-front`, `head-3q`, `torso`).
- [x] **P9 Head does not move on its own.** The player's head is its own node (pivot at the top of
  the neck). It follows the follow-camera's yaw (about 50 degrees each way, given up when the
  camera is right behind his face) and part of its pitch, settles on the sights when aiming, drifts
  a little at idle and lolls in the ragdoll (`pose_human`, `Gait::look`). Pedestrians and police do
  not have it yet.
- [ ] **P10 Feet slide at the walk.** The player walks at 4.2 m/s (a gameplay number), which is a
  jog; with a natural 24 degree stride the feet cover about half the ground travelled. `walkcycle`
  at `speed 0.2` shows it. Fixed when: either the walk speed drops or the default gait at 4.2 m/s is
  a jog. Footstep sounds (`step_t`) are also not tied to the new cadence.
- [x] **P11 One gun model.** Four shapes built in code (`models.rs` `weapon_geo`): pistol, a stubby
  SMG with a long magazine and wire stock, a long shotgun with wooden stock and pump, a fat launcher
  tube. The aim pose follows the weapon (`pose_human`): pistol at arm's length in both hands, the
  long guns into the shoulder with the left hand forward, the launcher on the shoulder. Bobbies
  carry the pistol, armed police the SMG. `people` (`weapon-*`, `police-aiming`). Still wrong: they
  are boxes and prisms, not models; the left hand only roughly meets the fore-end; the fist was
  made for the pistol grip.
