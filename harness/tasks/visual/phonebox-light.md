# Plan: the blown-out phone box close-up (scene 08) and the handset

Nothing was built or run. The findings come from reading the code, the author's screenshot, and the existing harness shots. The illuminance figures are my own arithmetic from the code's constants, with assumed albedos, so treat them as estimates until measured.

## 1. Diagnosis

### 1a. The blow-out (main defect): sure of the cause, estimated on the size

**The only light on him is the kiosk's own "spill" light, and he is standing 0.9 m from it.** There is no cut-scene or talk key light anywhere in the code: I searched `core/src/story/director/`, `core/src/render/` and `webgpu/src/` and found none.

- **The source.** `/Users/Apple/Development/3d_game/heatwave/map/src/town/places/phonebox.rs:34-40` pushes a `LightKind::Spill` at the middle of the box, 2.0 m up, aimed out of the door, `power: 0.35`, colour `0xfff0d0`.
- **Where he stands.** `/Users/Apple/Development/3d_game/heatwave/story/scenes/08-the-ordeal.txt:41` puts him at `mark box phone centre 0.85 0`, in the doorway 0.85 m from the lamp's axis. His face is about 0.9 m from the light.
- **How the client draws it.** `/Users/Apple/Development/3d_game/heatwave/webgpu/src/lights.rs:109-119, 172-182` makes it a Bevy `SpotLight` of `spill_lm * power` = 110,000 x 0.35 = 38,500 lm, range 11 m, outer cone 1.45 rad, no shadows. The constants are in `webgpu/src/sky.rs:148, 165`.
- **Why that is too much.** Bevy divides lumens by 4 pi for spots too (`bevy_pbr-0.20.1/src/render/light.rs:713`), giving about 3,060 cd. Its falloff is plain inverse-square with no near clamp; `radius: 0.12` only affects highlights.
  - At the face (0.9 m): about 3,500 lux.
  - At the pavement (2.5 m), which is what the strength was tuned for: about 490 lux.
- **Against the night exposure.** `EV_NIGHT = 4.6` (`sky.rs:249`) means exposure is about 1/29. Skin at albedo 0.5 comes out near 19 times white and the shirt near 28 times. ACES clips both to cream-white.
- **The glow.** Bloom at night is 0.24 with no threshold (`sky.rs:74, 410`, `Bloom::NATURAL`). It is a consequence of the 20-times-white values, not a second fault.
- **The comment admits it.** `sky.rs:144` says the strengths were "chosen by eye against the night exposure", meaning at pool distance. Nothing limits what a light gives closer in.

**P74 did not cause it.** The harness shot `/Users/Apple/Development/3d_game/heatwave/harness/out/webgpu/story-08-the-ordeal/13-08-call-call-02-mclose-ladjo.png` is dated 23 Nov, before P74 (28 Nov), and shows the same burnt face and orange kiosk. `EV_NIGHT` was not changed by P74. P36 had already halved `spill_lm` and it was not enough.

**It is town-wide, not this box.** Shop-front spills are placed 0.9 m out from the wall at up to 1.8 m high, in the middle of the pavement at head height, with power up to 2.2 for the arcade (`/Users/Apple/Development/3d_game/heatwave/map/src/town/dress.rs:44-61`). Any walker passes within centimetres of one. Other spills are at `pubs.rs:264, 332`, `superstore.rs:194`, `docks.rs:565`, `clocks.rs:42` and `core/src/render/vardergfx.rs:181-183`.

**Relation to P75 and P76** (`harness/tasks/playthrough/light.md`):
- P76 (a lamp lights a roundabout like day) is the same family: local lights too hot against the exposure.
- P75 (faces black in night talks) is the other side of the same gap: nothing sets the exposure or a fill for the subject, so a face is either beside a lamp and burnt, or away from one and black.

**Not determined without running:**
- The exact face luminance. My albedos are guesses.
- The hour of the author's frame.
- Whether a street lamp (900,000 lm) also contributes. The warm pool in shot `12-08-call-call-01-wide-ladjo.png` suggests the kiosk light dominates.

### 1b. The handset and hand: sure

