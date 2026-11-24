# Blender-built assets

- [ ] **B1 Horse: finish the sculpt.** Partly done: the shoulders and quarters are now broad shallow
  masses running into the barrel with the tops of the legs inside them, the nostrils sit on the
  muzzle, and the horse walks, trots and canters (`beasts.rs`). Still wrong (`home` `horse`,
  `horse-shoulder`; `trap` `standing-side`): the barrel is a plain tube with no belly line or
  flank hollow, the quarter still shows as a raised panel in flat light, legs hinge visibly at
  knee and hock, and the mane is one piece with the neck so it cannot lift. About 32,000
  triangles a horse (the feather, mane and tail locks are most of it): fine at the numbers on
  screen now, but worth a low-detail version if fields fill up.
- [ ] **B2 Wagon: paint and carving.** `home` (`wagon-*`): structure is right; still wanted are
  painted lining and scrollwork in the texture, carved crown boards, a decorated door-less front
  and wear. Two stray dark triangles at the front board corners.
- [x] **B3 Player built in Blender** (people still to do, see B5). `assets/player.py` builds him as
  11 rigid parts (body, head, thigh/shin/upper l+r, fore_l with open hand, fore_r, hand_r fist),
  about 22,700 triangles, one 2048 atlas (`game/assets/player.{hwm,png}`, `T_PLAYER`); `render.rs`
  `player_surf` swaps them in for the code-built parts and the same poses drive them. Head, hands,
  boots are voxel-fused blobs; cloth is lofted; detail is painted with model-space layers
  (`hwm.Kit.mat_paint`, `mat_cloth`). Still wrong, in rough order of how much it shows:
  - (fixed, G11) rigid joints: he is one skinned mesh now, about 24,400 triangles; the very
    bright white shirt is an off-white cotton, and the step under the jaw is gone (the neck is
    part of the head's skin): `player` `head-3q`, `walkcycle` `run-side*`, `aim-*`;
  - no normal map, so cloth weave and folds are only colour and baked occlusion; the game light is
    flat on the face when the sun is behind him (`player` `head-front`);
  - shoulders are a little puffed and square; the neckerchief knot reads as a small tie; the collar
    has a couple of hairline cracks where its turned edge meets the shirt (`player` `torso`);
  - the pistol is still the code-built box and the fist only roughly wraps it (`gun-hand`), see P11;
  - the watch chain and laces alias at distance; texture density on the face is about 2 px/mm.
- [x] **B5 Pedestrians and police in Blender.** Built (`assets/people.py`) and in the game: see C1.
- [x] **B4 Cars built in Blender.** Built (`assets/cars.py`) and in the game: see V2, V3. Props too
  (`assets/props.py`): wheelie bins (tub tinted), pillar boxes, trolleys, cones, benches as
  knock-over props; phone boxes, skips and round bales as fixed scenery (`town.rs` `model0`).
  The code builders for cars, people and props are gone from `models.rs`; the one thing still
  built there besides the weapons is the striped windbreak on the sands, which has no model.
  For the Blender side:
  - the windscreens' painted see-through texture has pale triangular streaks (`vehicles`
    `saloon-cabin` before the glass was made a plain tint on WebGPU; still what WebGL shows);
  - the figures do not fit the cabins: seated at the `driver_seat` hip point a 1.8 m figure's
    head is through the roof of the four small cars, so the game sinks the hips 11 cm, reclines
    24 degrees and draws drivers at 0.9;
  - there is no part for the lamps (only `marks`), so they cannot be lit as lenses; a `lamps`
    part, or lamp faces in their own UV island, would let them glow properly;
  - nothing to mark which triangles are glass or interior: a `glass` part and an `interior` part
    would save the pairing trick and let the far form drop the cabin;
  - a low-detail version of each car (2-3k triangles) would be better than the game's vertex
    clustering; so would one of each person for crowds;
  - no model for a windbreak, a hydrant or a bottle bank; the stall has no awning.
