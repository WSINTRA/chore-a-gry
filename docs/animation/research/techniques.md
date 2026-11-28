# How games solved character movement (research notes for `docs/animation/report.html`)

Gathered 2026-11-27 by web search. Every URL was opened unless the line says **unverified** (a
search excerpt or recollection). Verdicts are against this project's constraints: no clips, poses
computed by code, deterministic, Rust to WASM, one author: **FITS**, **PARTLY** (which idea
transfers), **DOES NOT FIT**.

Limits of this research: David Rosen's GDC 2014 talk is only partly verified (the ten-step list,
the 13 poses, "do no harm to the gameplay" and physics-first are verified; the mechanics inside
each step are recollection: watch https://www.youtube.com/watch?v=LNidsMesxSE before quoting).
Bollo's SIGGRAPH 2017 abstract, the Spore paper and the PFNN paper were not readable (PDFs). No
God of War (2018) camera talk, no primary source for Gang Beasts or Human Fall Flat, and no
Unreal spring-arm text were found.

## 1. Hand-keyed state machines and blend trees — PARTLY

- Solves: which authored clip plays and how to move between clips; blend trees mix similar motions by a parameter. Needs clips whose events line up in normalised time (left foot down at 0.0, right at 0.5). https://docs.unity.com/en-us/engine/current/manual/animation-section/animation-mecanim/animation-animator-controller/animation-state-machines/animation-blend-trees/class-blend-tree
- Landmarks: Unity Mecanim (2012; date unverified) https://docs.unity3d.com/400/Documentation/Manual/MecanimAnimationSystem.html ; Naughty Dog, "Animation and Player Control in Uncharted" (GDC 2010): partial and additive layering https://gdcvault.com/play/1012300/Animation-and-Player-Control-in
- Cost: transitions grow combinatorially; starts, stops and turns "had to be done by hand". https://www.resetera.com/threads/motion-matching-the-cutting-edge-technique-powering-the-last-of-us-2.49388/
- Transfers: the graph, as a graph of pose functions; and the alignment rule (every gait puts foot contacts at the same phase).

## 2. Root motion versus code-driven motion — FITS (the code-driven side)

- Holden (2021): code-driven displacement moves a simple collision proxy from input, typically smoothed by a critically damped spring; data-driven displacement moves the character by the animation's root. Character-follows-simulation is direct but floaty, with foot sliding; simulation-follows-character has weight but is sluggish. https://theorangeduck.com/page/code-vs-data-driven-displacement
- A named mistake: making the simulation less responsive to hide sliding. Tune velocity and rotation responsiveness separately.
- Middle ground: pull the character toward the simulation with a half-life damper, clamp the distance and angle. Foot locking as a last resort: detect contact, lock the toe, IK the heel, unlock when the foot strays too far. A head look toward the direction of travel improves perceived responsiveness cheaply. (Same URL.)

## 3. Additive and layered partial-body animation — FITS

- Unreal: Apply Additive; Layered Blend per Bone over a bone mask. https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprint-blend-nodes-in-unreal-engine ; aim offsets as blend spaces of additive poses https://dev.epicgames.com/documentation/en-us/unreal-engine/blend-spaces-in-unreal-engine
- Uncharted 3 ran an additive camera-shake layer driven by the player's animation. https://gdcvault.com/play/1015514/The-Cameras-of-Uncharted
- Here an additive is a per-joint delta as a function of a parameter (lean, crouch amount, aim yaw and pitch) composed after the base pose.

## 4. Inverse kinematics — FITS