- **The model is code geometry, not a Blender asset.** `receiver_geo()` at `/Users/Apple/Development/3d_game/heatwave/map/src/models.rs:58-69` is three cuboids and a five-sided prism in one flat palette colour, drawn with the plain solid material (`core/src/render/people.rs:1798`). That is the "black wedge".
- **It hangs off the forearm, not the hand.** It is a child of the gun pivot, which is linked to `fore[1]` at the wrist offset (`people.rs:373-384`). It is shown when the gesture is `PHONE` (`people.rs:1149-1163`). The gesture turns the wrist (`b.wrist = [0.0, 0.4]`, `core/src/gesture.rs:682-688`), so the hand turns and the receiver does not.
- **The grip is borrowed.** The hand shape is `H_MUG` (`gesture.rs:685`, curl table at `gesture.rs:801-802`), sized for a mug, not a 3 cm handle. That is why the fingers bunch beside the bar.
- **What the rig can do.** Per hand: `idx1/idx2` (index), `fng1/fng2` (the other three fingers as one block) and `thumb` (`/Users/Apple/Development/3d_game/heatwave/assets/PEOPLE.md:44, 64-66, 110`). It can wrap a bar; it cannot spread three fingers separately. Part of the "blobby" look is the burnt lighting removing all shading, so re-judge the hand after the light is fixed.
- **Nothing measures it.** `g.hands_at.held` is `[None; 2]` for the receiver (`people.rs:1158`), so `prop_gap_cm` reports nothing. `hand_off_cm` measures wrist to target only (`harness/docs/animq.md:51-63`).
- **Precedent for a baked held prop.** `folk()` in `/Users/Apple/Development/3d_game/heatwave/assets/props.py:777` builds parts read by `meshgen::folk_props()` (`map/src/meshgen.rs:790-794`, with a parts test near line 1717).
- **A side observation.** The kiosk model has its own handset on the cradle (`props.py:447`), baked into the cell mesh. It stays there while he holds another.

### 1c. The secondary points

- **The orange slab: likely the same defect, medium confidence.** The camera (`mark glass phone centre 0.15 -1.9`, line 42) looks past the kiosk's north-east corner. The slab with horizontal bars is probably the kiosk's interior seen through the panes (alpha 0.34). That interior is 0.3 to 0.45 m from the same light, on the order of 100 times white, which shifts red to orange. I expect it to return to red with the lighting fix. Confirm by shot.
- **The framing is by design.** `08-the-ordeal.txt:139` is `shot 52 mclose on ladjo from glass lens 50 height 1.7`, described as "one shot through the glass". The kiosk edge sits about 8 degrees right of him, so it must fill the right third. The camera at 1.7 m, level with his eyes, puts the cap at the top edge. The framing logic is in `core/src/story/director/camera.rs:277, 335`. Dismiss until the light is fixed, then adjust if still wanted (task T6).

## 2. Options for the overexposure

| Option | What it does | For | Against |
|---|---|---|---|
| A. Lower the kiosk's `power` only | Data change in `phonebox.rs` | One line | Needs about a 20-fold cut to save the face, which removes the pool on the pavement. A patch for one box; shop fronts stay broken. |
| B. Near-field rule for all local lights | No light gives much more close up than at its working distance | One rule in `webgpu/src/lights.rs`; pools on the ground unchanged; fixes passers-by at every shop front and the kiosk interior | Bevy's falloff cannot be changed without forking `bevy_pbr`, so it has to be done by geometry (below). Alone it leaves the face about 4 times white. |
| C. Lower `spill_lm` globally | Tuning in `sky.rs` | One number | P36 already halved it. Every window and shop pool dims against a 40 lux moon. Does not remove the singularity. |
| D. Exposure metered on the shot's subject | In story close-ups the client estimates the light on the subject's head from the light list and biases EV, clamped and smoothed | One rule that answers this and P75 together | Larger. The core must pass the subject's head position in the feed. The background darkens when it stops down. Needs its own night baseline. |
| E. A highlight knee on the character shader | Compress character radiance above a level in `character.wesl` | Local | A knee low enough to save a 20-times face also flattens sunlit shirts by day (about 2.6 times white). It becomes a night special case, and the kiosk stays burnt. |
| F. Bloom threshold, or AgX | Post-processing | Small | Treats the symptom. AgX was tried in P36 and rejected for greying the day. |

**Recommendation: B, plus a physical correction of the kiosk lamp's strength (a targeted form of A), now. D is the follow-up, and it belongs to P75.**

**How B works without touching Bevy's shader.** A lit pane or diffuser is not a point. Stand the Bevy light a set distance `s` behind the real source along its throw. Then:
- scale its intensity by `((d_ref + s) / d_ref)^2` so the light at the kind's working distance `d_ref` is unchanged;
- extend `range` by `s`;
- narrow the cone so the footprint at `d_ref` is the same.

Falloff becomes `1/(d+s)^2`. With `s` about 3 m and `d_ref` about 3 m for Spill, the face gets about 4.4 times less (about 4 times white, by my arithmetic) and the kiosk interior about 18 times less.

- New `Tune` fields, for example `spill_near` and `lamp_near`. Zero restores today's behaviour, which gives the toggle `gfx spill_near 0`.
- Lamps sit 7 to 8 m up, so their `s` can be zero or small.
- Headlamps are not in scope unless the baseline shows a need.

**The kiosk lamp.** Lower `power` in `phonebox.rs` from 0.35 to about 0.1. A phone box has one small tube, not a third of a shop front. This is "what exists", so it belongs in `map/`. With B, that puts skin near 1.2 times white and the shirt near 2, and leaves a pool of about 100 lux on the pavement against the 40 lux moon. Settle the final value by measurement.

**What else changes in town:**
- Every `Spill` (shop fronts, house windows, pubs, the superstore, the docks office, the clock, the vardo): surfaces and people closer than about 3 m to the source get dimmer. Pools on pavements and roads should stay within a few percent.
- Lamps: unchanged unless `lamp_near` is set.
- Daytime: untouched. Fixed lights are off by day (`lights.rs:86, 120`).

**Risk to check.** A set-back light has no shadows, so it can light surfaces between its virtual position and the real source. The kiosk's solid back panel, seen from behind, is the obvious one. If it shows, reduce `s` or set back along the horizontal only.

## 3. The handset and hand

| Option | Result |
|---|---|
| Remodel only | A better object still lying along the forearm with a mug grip beside it |
| Re-pose only | Fingers wrapped round three boxes |
| Both (recommended) | A proper handset, gripped |

**The model.**
- Add a part `receiver` to `folk()` in `assets/props.py`, about its own origin at the middle of the grip, handle along one axis.
- An original, generic late-90s payphone handset: a gently curved bar about 21 cm long, two round cups with a ring of small holes each, a short armoured-cord stub with a ferrule. Black plastic at the roughness of the kiosk's own `handset_plastic`. About 400 to 700 triangles. No logo or lettering.
- Bake to `game/assets/`, then re-run `tools/maps`. A core test fails until that is done.
- Add `receiver` to the `prop_folk` parts test (`meshgen.rs`, near line 1717), the doc comment at `meshgen.rs:790`, and the table in `assets/PEOPLE.md`.

**The hold.**
- Keep the `RECEIVER` slot, but build its surface from the baked part with the folk atlas material instead of `receiver_geo()` (`people.rs:1798`). Delete `receiver_geo`.
- Parent that one node to the hand node (`g.hand`), which carries the wrist turn, not the forearm pivot. Guns stay where they are.
- Add one hand shape, `H_RECEIVER`, to the table at `gesture.rs:795-812` and use it in the `PHONE` gesture (`gesture.rs:682-688`): index and block curled round a 3 cm bar, thumb across.
- Report the grip point in `hands_at.held[1]` so `prop_gap_cm` measures it.
- Re-tune the `PHONE` hand target `p(-0.1, 1.56, 0.13)` so the ear cup meets the ear and the mouth cup sits by the jaw.

**Out of scope, noted only:** a cord drawn from the handset to the box, and hiding the kiosk's cradle handset during the call.

## 4. Tasks

All builds, bakes and runs go through `harness/remote.sh` on the Mac Studio, with a `CAG_SLOT` of your own. One build at a time. No cargo on the laptop.