- Two-bone IK: closed form for a three-joint chain, a pole target for the bend. https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprint-two-bone-ik-in-unreal-engine
- FABRIK (Aristidou and Lasenby, 2011): joints as points on lines, backward and forward passes. http://andreasaristidou.com/FABRIK.php
- Full-body IK (Unreal Control Rig): position-based, per-bone stiffness; more iterations cost more. https://dev.epicgames.com/documentation/en-us/unreal-engine/control-rig-full-body-ik-in-unreal-engine
- Assassin's Creed (GDC 2016, "Fitting the World: A Biomechanical Approach to Foot IK"): reactive foot IK makes knees lag; they moved to a predictive approach. https://www.gdcvault.com/play/1023009/Animating-the-Creatures-of-Rain (the slug is wrong; the id resolves to the foot IK session)
- The Last Guardian (CEDEC 2017, Masanobu Tanaka): the landing point chosen when a foot lifts, rejected if blocked or too steep, rechecked mid-swing; the swing path blends a natural arc with the shortest path; feet pinned in stance and blended on release; the feet's displacement fed back into the body's posture. https://docs.google.com/presentation/d/1cYDabTQGYe09w3PyUU4XLrDn2fHy9X5eJIFUjVDt89U/htmlpresent
- For us: analytic two-bone IK for legs and arms (cheap, deterministic); FABRIK or CCD only for spines and tails; full-body solvers are overkill.

## 5. Procedural and physically based animation

### David Rosen, "An Indie Approach to Procedural Animation" (GDC 2014, Overgrowth) — FITS, the closest precedent

- https://gdcvault.com/play/1020049/Animation-Bootcamp-An-Indie-Approach ; "We really need animation and code to work more closely together." https://www.gamedeveloper.com/design/video-an-indie-approach-to-procedural-animation
- The rule: "First, do no harm to the gameplay." Base locomotion uses 13 keyed poses with procedural layers on top, each of which can be shown and switched off. https://techarthub.com/first-do-no-harm-to-the-gameplay/
- Responsiveness is programmed into the physics first, then animation is put on top. https://discussions.unity.com/t/an-indie-approach-to-procedural-animation-gdc-video-talk/538228
- The ten steps (the list is verified; what each does is **unverified** recollection):
  1. Responsive movement: the character is a capsule with tuned acceleration that animation never alters.
  2. Idle pose, rotate towards velocity.
  3. Acceleration tilt: the body leans in proportion to acceleration, like balancing a pole: starts lean forward, stops lean back, turns bank.
  4. Stride wheel with pass and reach poses: an imaginary surveyor's wheel rolls with the distance travelled, its circumference the stride length, so the cycle's phase comes from distance and feet do not slide. Two poses, mirrored, make the four-key cycle.
  5. Multiple speeds: separate pose pairs and wheel sizes for walk and run.
  6. Blend between speeds and poses, with smooth (cubic) interpolation between keys.
  7. Bounce gravity (and sway): the vertical bob is a bounce under gravity per step, not a sine.
  8. Phase blending.
  9. Additive crouch pose.
  10. Spring-damper interpolation between additive poses: overshoot and settle come from the spring.
- Re-implementations: walk and run four keys each, crouch and idle one each; on any state change the interpolation is rebuilt from the live pose https://people.engr.tamu.edu/sueda/courses/CSC474/2016W/demos/ismithgr/index.html ; a "survey wheel" that only records distance, reset on teleports https://discourse-urho3d.github.io/t/implementing-wolfires-procedural-animation-in-urho/2077 ; easing "a major part", overdriving a pose past 100% gives bounce https://forums.unrealengine.com/t/wip-pose-based-animation-blending-overgrowth-style/27768
- A modern variant (Max Kaufmann, 2023): the lean axis is up cross acceleration, capped and low-pass filtered; the hips bob on a phase advanced by speed; feet snapped to ground and solved by IK. https://blog.littlepolygon.com/posts/loco1/
- Overgrowth's code is public (Apache-2.0, code only). https://github.com/WolfireGames/overgrowth

### Others

- Gibbon: Beyond the Trees (2022): a chain from centre of mass to a 5-point rig to a 14-point rig with IK to display bones. FITS: simulate a tiny point rig, then dress it. https://www.gamedeveloper.com/programming/deep-dive-physics-based-animation-in-gibbon-beyond-the-trees
- Rain World (GDC 2016): the body is two physics chunks, limbs cosmetic. PARTLY. https://unity.com/blog/exploring-procedural-design-rain-world
- Spore (Hecker et al., SIGGRAPH 2008): motion described by body-part roles. PARTLY (details unverified).
- Euphoria (GTA IV, Red Dead Redemption): simulated body, muscles and motor control. DOES NOT FIT (proprietary, a full rigid-body solver, hard to keep deterministic). https://en.wikipedia.org/wiki/Euphoria_(software)
- Active ragdolls (Gang Beasts, Human Fall Flat): DOES NOT FIT for locomotion (unverified sources). Sumotori Dreams and QWOP show code-only walkers are possible and that physics balance gives comedy, not control. https://en.wikipedia.org/wiki/Sumotori_Dreams , https://en.wikipedia.org/wiki/QWOP
- Ubisoft IK Rig (GDC 2016, Bereznyak): a pose as a few IK-chain goals (hips, feet, hands, head), modified at run time for terrain, a prop's weight, fatigue. PARTLY: a natural pose format for code. https://gdcvault.com/play/1022984/IK-Rig-Procedural-Pose

## 6. Parametric blend spaces — PARTLY

- Samples on a 1D or 2D graph (speed, direction) blended by triangulation; sync groups and foot-down markers keep walk and run in step. https://dev.epicgames.com/documentation/en-us/unreal-engine/blend-spaces-in-unreal-engine , https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-sync-groups-in-unreal-engine
- A pose function of (speed, direction, phase) is a continuous blend space with no samples; one shared phase gives the sync for free.

## 7. Motion matching and its descendants — DOES NOT FIT

- Clavet, "Motion Matching and The Road to Next-Gen Animation" (GDC 2016, For Honor): each frame find the database frame that best matches the current pose and the desired future. https://www.gdcvault.com/play/1023280/Motion-Matching-and-The-Road
- Features: the root's trajectory, the feet's positions and velocities; one hour of mocap at 30 Hz is 108,000 frames, about 24 MB of features alone. https://docs.o3de.org/blog/posts/blog-motionmatching/
- Production scale "many hundreds of megabytes"; Learned Motion Matching (Holden et al., 2020) took one test from about 590 MB to about 17 MB with three networks. https://www.ubisoft.com/en-us/studio/laforge/news/6xXL85Q3bF2vEj76xmnmIu/introducing-learned-motion-matching
- The Last of Us Part II (GDC 2021). https://gdcvault.com/play/1027118/Motion-Matching-in-The-Last ; Unreal Pose Search https://dev.epicgames.com/documentation/en-us/unreal-engine/motion-matching-in-unreal-engine
- It is a database of mocap by definition. Two ideas transfer: the feature vocabulary (future trajectory, feet) as what a pose must satisfy, and predicting the trajectory by evaluating the movement spring forward.

## 8. Inertialization, dead blending and springs — FITS, with discipline

- Origin: David Bollo, "High Performance Animation in Gears of War 4" (SIGGRAPH 2017): blended transitions replaced by a post-process, 60% cheaper. https://history.siggraph.org/?p=84136 ; GDC 2018 "Inertialization: High-Performance Animation Transitions in Gears of War" https://gdcvault.com/play/1025165/Inertialization-High-Performance-Animation-Transitions
- Mechanism: at the switch record the pose difference and its velocity; then evaluate only the target and add an offset that decays to zero (a quintic fitted to the difference and velocity: unverified detail).
- Limits: its one parameter is the duration; it can over-smooth valid fast motion and overshoot; fixed-window filtering causes foot skating. https://arxiv.org/html/2602.21702 . Unreal: "Short blends work best"; quality degrades when inertial blends interrupt each other. https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprint-blend-nodes-in-unreal-engine
- **What it is not: it removes a discontinuity at a switch; it does not create good motion.**
- Holden's springs: a per-frame `lerp(x, g, k)` is frame-rate dependent; the exact damper is `x = lerp(x, g, 1 - 2^(-dt/halflife))`; the critically damped spring by half-life: `y = 2 ln2 / halflife; j0 = x - goal; j1 = v + j0 y; e = exp(-y dt); x = e (j0 + j1 dt) + goal; v = e (v - j1 y dt)`; `fast_negexp(x) = 1/(1 + x + 0.48x² + 0.235x³)`. A spring inertializer: on a transition `off = (src + off) - dst`, decay `off` to zero, output `in + off`. https://theorangeduck.com/page/spring-roll-call
- Dead blending (Holden, 2023): extrapolate the source pose from its velocity and cross-fade with the live target; costs mushiness and possible foot sliding. https://theorangeduck.com/page/dead-blending
- For us: code-posed systems are continuous except at discrete state switches, so inertialize only there, with short half-lives; springs with a half-life per channel are the smoothing primitive.