**Shots that show the problem**
- `story-08-the-ordeal`, shot `08-call-call-02-mclose-ladjo` (seek 36.2 s; the author's frame is the same shot at about 22 s) and `08-call-call-01-wide-ladjo`. The scenario is generated; do not edit it.
- `phone-box` shots 04 to 08.
- `gestures` shots `ladjo-phone-front`, `-left`, `-right`.

**Comparison set that must not change**
- `night` (estate, High Street, the Front), `faces`, `patrol-night-roads`, `newbuild-night`, `days-job-night`.
- `node gpu/daylight.mjs --check` (the P74 guard).
- `story-11-the-viaduct` and `story-09-*` night shots.
- `smoke` by day.

### T1. Baseline and a face meter (no look change)
- **Files:** a small `harness/gpu/facelight.mjs`, modelled on `harness/gpu/daylight.mjs`, which already computes mean brightness. It takes a shot and a rectangle and reports mean, 99th percentile and the share of pixels at or above 250, on the 0 to 255 Rec. 709 scale. A new task entry in `harness/tasks/playthrough/` (a new file).
- **Do:** run the comparison set and the three problem scenarios. Keep the outputs under a tag as "before". Record the face and shirt numbers for the call shot.
- **Fixed when:** the "before" numbers exist. Expect the face 99th percentile near 255 and most skin pixels clipped.

### T2. The near-field rule
- **Files:** `webgpu/src/lights.rs` (one helper applied in the spot branch), `webgpu/src/sky.rs` (`Tune` fields, default on). A line in the `harness/docs/` file that lists the `gfx` tunables, if there is one.
- **Fixed when:**
  - in the call shot, the share of clipped skin pixels falls by at least half against T1;
  - the kiosk interior reads red, not orange;
  - `night` and `phone-box` pavement pools are within 5% mean brightness of baseline, measured on rectangles of ground at least 3 m from a source;
  - a passer-by at a High Street shop front is no longer white (add one `night` style shot at a front for this);
  - `gfx spill_near 0` reproduces the baseline exactly.
- **Must not change:** any day shot; `daylight.mjs --check`; frame cost (same light count).

### T3. The kiosk lamp's strength
- **Files:** `map/src/town/places/phonebox.rs` (`power`). `map/MAP.md` line 166 only if the wording needs it. Re-bless any `.told` or map golden that moves, and say why in the commit.
- **Fixed when, in `08-call-call-02-mclose-ladjo` at night** (bands proposed, pending the author's answer to question 1):
  - face rectangle mean between 95 and 165;
  - 99th percentile at or below 240;
  - under 0.5% of skin pixels at or above 250;
  - the shirt sleeve's 99th percentile at or below 250, with visible folds;
  - no halo round his outline;
  - in `phone-box` `05-lit-kiosk-from-the-street`, the kiosk still throws a visible pool: ground at the door at least 1.5 times the mean of ground 6 m away.
- **Must not change:** everything else in the comparison set. Only kiosks move.

### T4. The receiver model
- **Files:** `assets/props.py` (`folk()`), `assets/PEOPLE.md`, `map/src/meshgen.rs` (doc comment and parts test), the baked files in `game/assets/`, then `tools/maps` output in `game/assets-webgpu/`.
- **Fixed when:** the bake's turntable shows the handset at the standard of the other folk props; the parts test and the "re-run tools/maps" core test pass; no lettering or badge.

### T5. The hold
- **Files:** `core/src/render/people.rs` (lines 373-384 and 1798: source and parent of the receiver node; `hands_at.held`), `core/src/gesture.rs` (`H_RECEIVER`, the `PHONE` pose), `map/src/models.rs` (remove `receiver_geo`).
- **Fixed when:**
  - `prop_gap_cm` for the receiver is under 2;
  - `hand_off_cm` is under 2;
  - `intersect_max_cm` shows no hand or receiver in the head;
  - in `gestures` `ladjo-phone-*` and the call close-up, the ear cup is at the ear, the fingers close round the handle, and the receiver follows the wrist.
- **Must not change:** the gun draw and aim poses (run the gun shots in `gestures` and the animation quality harness: no check may get worse); `H_MUG` users (pint, mug).

### T6. Framing (only if the author wants it after T3)
- **Files:** `story/scenes/08-the-ordeal.txt`, lines 42 and 139 only: mark and shot numbers, no dialogue or timing.
- **Do:** move `glass` a little east (for example `0.45 -1.9`) or lower `height` to about 1.6.
- **Fixed when:** the kiosk takes no more than a quarter of the width; there is clear sky above the cap; `node harness/story.mjs` and `after_a_cut_the_games_camera_has_room_behind_him` (`core/src/story/director/tests.rs:1019`) pass.

### T7. Follow-up, not part of this fix
Subject-metered exposure in story close-ups (option D), filed under P75 with the T1 meter as its measure. Note in `harness/tasks/playthrough/light.md` what T2 and T3 did for P76 and for faces at shop fronts.

**Order:** T1, T2, T3 (commit each). T4, then T5. T6 last. Tidy-ups in their own commit.

## 5. Open questions for the author (taste only)

1. How lit should a face in a phone box at night be: a clear, readable mid-tone (the band proposed in T3), or brighter and harder, a man caught in a lit box with the street falling to black?
2. Should the kiosk's light stay warm (`0xfff0d0`, a tungsten look) or go cold and greenish like a late-90s fluorescent tube, which would set him apart from the sodium street?
3. Is the red frame filling the right third wanted, as the "through the glass" idea, or should the shot open up (T6)?
4. Does the cradle handset still sitting in the box during the call matter enough to deal with later, along with a cord?

### Critical Files for Implementation
- /Users/Apple/Development/3d_game/heatwave/webgpu/src/lights.rs
- /Users/Apple/Development/3d_game/heatwave/webgpu/src/sky.rs
- /Users/Apple/Development/3d_game/heatwave/map/src/town/places/phonebox.rs
- /Users/Apple/Development/3d_game/heatwave/core/src/render/people.rs
- /Users/Apple/Development/3d_game/heatwave/assets/props.py