## 9. Learned controllers — DOES NOT FIT

- PFNN (Holden, Komura, Saito, 2017): weights a cyclic function of a phase; trained on gigabytes of motion data. https://theorangeduck.com/page/phase-functioned-neural-networks-character-control ; MANN (2018), Neural State Machine (2019) (summaries only); DeepMimic (2018) https://xbpeng.github.io/projects/DeepMimic
- One idea transfers: an explicit phase variable organises locomotion (Rosen's wheel angle).

## 10. Locomotion polish — FITS, and gets simpler

- Stride warping (stride scaled so feet match the capsule's speed), orientation warping, slope warping. https://dev.epicgames.com/documentation/en-us/unreal-engine/pose-warping-in-unreal-engine
- Distance matching: drive a start, stop or landing by distance, not time. https://dev.epicgames.com/documentation/en-us/unreal-engine/distance-matching-in-unreal-engine ; Paragon (Laurent Delayen, 2016) https://www.gameanim.com/2016/11/23/bringing-hero-paragon-life-ue4/ (technique detail unverified)
- These repair clips whose speed, direction or slope do not match the capsule. A code-posed system takes those as inputs, so "warping" is parameterisation. Distance matching for stops and pivots transfers exactly: work out the stopping distance from the movement model and drive the settle by the distance left.

## 11. Responsiveness budgets and input buffering — FITS

- Mick West (2008), button to first response on screen: the best 60 fps games 3 to 4 frames (50 to 67 ms); 30 fps games 100 to 167 ms (GTA IV 167 ms); Heavenly Sword up to 300 ms. A 60 fps game "should not be above 4/60ths"; 200 ms is "too long to wait for a gun to fire". https://www.gamedeveloper.com/design/measuring-responsiveness-in-video-games
- Digital Foundry (via Wikipedia): about 200 ms overall is distracting. https://en.wikipedia.org/wiki/Input_lag ; Swink: real-time control keeps the game's part of the correction cycle under 100 ms (from a review of the book). https://lizengland.com/blog/review-game-feel-by-steve-swink/
- Mario 64: movement tuned on a test grid before levels. https://en.wikipedia.org/wiki/Super_Mario_64
- Forgiveness: coyote time, jump buffering. https://maddymakesgames.com/articles/celeste_and_forgiveness/index.html ; cancel windows and buffered input (Eric Williams). https://www.gamedeveloper.com/game-platforms/combat-canceled-i-god-of-war-i-action-game-design
- God of War (2018): a stance entered with an estimated "three- to five-frame full-body blend" (a third-party breakdown). https://www.gamedeveloper.com/production/creating-fluid-combat-animations-for-the-new-i-god-of-war-i-
- Working numbers: first visible response within 3 to 4 frames at 60 fps; about 100 ms the ceiling for "immediate"; 133 to 167 ms noticeable; 200 ms sluggish.

## 12. Third-person cameras — FITS

- John Nesky, "50 Game Camera Mistakes" (GDC 2014, Journey): "Cameras are most noticeable when they fail." https://www.gamedeveloper.com/design/video-50-common-game-camera-mistakes----and-how-to-fix-them ; notes: seven values orbiting the avatar (yaw, pitch, roll, distance, two framing offsets, field of view); the player's intent wins; yaw follows actual velocity, not the stick; "letting the camera lag too far behind": cap how far the character can drift from the centre and lead the camera in the direction of movement (#40); do not move vertically on every jump. https://matellion.blogspot.com/2016/08/50-common-game-camera-mistakes-and-how.html , https://habr.com/en/post/272401 , https://habr.com/en/articles/272825
- Cinemachine Composer: dead zone, soft zone, damping, lookahead. https://docs.unity3d.com/Packages/com.unity.cinemachine@2.3/manual/CinemachineAimComposer.html
- Uncharted 3: separate follow, aim, melee and cover cameras. https://gdcvault.com/play/1015514/The-Cameras-of-Uncharted
- No opened source gives a numeric lag tolerance or an exact screen position: "lower-centre" is common practice, not a cited figure.

## Timeline

| Year | Game or paper | Technique | Why it mattered |
| --- | --- | --- | --- |
| 1989 | Prince of Persia | rotoscoped sprites | lifelike motion from filmed reference |
| 1996 | Super Mario 64 | keyframed moves, analogue control, a follow camera | movement tuned before levels |
| 1998 | Metal Gear Solid | 3,000+ hand-keyed motions linked by code | (see mgs.md) |
| 2001 | Metal Gear Solid 2 | optical motion capture | |
| 2005 | Shadow of the Colossus | procedural layers on horse and colossi | |
| 2007 | Sumotori Dreams | physics-only characters in 96 KB | code-only humanoids |
| 2008 | GTA IV | Euphoria | simulated reactions |
| 2008 | Mick West | input-to-screen latency measured | response time as a spec |
| 2010 | Uncharted 1 and 2 (GDC) | layered partial and additive state machines | the reference clip architecture |
| 2011 | FABRIK | heuristic IK | |
| 2012 | Unity Mecanim | state machines and blend trees for everyone | |
| 2014 | Rosen, Overgrowth (GDC) | 13 poses, wheel, tilt, bounce, springs | one programmer, near-zero clips, responsive |
| 2014 | Nesky, Journey (GDC) | 50 camera mistakes | the camera checklist |
| 2015 | Metal Gear Solid V | motion-graph state machine, parametric blends, 60 fps | (see mgs.md) |
| 2016 | Clavet, For Honor (GDC) | motion matching | search replaces state machines |
| 2016 | Bereznyak (GDC) | IK Rig | a pose as IK goals |
| 2016 | Assassin's Creed (GDC) | predictive foot IK | |
| 2016 | Paragon | distance matching, warping | |
| 2017 | Bollo, Gears of War 4 | inertialization | transitions as a post-process |
| 2017 | PFNN | phase-conditioned network | |
| 2017 | The Last Guardian (CEDEC) | foot-target rules, pinning | |
| 2020 | Learned Motion Matching | networks replace the database | |
| 2021 | Holden | half-life springs; code versus data displacement | the practical maths |
| 2022 | Gibbon; Overgrowth open-sourced | point-rig chain | readable references |
| 2023 | Holden | dead blending | |
| 2024 | Unreal Game Animation Sample | motion matching in a stock engine | |
| 2026 | "Half Pound Filter" (arXiv) | a non-overshooting transition filter | documents inertialization's over-smoothing |

## The ideas that transfer, in order

1. Gameplay first; the capsule is the truth. Pose code reads the movement and never writes back.
2. The locomotion phase from distance travelled, with the stride length a function of speed, so feet cannot slide in the cycle.
3. A small set of key pose functions (pass, reach, idle, crouch, airborne), mirrored, interpolated by phase with eased curves.
4. Critically damped springs with a half-life per channel, in the exact-step form.
5. Lean from acceleration and a bounce from the phase, as additives.
6. Foot locking by analytic two-bone IK to a plant point fixed in the world during stance, released with a blend.
7. Inertialize only on discrete switches of state, never as global damping.
8. A pose expressed as a few IK goals (hips, feet, hands, head).
9. Explicit response budgets (first visible change within 3 to 4 frames) and input buffering, as tick counters in the simulation.
10. The camera as seven orbit numbers with a dead zone, capped lag and a lead in the direction of travel.
